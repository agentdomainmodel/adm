//! `adm check`: format checks in three layers (`spec/03` 4, `spec/04` 2.5).

use super::{Anchor, CmdError, Context};
use crate::diag::{self, Diagnostic, Severity};
use crate::model::{LoadError, Model};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Default)]
pub struct CheckArgs {
    /// `<Entity>/<id>` for a single-instance check.
    pub target: Option<String>,
    pub check_external: bool,
    pub all: bool,
}

/// How many diagnostics the text output shows before `--all` (`spec/04` 0.3).
pub const GUARD: usize = 200;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CheckReport {
    pub root: String,
    pub anchor: Anchor,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
    pub errors: usize,
    pub warnings: usize,
    /// Computed notes (`→ …` lines), such as skipped layers.
    pub notes: Vec<String>,
    /// Whether the text output may cut the list (`--all` lifts it).
    #[serde(skip)]
    pub guard: bool,
}

impl CheckReport {
    pub fn failed(&self) -> bool {
        self.errors > 0
    }
}

/// Run the check. Errors are part of the report; only an unreadable root is a `CmdError`.
pub fn run(ctx: &Context, args: &CheckArgs) -> Result<CheckReport, CmdError> {
    let mut report = CheckReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        target: args.target.clone(),
        diagnostics: vec![],
        errors: 0,
        warnings: 0,
        notes: vec![],
        guard: !args.all,
    };
    let model = match Model::load(&ctx.root, &ctx.load) {
        Ok(m) => m,
        Err(LoadError::Syntax(d)) => {
            report.diagnostics.push(d);
            report.notes.push("instance checks skipped: declaration errors".into());
            return Ok(finish(report));
        }
        Err(e) => return Err(CmdError::from_load(e)),
    };
    report.diagnostics.extend(declaration_diagnostics(&model));
    if model.has_errors() {
        report.notes.push("instance checks skipped: declaration errors".into());
    }
    Ok(finish(report))
}

/// Layer 1 of the own model, then the errors of each upstream (isolated, `spec/03` 4.1).
pub fn declaration_diagnostics(model: &Model) -> Vec<Diagnostic> {
    let mut out = model.diagnostics.clone();
    for slot in &model.upstreams {
        match &slot.model {
            Ok(up) => {
                let mut errs: Vec<Diagnostic> = up.diagnostics.iter().filter(|d| d.is_error()).cloned().collect();
                diag::sort(&mut errs);
                out.extend(errs);
            }
            Err(LoadError::Syntax(d)) => out.push(d.clone()),
            Err(_) => {} // reported at the upstream line of the own model
        }
    }
    out
}

fn finish(mut r: CheckReport) -> CheckReport {
    r.errors = r.diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    r.warnings = r.diagnostics.len() - r.errors;
    r
}
