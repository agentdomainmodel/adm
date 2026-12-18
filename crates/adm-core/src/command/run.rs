//! `adm run <target> [args…]`: run any declared `run` activity (`op`, `method`, `service`) (`spec/04` 3.3).

use super::{Anchor, CmdError, Context};
use crate::model::{Model, ir};
use crate::run::{self, Guard};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RunReport {
    pub root: String,
    pub anchor: Anchor,
    pub exit_code: i32,
    /// Captured standard output (`--json` / `adm serve`). Bytes that are not UTF-8 are replaced here.
    pub stdout: String,
    pub stderr: String,
    #[serde(skip)]
    pub stdout_bytes: Vec<u8>,
}

/// Resolve `<Entity>.<op|method>`, `<service>`, `<alias>.<Entity>.<op|method>` or `<alias>.<service>`
/// to the model that declares the activity and the activity itself.
fn resolve<'m>(model: &'m Model, target: &str) -> Result<(&'m Model, &'m ir::Activity), CmdError> {
    let parts: Vec<&str> = target.split('.').collect();
    match parts.as_slice() {
        [name] => {
            if let Some(s) = model.services().find(|s| s.name == *name) {
                return Ok((model, s));
            }
            let names: Vec<String> = model.services().map(|s| s.name.clone()).collect();
            let list = if names.is_empty() { "none".to_string() } else { names.join(", ") };
            Err(CmdError::cannot_run("invalid-argument", format!("no Service `{name}` in this model (services: {list})")))
        }
        [first, second] => {
            if let Some(decl) = model.entity(first) {
                if let Some(op) = decl.repository.as_ref().and_then(|r| r.ops.iter().find(|o| o.name == *second)) {
                    return Ok((model, op));
                }
                if let Some(m) = decl.methods.iter().find(|m| m.name == *second) {
                    return Ok((model, m));
                }
                let names = entity_activities(decl, None);
                return Err(CmdError::cannot_run(
                    "invalid-argument",
                    format!("{first} has no op or method `{second}` (activities: {names})"),
                ));
            }
            if model.upstream(first).is_some() {
                let up = super::upstream(model, first, super::Need::Declarations)?;
                if let Some(s) = up.services().find(|s| s.name == *second) {
                    return Ok((up, s));
                }
                let names: Vec<String> = up.services().map(|s| s.name.clone()).collect();
                let list = if names.is_empty() { "none".to_string() } else { names.join(", ") };
                return Err(CmdError::cannot_run(
                    "invalid-argument",
                    format!("upstream `{first}` has no Service `{second}` (services: {list})"),
                ));
            }
            Err(CmdError::cannot_run("invalid-argument", format!("no root Entity or upstream `{first}`")))
        }
        [alias, entity, name] => {
            let up = super::upstream(model, alias, super::Need::Declarations)?;
            let decl = up
                .entity(entity)
                .ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("upstream `{alias}` has no root Entity `{entity}`")))?;
            if let Some(op) = decl.repository.as_ref().and_then(|r| r.ops.iter().find(|o| o.name == *name)) {
                return Ok((up, op));
            }
            if let Some(m) = decl.methods.iter().find(|m| m.name == *name) {
                return Ok((up, m));
            }
            let added = model.use_of(alias, entity);
            if let Some(m) = added.and_then(|u| u.methods.iter().find(|m| m.name == *name)) {
                return Ok((model, m));
            }
            let names = entity_activities(decl, added);
            Err(CmdError::cannot_run("invalid-argument", format!("{alias}.{entity} has no op or method `{name}` (activities: {names})")))
        }
        _ => Err(CmdError::cannot_run(
            "invalid-argument",
            format!("`{target}` is not `<Entity>.<op|method>`, `<service>`, `<alias>.<Entity>.<op|method>` or `<alias>.<service>`"),
        )),
    }
}

fn entity_activities(decl: &ir::Entity, added: Option<&ir::UseElement>) -> String {
    let mut names: Vec<String> = decl
        .repository
        .iter()
        .flat_map(|r| r.ops.iter().map(|o| o.name.clone()))
        .chain(decl.methods.iter().map(|m| m.name.clone()))
        .chain(added.into_iter().flat_map(|u| u.methods.iter().map(|m| m.name.clone())))
        .collect();
    names.sort();
    if names.is_empty() { "none".to_string() } else { names.join(", ") }
}

fn command_of<'m>(owner: &'m Model, act: &'m ir::Activity) -> Result<&'m str, CmdError> {
    if let Some(cmd) = &act.run {
        return Ok(cmd);
    }
    if let Some(sk) = &act.skill {
        let skill_md = format!("{}{}/SKILL.md", owner.prefix, sk.path.trim_end_matches('/'));
        let msg = match &sk.description {
            Some(d) => format!("skill: {skill_md} · {d}"),
            None => format!("skill: {skill_md}"),
        };
        return Err(CmdError::result("agent-activity", msg));
    }
    Err(CmdError::result("agent-activity", format!("performed by the agent: {}", act.description.clone().unwrap_or_default())))
}

/// Run an activity and capture stdout/stderr under the engine guards (`--json` and `adm serve`).
pub fn run(ctx: &Context, target: &str, args: &[String], capture_stderr: bool) -> Result<RunReport, CmdError> {
    let model = ctx.open()?;
    let (owner, act) = resolve(&model, target)?;
    let cmd = command_of(owner, act)?;
    let out = run::execute(cmd, args, &owner.root, Guard::default(), capture_stderr)
        .map_err(|e| CmdError::failed("run-failed", format!("{target}: {e}")))?;
    Ok(RunReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        exit_code: out.exit_code,
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: out.stderr,
        stdout_bytes: out.stdout,
    })
}

/// Run an activity directly on the CLI: inherit stdio with no time or output cap (`spec/04` 3.3).
pub fn stream(ctx: &Context, target: &str, args: &[String]) -> Result<i32, CmdError> {
    let model = ctx.open()?;
    let (owner, act) = resolve(&model, target)?;
    let cmd = command_of(owner, act)?;
    run::execute_streaming(cmd, args, &owner.root).map_err(|e| CmdError::failed("run-failed", format!("{target}: {e}")))
}
