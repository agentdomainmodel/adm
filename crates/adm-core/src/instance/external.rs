//! `external` stores: running `op get` and checking what it returns (`spec/02` 4.1, `spec/03` 4.3, `spec/04` 3.3).

use crate::diag::{Diagnostic, codes};
use crate::media::json;
use crate::model::{Model, ir};
use crate::run::{self, Guard};
use crate::value::canon::{CEnt, Interp};
use crate::value::raw::{At, Raw};

/// What `op get` gave for one address.
#[derive(Debug, Clone)]
pub enum Got {
    /// An instance. `data` is the canonical form when the Entity declares fields.
    Found { json: serde_json::Value, data: Option<CEnt>, problems: Vec<Diagnostic> },
    /// `null`: no such instance.
    Missing,
    /// `get` is written for the agent, not run by adm.
    Agent(String),
    /// `get` is a Skill package, not run by adm.
    Skill { skill_md: String, description: Option<String> },
    /// The command failed or broke the `op get` promise.
    Failed(String),
}

/// The command line shown for one `get`: `<run> <id>`.
pub fn get_command(decl: &ir::Entity, id: &str) -> Option<String> {
    let op = decl.repository.as_ref()?.ops.iter().find(|o| o.name == "get")?;
    op.run.as_ref().map(|r| format!("{r} {id}"))
}

/// Convert a raw JSON tree back to a JSON value (for output passed through as is).
fn to_value(r: &Raw) -> serde_json::Value {
    use serde_json::Value;
    match r {
        Raw::Null(_) => Value::Null,
        Raw::Str { text, .. } => Value::String(text.clone()),
        Raw::Num { text, .. } => text.parse::<serde_json::Number>().map(Value::Number).unwrap_or(Value::Null),
        Raw::Bool { v, .. } => Value::Bool(*v),
        Raw::Seq { items, .. } => Value::Array(items.iter().map(to_value).collect()),
        Raw::Map { entries, .. } => Value::Object(entries.iter().map(|(k, _, v)| (k.clone(), to_value(v))).collect()),
    }
}

/// Run `op get` for `id` in the declaring model's root and check its output.
pub fn get(owner: &Model, decl: &ir::Entity, address: &str, id: &str, capture_stderr: bool) -> Got {
    let Some(op) = decl.repository.as_ref().and_then(|r| r.ops.iter().find(|o| o.name == "get")) else {
        return Got::Failed(format!("{} declares no op get", decl.name));
    };
    let Some(cmd) = &op.run else {
        if let Some(sk) = &op.skill {
            return Got::Skill {
                skill_md: format!("{}{}/SKILL.md", owner.prefix, sk.path.trim_end_matches('/')),
                description: sk.description.clone(),
            };
        }
        return Got::Agent(op.description.clone().unwrap_or_default());
    };
    let out = match run::execute(cmd, &[id.to_string()], &owner.root, Guard::default(), capture_stderr) {
        Ok(o) => o,
        Err(e) => return Got::Failed(format!("op get: {e}")),
    };
    if out.exit_code != 0 {
        return Got::Failed(format!("op get exited with {}", out.exit_code));
    }
    // An output that is not UTF-8 breaks the promise; it is not read as a lossy text (`D117`).
    let Ok(stdout) = String::from_utf8(out.stdout) else {
        return Got::Failed("op get output is not UTF-8".into());
    };
    let text = stdout.trim();
    if text == "null" {
        return Got::Missing;
    }
    // Positions count from the first line of the output as written (`D110`).
    let raw = match json::parse(&stdout, 1) {
        Ok(r) => r,
        Err(e) => return Got::Failed(format!("op get output is not JSON: {}", e.message)),
    };
    let Raw::Map { mut entries, at } = raw else {
        return Got::Failed("op get output is one JSON object, or null when there is no such instance".into());
    };
    let label = format!("op get {address}");
    let mut problems = Vec::new();
    if let Some(pos) = entries.iter().position(|(k, _, _)| k == "id") {
        let (_, iat, v) = entries.remove(pos);
        if !matches!(&v, Raw::Str { text, .. } if text == id) {
            problems.push(Diagnostic::error(
                codes::ID_INVALID,
                label.clone(),
                iat.line,
                Some(iat.col),
                format!("op get returned \"id\" {} for {address}", to_value(&v)),
            ));
        }
    }
    let raw = Raw::Map { entries, at };
    let json = to_value(&raw);
    let declares = !decl.fields.is_empty() || !decl.entities.is_empty();
    let data = declares.then(|| {
        let mut it = Interp::new(&label);
        let d = it.entity(decl, &raw, At { line: 1, col: 1 });
        problems.extend(it.diags);
        d
    });
    Got::Found { json, data, problems }
}
