//! Commands. Each returns one typed report; text and JSON are two renderings of it (`spec/04` 4).

pub mod check;
pub mod ir;

use crate::model::{LoadError, LoadOptions, Model};
use schemars::JsonSchema;
use serde::Serialize;
use std::path::PathBuf;

/// How the model root was chosen (`spec/04` 1.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    /// `ADM_ROOT`.
    AdmRoot,
    /// Found upward from the working directory.
    Cwd,
    /// Given by an embedding host.
    Explicit,
}

/// Where a command runs: the own model root and how it was chosen.
#[derive(Debug, Clone)]
pub struct Context {
    pub root: PathBuf,
    pub anchor: Anchor,
    pub load: LoadOptions,
}

impl Context {
    pub fn new(root: PathBuf, anchor: Anchor, home: Option<PathBuf>) -> Self {
        Context {
            root,
            anchor,
            load: LoadOptions { home },
        }
    }

    pub fn root_str(&self) -> String {
        self.root.to_string_lossy().into_owned()
    }

    /// Open the own model. A syntax error means the command cannot run.
    pub fn open(&self) -> Result<Model, CmdError> {
        Model::load(&self.root, &self.load).map_err(CmdError::from_load)
    }

    /// Open the own model for an index or instance command: declaration errors stop it (`spec/03` 0).
    pub fn open_strict(&self) -> Result<Model, CmdError> {
        let m = self.open()?;
        if m.has_errors() {
            return Err(CmdError::cannot_run(
                "declaration-errors",
                format!("{} declaration errors in {}: run adm check", m.error_count(), m.file_label()),
            ));
        }
        Ok(m)
    }
}

/// Whether a failed command could not run (exit 2) or ran and failed (exit 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// The command could not be run (`2`).
    CannotRun,
    /// The command ran and its result is a failure (`1`).
    Failed,
}

/// A command error: stable code and an English message (`spec/04` 0.3).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CmdError {
    pub code: String,
    pub message: String,
    #[serde(skip)]
    pub failure: Failure,
}

impl CmdError {
    pub fn cannot_run(code: &str, message: impl Into<String>) -> Self {
        CmdError {
            code: code.into(),
            message: message.into(),
            failure: Failure::CannotRun,
        }
    }

    pub fn failed(code: &str, message: impl Into<String>) -> Self {
        CmdError {
            code: code.into(),
            message: message.into(),
            failure: Failure::Failed,
        }
    }

    pub fn from_load(e: LoadError) -> Self {
        match e {
            LoadError::NoModel(p) => CmdError::cannot_run(
                "no-model-root",
                format!("no model root at {}: set ADM_ROOT or run inside a model root", p.display()),
            ),
            LoadError::Io { .. } => CmdError::cannot_run("io-error", e.to_string()),
            LoadError::Syntax(d) => CmdError::cannot_run("syntax-error", format!("{} {} · run adm check", d.location(), d.message)),
        }
    }
}

/// `{"error": {"code", "message"}}` with the root when known (`spec/04` 0.3).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ErrorReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Anchor>,
    pub error: CmdError,
}

/// `1 error`, `2 errors`.
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
