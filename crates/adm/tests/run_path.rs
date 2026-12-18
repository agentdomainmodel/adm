//! The core never reads the environment (`impl/architecture.md` 2): whether a `run` program is found on
//! `PATH` (layer 1 `run-command-missing`) follows the `PATH` the caller passes, not the process's.

mod common;

use adm_core::model::{LoadOptions, Model};

#[test]
fn run_programs_are_looked_up_on_the_given_path() {
    let s = common::Scratch::new("run-path");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Raw (자료) {\n  summary s\n  identity i\n  repository external {\n    id 바깥 id\n    op get (읽기) {\n      run ls\n    }\n  }\n}\n",
    )
    .expect("model");
    let missing = |path: Option<&str>| {
        let opts = LoadOptions { home: None, path: path.map(Into::into) };
        Model::load(&root, &opts).expect("load").diagnostics.iter().any(|d| d.code == "run-command-missing")
    };
    assert!(missing(Some("/nonexistent-adm-path")), "ls is not on the given PATH");
    assert!(!missing(Some("/bin:/usr/bin")), "ls is on the given PATH");
    assert!(!missing(None), "without a PATH a bare program name is not judged");
}
