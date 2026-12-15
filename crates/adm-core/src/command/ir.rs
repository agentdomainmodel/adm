//! `adm ir`: the standard model data (`spec/04` 4).

use super::{Anchor, CmdError, Context};
use crate::model::ir::Ir;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct IrReport {
    pub root: String,
    pub anchor: Anchor,
    /// Layer-1 errors of the own model: the IR is best-effort when this is not zero (`spec/03` 0).
    pub declaration_errors: usize,
    #[serde(flatten)]
    pub ir: Ir,
}

pub fn run(ctx: &Context) -> Result<IrReport, CmdError> {
    let m = ctx.open()?;
    Ok(IrReport { root: ctx.root_str(), anchor: ctx.anchor, declaration_errors: m.error_count(), ir: m.ir })
}

/// `adm ir --instance-schema <Entity>`: the JSON Schema of one Entity's canonical form (`spec/04` 4).
pub fn instance_schema(ctx: &Context, entity: &str) -> Result<serde_json::Value, CmdError> {
    let m = ctx.open()?;
    let (owner, name) = match entity.split_once('.') {
        Some((alias, name)) => {
            let slot = m.upstream(alias).ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no upstream `{alias}`")))?;
            let up = slot
                .model
                .as_deref()
                .map_err(|e| CmdError::cannot_run("upstream-unavailable", format!("upstream `{alias}` cannot be read: {e}")))?;
            (up, name)
        }
        None => (&m, entity),
    };
    let e = owner.entity(name).ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no root Entity `{entity}`")))?;
    Ok(crate::schema::instance_schema(e, &|t| t.to_string()))
}
