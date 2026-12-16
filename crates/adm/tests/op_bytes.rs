//! `adm op` passes the command's standard output through byte for byte (`spec/04` 3.3), even bytes that
//! are not UTF-8; `op get` output that is not UTF-8 is a broken promise, not a lossy text (`D117`).

mod common;

#[test]
fn op_output_bytes_pass_through() {
    let s = common::Scratch::new("op-bytes");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm/scripts")).expect("dir");
    std::fs::write(root.join(".adm/scripts/bytes.sh"), "printf '\\377\\376'\n").expect("script");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Raw (자료) {\n  summary s\n  identity i\n  repository external {\n    id 바깥 id\n    op get (읽기) run sh .adm/scripts/bytes.sh\n    op bytes (바이트) run printf '\\377\\376a\\n'\n  }\n}\n",
    )
    .expect("model");
    let out = std::process::Command::new(common::adm())
        .args(["op", "Raw.bytes"])
        .current_dir(&root)
        .env_remove("ADM_ROOT")
        .output()
        .expect("adm");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.stdout, b"\xff\xfea\n");
    let read =
        std::process::Command::new(common::adm()).args(["read", "Raw/x"]).current_dir(&root).env_remove("ADM_ROOT").output().expect("adm");
    assert_eq!(read.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&read.stderr).contains("not UTF-8"), "{}", String::from_utf8_lossy(&read.stderr));
}
