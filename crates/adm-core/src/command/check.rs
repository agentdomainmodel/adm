//! `adm check`: format checks in three layers (`spec/03` 4, `spec/04` 2.5).

use super::world::World;
use super::{Anchor, CmdError, Context, locate, not_found};
use crate::diag::{self, Diagnostic, Severity, codes};
use crate::instance;
use crate::instance::resolve::Target;
use crate::layout::{Address, closed};
use crate::model::{LoadError, Model, ir};
use crate::value::canon;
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
    /// Computed facts, such as skipped layers.
    pub notes: Vec<super::Note>,
    /// The single-instance part: Invariants and References (`spec/04` 2.5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<InstanceCheck>,
    /// Whether the text output may cut the list (`--all` lifts it).
    #[serde(skip)]
    pub guard: bool,
}

impl CheckReport {
    pub fn failed(&self) -> bool {
        self.errors > 0
    }
}

/// A declaration piece shown as written.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Source {
    pub source: String,
    pub span: ir::Span,
}

/// One reference into or out of the checked instance.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RefLine {
    /// The other instance's address.
    pub address: String,
    /// Field path of the `ref` (`trip`, `Day.stay`).
    pub field: String,
    /// Place inside the instance holding the `ref` (`Day/day-1`), empty for root fields.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inside: String,
    /// Where the other instance is (when it was found).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<super::Location>,
    pub status: RefStatus,
    /// Why it could not be checked (`unavailable`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What a reference reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RefStatus {
    Found,
    Missing,
    /// An external store: `adm read` runs its `op get`.
    External,
    /// The upstream cannot give instances.
    Unavailable,
    /// An upstream of an upstream: not followed (`spec/01` 6).
    Unchecked,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct InstanceCheck {
    pub address: String,
    pub entity: String,
    pub title: String,
    /// The instance's file (and `jsonl` line); `None` for an external instance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<super::Location>,
    /// The `op get` command run for an external instance (`None` when the agent performs it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    pub invariants: Vec<Source>,
    pub outgoing: Vec<RefLine>,
    pub incoming: Vec<RefLine>,
    pub notes: Vec<super::Note>,
}

/// Run the check. Problems are part of the report; only an unreadable root or a bad argument is a `CmdError`.
pub fn run(ctx: &Context, args: &CheckArgs) -> Result<CheckReport, CmdError> {
    let mut report = CheckReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        target: args.target.clone(),
        diagnostics: vec![],
        errors: 0,
        warnings: 0,
        notes: vec![],
        instance: None,
        guard: !args.all,
    };
    let model = match Model::load(&ctx.root, &ctx.load) {
        Ok(m) => m,
        Err(LoadError::Syntax(d)) => {
            report.diagnostics.push(d);
            report.notes.push(super::Note::InstanceChecksSkipped);
            return Ok(finish(report));
        }
        Err(LoadError::Undeclared(_)) => {
            report.notes.push(super::Note::NoModelDeclared);
            return Ok(finish(report));
        }
        Err(e) => return Err(CmdError::from_load(e)),
    };
    report.diagnostics.extend(declaration_diagnostics(&model));
    if model.has_errors() {
        report.notes.push(super::Note::InstanceChecksSkipped);
        return Ok(finish(report));
    }
    let world = World::open(&model)?;
    match &args.target {
        None => {
            let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
            let mut jsonl_ids = std::collections::BTreeMap::new();
            for e in model.root_entities().filter(|e| e.repository.as_ref().is_some_and(|r| r.medium == "jsonl")) {
                jsonl_ids.insert(e.name.clone(), world.own.ids(&e.name).map_err(ix_err)?);
            }
            report.diagnostics.extend(closed::check(&model, &|e| jsonl_ids.get(e).cloned().unwrap_or_default()));
            let mut layer3 = world.own.problems().map_err(|e| CmdError::cannot_run("index-error", e.to_string()))?;
            layer3.extend(ref_problems(&world)?);
            if args.check_external {
                layer3.extend(external_problems(&world)?);
            }
            diag::sort(&mut layer3);
            report.diagnostics.extend(layer3);
        }
        Some(target) => {
            // Declaration problems stay visible only when they are errors of the own model.
            report.diagnostics.retain(|d| d.is_error());
            let one = single(&world, target)?;
            report.diagnostics.extend(one.0);
            report.instance = Some(one.1);
        }
    }
    Ok(finish(report))
}

