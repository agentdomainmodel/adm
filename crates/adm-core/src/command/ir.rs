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
    Ok(IrReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        declaration_errors: m.error_count(),
        ir: m.ir,
    })
}
