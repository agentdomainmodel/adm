//! Helpers shared by the integration tests: fixture copies so no test writes into the source tree
//! (`impl/architecture.md` 5, sandbox).

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// `tests/conformance/` of the repository.
pub fn conformance() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance")
}

/// The modification time every copied fixture file gets: 2026-01-01T00:00:00Z. A checkout writes files a
/// fraction of a millisecond apart, so their own times would order `--sort updated` results by checkout
/// timing. With one time for all, ties fall to the address. A test that needs an order by time sets it.
pub const FIXTURE_MTIME: std::time::Duration = std::time::Duration::from_secs(1_767_225_600);

/// Copy a fixture tree, leaving out index files and trycmd `.keep` markers. Every file gets [`FIXTURE_MTIME`].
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
            std::fs::File::options()
                .write(true)
                .open(to.join(&name))
                .expect("open")
                .set_modified(std::time::UNIX_EPOCH + FIXTURE_MTIME)
                .expect("set mtime");
        }
    }
}

/// Write back into `to` every file of `from` that a run changed or added: the expected outputs trycmd
/// overwrites (`.md`, `.stdout`, `.stderr`, `.out/`). Inputs (`.in/`), case settings (`.toml`, which trycmd
/// rewrites only to reorder keys) and index files stay as they are.
pub fn copy_back(from: &Path, to: &Path) {
    for e in std::fs::read_dir(from).expect("read").flatten() {
        let p = e.path();
        let name = e.file_name();
        let s = name.to_string_lossy();
        let ft = e.file_type().expect("file type");
        if ft.is_dir() {
            if !s.ends_with(".in") {
                copy_back(&p, &to.join(&name));
            }
        } else if ft.is_file() && !s.starts_with("index.db") && !s.ends_with(".toml") {
            let new = std::fs::read(&p).expect("read");
            if std::fs::read(to.join(&name)).ok().as_deref() != Some(&new[..]) {
                std::fs::create_dir_all(to).expect("dir");
                std::fs::write(to.join(&name), new).expect("write back");
            }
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