/// Reference problems of every indexed instance: a join for local targets, upstream indexes for the rest.
fn ref_problems(world: &World) -> Result<Vec<Diagnostic>, CmdError> {
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let mut out = Vec::new();
    let external = |name: &str| world.model.entity(name).is_none_or(|e| e.repository.as_ref().is_some_and(|r| r.medium == "external"));
    for r in world.own.dangling_local().map_err(ix_err)? {
        if external(&r.to.entity) {
            continue;
        }
        out.push(Diagnostic::error(
            codes::REF_MISSING,
            r.path.clone(),
            r.line,
            Some(r.col),
            format!("`{}` points at {}, which does not exist", r.field_path, r.to),
        ));
    }
    for r in world.own.refs_all().map_err(ix_err)?.into_iter().filter(|r| r.to.alias.is_some()) {
        let at = |code: &str, msg: String| Diagnostic::error(code, r.path.clone(), r.line, Some(r.col), msg);
        match world.target(&r.to) {
            Target::Found(_) | Target::External | Target::Unchecked => {}
            Target::Missing => out.push(at(codes::REF_MISSING, format!("`{}` points at {}, which does not exist", r.field_path, r.to))),
            Target::Unavailable(why) => {
                out.push(at(codes::UPSTREAM_UNAVAILABLE, format!("`{}` → {} cannot be checked: {why}", r.field_path, r.to)))
            }
        }
    }
    Ok(out)
}

/// `--check-external`: run `op get` once per external address the instances point at (`spec/03` 4.3).
fn external_problems(world: &World) -> Result<Vec<Diagnostic>, CmdError> {
    use crate::instance::external::{Got, get};
    use std::collections::BTreeMap;
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, Got> = BTreeMap::new();
    let mut agent_noted: std::collections::BTreeSet<String> = Default::default();
    let refs = world.own.refs_all().map_err(|e| CmdError::cannot_run("index-error", e.to_string()))?;
    for r in refs {
        let Ok((owner, decl)) = world.entity_of(&r.to) else { continue };
        if !decl.repository.as_ref().is_some_and(|x| x.medium == "external") {
            continue;
        }
        let address = r.to.to_string();
        let fresh = !seen.contains_key(&address);
        let got = seen.entry(address.clone()).or_insert_with(|| get(owner, decl, &address, &r.to.id, false));
        let at = |code: &str, msg: String| Diagnostic::error(code, r.path.clone(), r.line, Some(r.col), msg);
        match got {
            Got::Found { problems, .. } => {
                if fresh {
                    out.extend(problems.iter().cloned());
                }
            }
            Got::Missing => out.push(at(codes::REF_MISSING, format!("`{}` points at {address}: op get returned null", r.field_path))),
            Got::Failed(why) => out.push(at(codes::EXTERNAL_GET_FAILED, format!("`{}` → {address}: {why}", r.field_path))),
            Got::Agent(_) | Got::Skill { .. } => {
                if agent_noted.insert(r.to.qualified_entity()) {
                    out.push(Diagnostic::warning(
                        codes::EXTERNAL_GET_SKIPPED,
                        r.path.clone(),
                        r.line,
                        Some(r.col),
                        format!("{}: op get is performed by the agent: references to it are not checked by adm", r.to.qualified_entity()),
                    ));
                }
            }
        }
    }
    Ok(out)
}

/// Where a `ref` written in `owner_alias`'s instance points, seen from the own model.
fn target_from(world: &World, owner_alias: Option<&str>, a: &Address) -> Target {
    match owner_alias {
        None => world.target(a),
        Some(_) if a.alias.is_some() => Target::Unchecked, // an upstream's upstream is not followed
        Some(al) => world.target(&Address { alias: Some(al.to_string()), entity: a.entity.clone(), id: a.id.clone() }),
    }
}

