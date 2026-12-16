//! Helpers shared by the integration tests: fixture copies so no test writes into the source tree
//! (`impl/architecture.md` 5, sandbox).

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// `tests/conformance/` of the repository.
pub fn conformance() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance")
}

/// Copy a fixture tree, leaving out index files and trycmd `.keep` markers.
pub fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("dir");
    for e in std::fs::read_dir(from).expect("read").flatten() {
        let p = e.path();
        let name = e.file_name();
        let s = name.to_string_lossy();
        if s.starts_with("index.db") || s == ".keep" {
            continue;
        }
        let ft = e.file_type().expect("file type");
        if ft.is_symlink() {
            #[cfg(unix)]
            std::os::unix::fs::symlink(std::fs::read_link(&p).expect("link"), to.join(&name)).expect("symlink");
        } else if ft.is_dir() {
            copy_tree(&p, &to.join(&name));
        } else {
            std::fs::copy(&p, to.join(&name)).expect("copy");
        }
    }
}

/// A fresh directory under the system temp dir, removed on drop.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(tag: &str) -> Self {
        let dir = tempfile::Builder::new().prefix(&format!("adm-{tag}-")).tempdir().expect("tempdir").keep();
        Scratch(dir)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A copy of `tests/conformance/<rel>` in a fresh directory: returns the scratch and the copy's path.
pub fn fixture(rel: &str) -> (Scratch, PathBuf) {
    let s = Scratch::new("fixture");
    let to = s.path().join(Path::new(rel).file_name().expect("name"));
    copy_tree(&conformance().join(rel), &to);
    (s, to)
}

/// The `adm` binary built for the integration tests.
pub fn adm() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_adm"))
}
