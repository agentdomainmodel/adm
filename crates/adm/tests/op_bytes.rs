//! `adm run` passes the command's standard output through byte for byte (streaming without 1 MiB cap,
//! `spec/04` 3.3), even bytes that are not UTF-8; `op get` output that is not UTF-8 is a broken promise,
//! not a lossy text (`D117`).

mod common;

#[test]
fn run_output_bytes_pass_through_and_stream_large_output() {
    let s = common::Scratch::new("op-bytes");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm/scripts")).expect("dir");
    std::fs::write(root.join(".adm/scripts/bytes.sh"), "printf '\\377\\376'\n").expect("script");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Raw (자료) {\n  summary s\n  identity i\n  repository external {\n    id 바깥 id\n    op get (읽기) {\n      run sh .adm/scripts/bytes.sh\n    }\n    op bytes (바이트) {\n      run printf '\\377\\376a\\n'\n    }\n  }\n  method big (큰 출력) {\n    run sh -c 'dd if=/dev/zero bs=1024 count=1200 2>/dev/null | tr \"\\0\" \"x\"'\n  }\n}\n\nservice ping (핑) {\n  run printf 'pong:%s'\n}\n",
    )
    .expect("model");
    let out = std::process::Command::new(common::adm())
        .args(["run", "Raw.bytes"])
        .current_dir(&root)
        .env_remove("ADM_ROOT")
        .output()
        .expect("adm");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.stdout, b"\xff\xfea\n");
    // Direct CLI `adm run` streams past the 1 MiB engine guard.
    let big =
        std::process::Command::new(common::adm()).args(["run", "Raw.big"]).current_dir(&root).env_remove("ADM_ROOT").output().expect("adm");
    assert!(big.status.success(), "{}", String::from_utf8_lossy(&big.stderr));
    assert_eq!(big.stdout.len(), 1200 * 1024);
    // `adm run --json` keeps the 1 MiB guard.
    let big_json = std::process::Command::new(common::adm())
        .args(["run", "--json", "Raw.big"])
        .current_dir(&root)
        .env_remove("ADM_ROOT")
        .output()
        .expect("adm");
    assert_eq!(big_json.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&big_json.stdout).contains("output limit"));
    // Service `run`.
    let svc = std::process::Command::new(common::adm())
        .args(["run", "ping", "ok"])
        .current_dir(&root)
        .env_remove("ADM_ROOT")
        .output()
        .expect("adm");
    assert!(svc.status.success(), "{}", String::from_utf8_lossy(&svc.stderr));
    assert_eq!(svc.stdout, b"pong:ok");
    let read =
        std::process::Command::new(common::adm()).args(["read", "Raw/x"]).current_dir(&root).env_remove("ADM_ROOT").output().expect("adm");
    assert_eq!(read.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&read.stderr).contains("not UTF-8"), "{}", String::from_utf8_lossy(&read.stderr));
}