fn single(world: &World, target: &str) -> Result<(Vec<Diagnostic>, InstanceCheck), CmdError> {
    let model = world.model;
    let loc = locate(model, target)?;
    let owner = loc.owner;
    let decl = loc.entity;
    let address = loc.addr.to_string();
    let (data, mut diags, (location, command), file) = if decl.repository.as_ref().is_some_and(|r| r.medium == "external") {
        use crate::instance::external::{Got, get, get_command};
        let label = format!("op get {address}");
        let shown = (None, get_command(decl, &loc.addr.id));
        match get(owner, decl, &address, &loc.addr.id, false) {
            Got::Found { data, problems, .. } => (data.unwrap_or_default(), problems, shown, label),
            Got::Missing => return Err(CmdError::result("not-found", format!("not found: {address} · op get returned null"))),
            Got::Agent(_) | Got::Skill { .. } => (
                Default::default(),
                vec![Diagnostic::warning(
                    codes::EXTERNAL_GET_SKIPPED,
                    label.clone(),
                    1,
                    None,
                    "op get is performed by the agent: not checked by adm",
                )],
                shown,
                label,
            ),
            Got::Failed(why) => {
                (Default::default(), vec![Diagnostic::error(codes::EXTERNAL_GET_FAILED, label.clone(), 1, None, why)], shown, label)
            }
        }
    } else {
        let found =
            world.find(&loc.addr).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?.ok_or_else(|| not_found(&loc.addr))?;
        let read = instance::read_row(owner, decl, &found.row);
        let Some(inst) = read.instances.into_iter().next() else { return Err(not_found(&loc.addr)) };
        let location = super::Location { file: inst.file.clone(), line: inst.line, column: None };
        (inst.data, read.diags, (Some(location), None), inst.file)
    };
    let alias = loc.addr.alias.as_deref();
    let resolve = |a: &Address| target_from(world, alias, a);
    for r in canon::refs(decl, &data) {
        let Some(a) = Address::parse(&r.target) else { continue };
        let at = r.at;
        let d = |code: &str, msg: String| Diagnostic::error(code, file.clone(), at.line, Some(at.col), msg);
        match resolve(&a) {
            Target::Found(_) | Target::External => {}
            Target::Missing => {
                diags.push(d(codes::REF_MISSING, format!("`{}` points at {}, which does not exist", r.field_path, r.target)))
            }
            Target::Unavailable(why) => {
                diags.push(d(codes::UPSTREAM_UNAVAILABLE, format!("`{}` → {} cannot be checked: {why}", r.field_path, r.target)))
            }
            Target::Unchecked => diags.push(Diagnostic::warning(
                codes::REF_UNCHECKED,
                file.clone(),
                at.line,
                Some(at.col),
                format!("`{}` → {} points into an upstream of an upstream: not checked", r.field_path, r.target),
            )),
        }
    }
    diag::sort(&mut diags);
    let mut outgoing = Vec::new();
    for r in canon::refs(decl, &data) {
        let (location, status, reason) = match Address::parse(&r.target).map(|a| resolve(&a)) {
            Some(Target::Found(l)) => (Some(l), RefStatus::Found, None),
            Some(Target::Missing) | None => (None, RefStatus::Missing, None),
            Some(Target::External) => (None, RefStatus::External, None),
            Some(Target::Unavailable(why)) => (None, RefStatus::Unavailable, Some(why)),
            Some(Target::Unchecked) => (None, RefStatus::Unchecked, None),
        };
        outgoing.push(RefLine { address: r.target, field: r.field_path, inside: r.child_path, location, status, reason });
    }
    // Incoming: references written in this model's instances.
    let wanted = address.clone();
    let mut incoming = Vec::new();
    for r in world.own.refs_to(&loc.addr).map_err(|e| CmdError::cannot_run("index-error", e.to_string()))? {
        let row = world.own.get(&r.from_entity, &r.from_id).map_err(|e| CmdError::cannot_run("index-error", e.to_string()))?;
        let location = super::Location::line(r.path.clone(), row.as_ref().and_then(|row| row.line).unwrap_or(r.line));
        incoming.push(RefLine {
            address: format!("{}/{}", r.from_entity, r.from_id),
            field: r.field_path,
            inside: r.from_path,
            location: Some(location),
            status: RefStatus::Found,
            reason: None,
        });
    }
    let mut notes = Vec::new();
    let qualified = loc.addr.qualified_entity();
    for e in model.root_entities() {
        if e.repository.as_ref().is_some_and(|r| r.medium == "external") && targets_of(e).contains(&qualified) {
            notes.push(super::Note::ExternalIncomingNotIndexed { entity: e.name.clone() });
        }
    }
    let invariants = owner
        .entity_ast(&decl.name)
        .map(|a| {
            a.invariants
                .iter()
                .map(|t| {
                    let end = t.pos.line + if t.multiline { t.line_count } else { 0 };
                    let start = if t.multiline { t.pos.line - 1 } else { t.pos.line };
                    Source { source: dedent(&owner.source_lines(start, end)), span: owner.span(crate::syntax::ast::Lines { start, end }) }
                })
                .collect()
        })
        .unwrap_or_default();
    let check = InstanceCheck {
        address: wanted,
        entity: qualified,
        title: decl.title.clone(),
        location,
        command,
        invariants,
        outgoing,
        incoming,
        notes,
    };
    Ok((diags, check))
}

