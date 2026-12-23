//! `adm init [dir]`: initialize a directory as a model root with an empty `.adm/model.adm`.

use super::CmdError;
use crate::command::brief::shown;
use crate::model::MODEL_FILE;
use schemars::JsonSchema;
use serde::Serialize;
use std::fs::OpenOptions;
use std::path::Path;

/// State of `.adm/model.adm` after `adm init`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InitStatus {
    /// Created an empty `.adm/model.adm`: ready to design the first model.
    Created,
    /// `.adm/model.adm` already existed and holds no declarations yet.
    Undeclared,
    /// `.adm/model.adm` already existed with declarations; left untouched.
    Declared,
}

/// Report returned by `adm init [dir] --json` and `adm serve` `init`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct InitReport {
    /// Absolute path of the initialized model root.
    pub root: String,
    /// The root as text output shows it (`~` for the home folder).
    #[serde(skip)]
    pub root_shown: String,
    /// Relative path of the declaration file (`.adm/model.adm`).
    pub declared_in: String,
    /// Whether `.adm/model.adm` was created, already existed empty, or already had declarations.
    pub status: InitStatus,
}

/// Initialize `root` as a model root by creating an empty `.adm/model.adm` when missing.
/// An existing `.adm/model.adm` is never modified.
pub fn run(root: &Path, home: Option<&Path>) -> Result<InitReport, CmdError> {
    let path = root.join(MODEL_FILE);
    let status = match read_existing(&path)? {
        Some(existing) => existing,
        None => {
            let io = |e: std::io::Error| CmdError::cannot_run("io-error", format!("{}: {e}", path.display()));
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(io)?;
            }
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => InitStatus::Created,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => read_existing(&path)?.unwrap_or(InitStatus::Declared),
                Err(e) => return Err(io(e)),
            }
        }
    };
    Ok(InitReport { root: root.to_string_lossy().into_owned(), root_shown: shown(root, home), declared_in: MODEL_FILE.into(), status })
}

fn read_existing(path: &Path) -> Result<Option<InitStatus>, CmdError> {
    match std::fs::read_to_string(path) {
        Ok(t) if crate::syntax::is_blank(&t) => Ok(Some(InitStatus::Undeclared)),
        Ok(_) => Ok(Some(InitStatus::Declared)),
        Err(e) if crate::layout::absent(&e) => Ok(None),
        // Non-UTF-8 or unreadable as text: a declaration file exists, left for `adm check` to report.
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Ok(Some(InitStatus::Declared)),
        Err(e) => Err(CmdError::cannot_run("io-error", format!("{}: {e}", path.display()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_creates_empty_model_file_and_leaves_existing_alone() {
        let dir = std::env::temp_dir().join(format!("adm-init-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = run(&dir, None).expect("create");
        assert_eq!(first.status, InitStatus::Created);
        assert_eq!(first.declared_in, MODEL_FILE);
        assert_eq!(std::fs::read_to_string(dir.join(MODEL_FILE)).expect("read"), "");
        assert!(!dir.join("AGENTS.md").exists());

        let second = run(&dir, None).expect("undeclared");
        assert_eq!(second.status, InitStatus::Undeclared);

        let decl = "model notes (노트) {\n  summary 테스트\n}\n";
        std::fs::write(dir.join(MODEL_FILE), decl).expect("write");
        let third = run(&dir, None).expect("declared");
        assert_eq!(third.status, InitStatus::Declared);
        assert_eq!(std::fs::read_to_string(dir.join(MODEL_FILE)).expect("read"), decl);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
