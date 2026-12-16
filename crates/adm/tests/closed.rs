//! Closed places (`spec/02` 1.3, `D118`): a name that is not UTF-8 is an undeclared entry, not skipped.
//! File systems that refuse such names (APFS) cannot hold the case; the test then checks nothing more.

mod common;

#[cfg(unix)]
#[test]
fn a_name_that_is_not_utf8_is_reported() {
    use std::os::unix::ffi::OsStrExt;
    let s = common::Scratch::new("closed");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::create_dir_all(root.join("adm_instances/Note")).expect("dir");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Note (메모) {\n  summary s\n  identity i\n  repository yaml\n  t (글) text\n}\n",
    )
    .expect("model");
    let name = std::ffi::OsStr::from_bytes(b"bad-\xff.yaml");
    if std::fs::write(root.join("adm_instances/Note").join(name), "t: x\n").is_err() {
        eprintln!("this file system refuses names that are not UTF-8: nothing to check");
        return;
    }
    let ctx = adm_core::command::Context::new(root, adm_core::command::Anchor::Explicit, None);
    let r = adm_core::command::check::run(&ctx, &Default::default()).expect("check");
    assert!(
        r.diagnostics.iter().any(|d| d.code == "undeclared-entry" && d.message.contains("not UTF-8")),
        "{:?}",
        r.diagnostics.iter().map(|d| d.line_text()).collect::<Vec<_>>()
    );
}