/// Remove the common leading whitespace of declaration lines.
pub fn dedent(s: &str) -> String {
    let n = s.lines().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    s.lines().map(|l| if l.len() >= n { &l[n..] } else { l.trim_start() }).collect::<Vec<_>>().join("\n")
}

/// Every `ref` target named in an Entity's declaration (at any depth).
pub fn targets_of(e: &ir::Entity) -> Vec<String> {
    fn fields(fs: &[ir::Field], out: &mut Vec<String>) {
        for f in fs {
            out.extend(f.targets.iter().cloned());
            fields(&f.fields, out);
            for o in &f.options {
                fields(&o.fields, out);
            }
        }
    }
    let mut out = Vec::new();
    fields(&e.fields, &mut out);
    for c in &e.entities {
        out.extend(targets_of(c));
    }
    out
}

/// Layer 1 of the own model, then the errors of each upstream (isolated, `spec/03` 4.1).
pub fn declaration_diagnostics(model: &Model) -> Vec<Diagnostic> {
    let mut out = model.diagnostics.clone();
    out.extend(model.unopened_upstreams.iter().cloned());
    diag::sort(&mut out);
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
    if r.diagnostics.iter().any(Diagnostic::is_deprecation) && !r.notes.contains(&super::Note::DeprecatedDeclarations) {
        r.notes.push(super::Note::DeprecatedDeclarations);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render;

    fn empty_report(diagnostics: Vec<Diagnostic>) -> CheckReport {
        finish(CheckReport {
            root: "/tmp/model".into(),
            anchor: Anchor::Explicit,
            target: None,
            diagnostics,
            errors: 0,
            warnings: 0,
            notes: vec![],
            instance: None,
            guard: true,
        })
    }

    #[test]
    fn deprecated_warning_surfaces_upgrade_guide_signpost_without_failing() {
        let r = empty_report(vec![Diagnostic::deprecated("deprecated-sample", ".adm/model.adm", 3, None, "sample syntax is deprecated")]);
        assert!(!r.failed());
        assert_eq!(r.errors, 0);
        assert_eq!(r.warnings, 1);
        assert!(r.notes.contains(&super::super::Note::DeprecatedDeclarations));
        let text = render::check(&r);
        assert!(text.contains("warning .adm/model.adm:3 deprecated-sample sample syntax is deprecated"), "{text}");
        assert!(text.contains("→ deprecated declarations found · run adm guide upgrade"), "{text}");
    }

    #[test]
    fn non_deprecation_warning_does_not_add_upgrade_signpost() {
        let r = empty_report(vec![Diagnostic::warning(codes::POLICY_UNUSED, ".adm/model.adm", 3, None, "unused policy")]);
        assert!(!r.failed());
        assert_eq!(r.warnings, 1);
        assert!(!r.notes.contains(&super::super::Note::DeprecatedDeclarations));
        let text = render::check(&r);
        assert!(!text.contains("adm guide upgrade"), "{text}");
    }
}
