//! Commands. Each returns one typed report; text and JSON are two renderings of it (`spec/04` 4).

pub mod brief;
pub mod check;
pub mod impact;
pub mod init;
pub mod ir;
pub mod modelview;
pub mod note;
pub mod read;
pub mod run;
pub mod search;
pub mod template;
pub mod transfer;
pub mod world;

pub use note::{Location, Note};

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
        Context { root, anchor, load: LoadOptions { home, path: None } }
    }

    /// The `PATH` to find `run` programs on (`LoadOptions::path`).
    pub fn with_path(mut self, path: Option<std::ffi::OsString>) -> Self {
        self.load.path = path;
        self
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
                format!("{} in {}: run adm check", plural(m.error_count(), "declaration error", "declaration errors"), m.file_label()),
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
    /// Text output shows the message as a `→` line on standard output (a computed result, not a call error).
    #[serde(skip)]
    pub arrow: bool,
}

impl CmdError {
    pub fn cannot_run(code: &str, message: impl Into<String>) -> Self {
        CmdError { code: code.into(), message: message.into(), failure: Failure::CannotRun, arrow: false }
    }

    pub fn failed(code: &str, message: impl Into<String>) -> Self {
        CmdError { code: code.into(), message: message.into(), failure: Failure::Failed, arrow: false }
    }

    /// A failed result shown as `→ <message>` on standard output.
    pub fn result(code: &str, message: impl Into<String>) -> Self {
        CmdError { code: code.into(), message: message.into(), failure: Failure::Failed, arrow: true }
    }

    pub fn from_load(e: LoadError) -> Self {
        match e {
            LoadError::NoModel(p) => {
                CmdError::cannot_run("no-model-root", format!("no model root at {}: set ADM_ROOT or run inside a model root", p.display()))
            }
            LoadError::Io { .. } => CmdError::cannot_run("io-error", e.to_string()),
            LoadError::Syntax(d) => CmdError::cannot_run("syntax-error", format!("{} {} · run adm check", d.location(), d.message)),
            LoadError::SelfUpstream(_) => CmdError::cannot_run("upstream-invalid", e.to_string()),
            LoadError::Undeclared(_) => CmdError::cannot_run(
                "no-model-declared",
                format!("no model declared yet in {} · design the first one with the user: adm guide modeling", crate::model::MODEL_FILE),
            ),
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

/// An address resolved against the own model: the model that declares the Entity and the Entity.
pub struct Located<'m> {
    pub addr: crate::layout::Address,
    /// The own model, or the upstream model for `<alias>.<Entity>/<id>`.
    pub owner: &'m Model,
    pub entity: &'m crate::model::ir::Entity,
}

/// What a command needs of an upstream: its declarations only (`model`, `ir`, `impact`, `op`), or its
/// instances too (`read`, `search`, ...), which an upstream with declaration errors cannot give (`spec/03` 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Declarations,
    Instances,
}

/// The upstream model `alias` names: one rule for every command (an unknown alias is an argument error,
/// an upstream that cannot be read, or has declaration errors when instances are needed, is unavailable).
pub fn upstream<'m>(m: &'m Model, alias: &str, need: Need) -> Result<&'m Model, CmdError> {
    let slot = m
        .upstream(alias)
        .ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no upstream `{alias}` in this model · adm brief")))?;
    let up = slot
        .model
        .as_deref()
        .map_err(|e| CmdError::cannot_run("upstream-unavailable", format!("upstream `{alias}` cannot be read: {e}")))?;
    if need == Need::Instances && up.has_errors() {
        return Err(CmdError::cannot_run("upstream-unavailable", format!("upstream `{alias}` has declaration errors: run adm check")));
    }
    Ok(up)
}

/// Resolve an address argument (`spec/02` 2.2). Unknown Entities are argument errors (exit 2).
pub fn locate<'m>(m: &'m Model, s: &str) -> Result<Located<'m>, CmdError> {
    let addr = crate::layout::Address::parse(s).ok_or_else(|| {
        CmdError::cannot_run("invalid-argument", format!("`{s}` is not an address `<Entity>/<id>` or `<alias>.<Entity>/<id>`"))
    })?;
    let owner = match &addr.alias {
        None => m,
        Some(alias) => upstream(m, alias, Need::Instances)?,
    };
    let Some(entity) = owner.entity(&addr.entity) else {
        let roots = owner.roots_containing(&addr.entity);
        let msg = if roots.is_empty() {
            format!("no root Entity `{}`", addr.qualified_entity())
        } else {
            let names: Vec<&str> = roots.iter().map(|r| r.name.as_str()).collect();
            format!("`{}` is inside Aggregate {}: address the root and give the place inside", addr.entity, names.join(", "))
        };
        return Err(CmdError::cannot_run("invalid-argument", msg));
    };
    Ok(Located { addr, owner, entity })
}

/// `not found: <address> · adm search <Entity>` (exit 1, `spec/04` 2.2).
pub fn not_found(addr: &crate::layout::Address) -> CmdError {
    CmdError::result("not-found", format!("not found: {addr} · adm search {}", addr.qualified_entity()))
}
