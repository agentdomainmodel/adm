//! `adm op <Entity>.<op> [args…]`: run a Repository op (`spec/04` 3.3).

use super::{Anchor, CmdError, Context};
use crate::run::{self, Guard};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OpReport {
    pub root: String,
    pub anchor: Anchor,
    pub exit_code: i32,
    /// Passed through as is: adm does not check its shape. Bytes that are not UTF-8 are replaced here
    /// (a JSON string); the text output passes `stdout_bytes` unchanged.
    pub stdout: String,
    pub stderr: String,
    #[serde(skip)]
    pub stdout_bytes: Vec<u8>,
}

/// Run `<Entity>.<op>` (or `<alias>.<Entity>.<op>`) with the given arguments. Standard error is captured
/// for JSON output and otherwise goes to adm's standard error.
pub fn run(ctx: &Context, target: &str, args: &[String], capture_stderr: bool) -> Result<OpReport, CmdError> {
    let model = ctx.open()?;
    let parts: Vec<&str> = target.split('.').collect();
    let (owner, entity, op) = match parts.as_slice() {
        [e, o] => (&model, *e, *o),
        [a, e, o] => {
            let slot = model.upstream(a).ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no upstream `{a}`")))?;
            let up = slot
                .model
                .as_deref()
                .map_err(|e| CmdError::cannot_run("upstream-unavailable", format!("upstream `{a}` cannot be read: {e}")))?;
            (up, *e, *o)
        }
        _ => return Err(CmdError::cannot_run("invalid-argument", format!("`{target}` is not `<Entity>.<op>` or `<alias>.<Entity>.<op>`"))),
    };
    let decl = owner.entity(entity).ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no root Entity `{entity}`")))?;
    let found = decl.repository.as_ref().and_then(|r| r.ops.iter().find(|o| o.name == op));
    let Some(found) = found else {
        let names: Vec<String> = decl.repository.iter().flat_map(|r| r.ops.iter().map(|o| o.name.clone())).collect();
        let list = if names.is_empty() { "none".to_string() } else { names.join(", ") };
        return Err(CmdError::cannot_run("invalid-argument", format!("{entity} has no op `{op}` (ops: {list})")));
    };
    let Some(cmd) = &found.run else {
        return Err(CmdError::result("agent-op", format!("performed by the agent: {}", found.description.clone().unwrap_or_default())));
    };
    let out = run::execute(cmd, args, &owner.root, Guard::default(), capture_stderr)
        .map_err(|e| CmdError::failed("run-failed", format!("{target}: {e}")))?;
    Ok(OpReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        exit_code: out.exit_code,
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: out.stderr,
        stdout_bytes: out.stdout,
    })
}
