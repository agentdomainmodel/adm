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
}

/// What a reference reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RefStatus {
    Found,
    Missing,
    /// An external store: `adm read` runs its `op get`.
    External,
    /// The target Entity's place could not be read: existence cannot be confirmed.
    Unreadable,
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
        if args.target.is_none() {
            report.diagnostics.extend(crate::awareness::evaluate(&ctx.root, &ctx.load).diagnostics);
        }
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
            let mut layer3 = world.own.problems().map_err(ix_err)?;
            let mut suppressed = SuppressedUnreadable::default();
            layer3.extend(ref_problems(&world, &mut suppressed)?);
            if args.check_external {
                layer3.extend(external_problems(&world, &mut suppressed)?);
            }
            diag::sort(&mut layer3);
            report.diagnostics.extend(layer3);
            let count = suppressed.count(&world.own).map_err(ix_err)?;
            if count > 0 {
                report.notes.push(super::Note::UnreadablePlaces { count });
            }
            report.diagnostics.extend(crate::awareness::evaluate(&ctx.root, &ctx.load).diagnostics);
        }
        Some(target) => {
            // Declaration problems stay visible only when they are errors of the own model.
            report.diagnostics.retain(|d| d.is_error());
            let one = single(&world, target, args.check_external)?;
            report.diagnostics.extend(one.0);
            report.instance = Some(one.1);
        }
    }
    Ok(finish(report))
}

/// Distinct unreadable places that actually blocked reference verification (preventing unrelated sibling
/// parse errors from inflating the `UnreadablePlaces` count).
#[derive(Default)]
struct SuppressedUnreadable {
    place_paths: std::collections::BTreeSet<String>,
    jsonl_entities: std::collections::BTreeSet<String>,
}

impl SuppressedUnreadable {
    fn record(&mut self, place: crate::index::UnreadablePlace, is_jsonl_lines: bool) {
        if is_jsonl_lines {
            self.jsonl_entities.insert(place.entity);
        } else {
            self.place_paths.insert(place.path);
        }
    }

    fn count(&self, index: &crate::index::Index) -> Result<usize, crate::index::IndexError> {
        let jsonl: Vec<String> = self.jsonl_entities.iter().cloned().collect();
        Ok(self.place_paths.len() + index.file_unindexed_count(&jsonl)?)
    }
}

/// Reference problems of every indexed instance: a join for file targets.
/// Suppresses `ref-missing` when the target Entity's place has unreadable data that makes existence uncertain.
fn ref_problems(world: &World, suppressed: &mut SuppressedUnreadable) -> Result<Vec<Diagnostic>, CmdError> {
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let mut out = Vec::new();
    for r in world.own.dangling_local().map_err(ix_err)? {
        let Some(target_decl) = world.model.entity(&r.to.entity) else {
            continue;
        };
        if target_decl.repository.as_ref().is_some_and(|x| x.medium == "external") {
            continue;
        }
        if let Some((u, is_jsonl_lines)) = world.own.unreadable_blocking_target(target_decl, &r.to.id).map_err(ix_err)? {
            suppressed.record(u, is_jsonl_lines);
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
    Ok(out)
}

/// Check local file `ref`s returned inside an external `op get` payload (1-hop: external-to-external refs are not followed).
fn check_external_payload_refs(
    world: &World,
    decl: &ir::Entity,
    address: &str,
    data: &canon::CEnt,
    out: &mut Vec<Diagnostic>,
    suppressed: &mut SuppressedUnreadable,
) -> Result<(), CmdError> {
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let label = format!("op get {address}");
    for r in canon::refs(decl, data) {
        let Some(a) = Address::parse(&r.target) else { continue };
        let Ok(target_decl) = world.entity_of(&a) else { continue };
        if target_decl.repository.as_ref().is_some_and(|x| x.medium == "external") {
            continue; // 1-hop limit: do not recursively invoke op get for external targets
        }
        if matches!(world.target(&a)?, Target::Missing) {
            if let Some((u, is_jsonl_lines)) = world.own.unreadable_blocking_target(target_decl, &a.id).map_err(ix_err)? {
                suppressed.record(u, is_jsonl_lines);
            } else {
                out.push(Diagnostic::error(
                    codes::REF_MISSING,
                    label.clone(),
                    r.at.line,
                    Some(r.at.col),
                    format!("`{}` points at {}, which does not exist", r.field_path, r.target),
                ));
            }
        }
    }
    Ok(())
}

/// `--check-external`: run `op get` once per external address the instances point at (`spec/03` 4.3).
fn external_problems(world: &World, suppressed: &mut SuppressedUnreadable) -> Result<Vec<Diagnostic>, CmdError> {
    use crate::instance::external::{Got, get};
    use std::collections::BTreeMap;
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, Got> = BTreeMap::new();
    let mut agent_noted: std::collections::BTreeSet<String> = Default::default();
    let refs = world.own.refs_all().map_err(|e| CmdError::cannot_run("index-error", e.to_string()))?;
    for r in refs {
        let Ok(decl) = world.entity_of(&r.to) else { continue };
        if !decl.repository.as_ref().is_some_and(|x| x.medium == "external") {
            continue;
        }
        let address = r.to.to_string();
        let fresh = !seen.contains_key(&address);
        let got = seen.entry(address.clone()).or_insert_with(|| get(world.model, decl, &address, &r.to.id, false));
        let at = |code: &str, msg: String| Diagnostic::error(code, r.path.clone(), r.line, Some(r.col), msg);
        match got {
            Got::Found { data, problems, .. } => {
                if fresh {
                    out.extend(problems.iter().cloned());
                    if let Some(ent) = data {
                        check_external_payload_refs(world, decl, &address, ent, &mut out, suppressed)?;
                    }
                }
            }
            Got::Missing => out.push(at(codes::REF_MISSING, format!("`{}` points at {address}: op get returned null", r.field_path))),
            Got::Failed(why) => out.push(at(codes::EXTERNAL_GET_FAILED, format!("`{}` → {address}: {why}", r.field_path))),
            Got::Agent(_) | Got::Skill { .. } => {
                if agent_noted.insert(r.to.entity.clone()) {
                    out.push(Diagnostic::warning(
                        codes::EXTERNAL_GET_SKIPPED,
                        r.path.clone(),
                        r.line,
                        Some(r.col),
                        format!("{}: op get is performed by the agent: references to it are not checked by adm", r.to.entity),
                    ));
                }
            }
        }
    }
    Ok(out)
}

fn single(world: &World, target: &str, check_external: bool) -> Result<(Vec<Diagnostic>, InstanceCheck), CmdError> {
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let model = world.model;
    let loc = locate(model, target)?;
    let decl = loc.entity;
    let address = loc.addr.to_string();
    let source_is_external = decl.repository.as_ref().is_some_and(|r| r.medium == "external");
    let (data, mut diags, (location, command), file) = if source_is_external {
        use crate::instance::external::{Got, get, get_command};
        let label = format!("op get {address}");
        let shown = (None, get_command(decl, &loc.addr.id));
        match get(model, decl, &address, &loc.addr.id, false) {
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
        let found = match world.find(&loc.addr)? {
            Some(row) => row,
            None => {
                if let Some((u, is_jsonl_lines)) = world.own.unreadable_blocking_target(decl, &loc.addr.id).map_err(ix_err)? {
                    let msg = if is_jsonl_lines {
                        format!("cannot confirm {}: `{}` has unreadable lines · run adm check", loc.addr, u.path)
                    } else {
                        format!("cannot read {}: `{}` ({}) · run adm check", loc.addr, u.path, u.message)
                    };
                    return Err(CmdError::result(codes::PARSE_ERROR, msg));
                }
                return Err(not_found(&loc.addr));
            }
        };
        let read = instance::read_row(model, decl, &found);
        let Some(inst) = read.instances.into_iter().next() else { return Err(not_found(&loc.addr)) };
        let mut d = read.diags;
        if decl.repository.as_ref().is_some_and(|r| r.medium == "jsonl") {
            d.extend(world.own.duplicate_id_problems(&found.path, &loc.addr.id).map_err(ix_err)?);
        }
        let location = super::Location { file: inst.file.clone(), line: inst.line, column: None };
        (inst.data, d, (Some(location), None), inst.file)
    };
    let mut outgoing = Vec::new();
    let mut suppressed = SuppressedUnreadable::default();
    let mut ext_seen: std::collections::BTreeMap<String, crate::instance::external::Got> = std::collections::BTreeMap::new();
    let mut ext_agent_noted: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for r in canon::refs(decl, &data) {
        let at = r.at;
        let parsed = Address::parse(&r.target);
        let (location, status) = match parsed.as_ref().map(|a| world.target(a)).transpose()? {
            Some(Target::Found(l)) => (Some(l), RefStatus::Found),
            Some(Target::External) => {
                // 1-hop limit: if the checked target itself was fetched via `op get`, do not recurse into
                // further external targets.
                if check_external
                    && !source_is_external
                    && let Some(a) = &parsed
                    && let Ok(ext_decl) = world.entity_of(a)
                {
                    use crate::instance::external::{Got, get};
                    let ext_addr = a.to_string();
                    let fresh = !ext_seen.contains_key(&ext_addr);
                    let got = ext_seen.entry(ext_addr.clone()).or_insert_with(|| get(model, ext_decl, &ext_addr, &a.id, false));
                    let err_at = |code: &str, msg: String| Diagnostic::error(code, file.clone(), at.line, Some(at.col), msg);
                    match got {
                        Got::Found { data: ext_data, problems, .. } => {
                            if fresh {
                                diags.extend(problems.iter().cloned());
                                if let Some(ent) = ext_data {
                                    check_external_payload_refs(world, ext_decl, &ext_addr, ent, &mut diags, &mut suppressed)?;
                                }
                            }
                            (None, RefStatus::External)
                        }
                        Got::Missing => {
                            diags
                                .push(err_at(codes::REF_MISSING, format!("`{}` points at {ext_addr}: op get returned null", r.field_path)));
                            (None, RefStatus::Missing)
                        }
                        Got::Failed(why) => {
                            diags.push(err_at(codes::EXTERNAL_GET_FAILED, format!("`{}` → {ext_addr}: {why}", r.field_path)));
                            (None, RefStatus::External)
                        }
                        Got::Agent(_) | Got::Skill { .. } => {
                            if ext_agent_noted.insert(a.entity.clone()) {
                                diags.push(Diagnostic::warning(
                                    codes::EXTERNAL_GET_SKIPPED,
                                    file.clone(),
                                    at.line,
                                    Some(at.col),
                                    format!("{}: op get is performed by the agent: references to it are not checked by adm", a.entity),
                                ));
                            }
                            (None, RefStatus::External)
                        }
                    }
                } else {
                    (None, RefStatus::External)
                }
            }
            Some(Target::Missing) => {
                let blocked = match parsed.as_ref().and_then(|a| world.entity_of(a).ok().map(|td| (a, td))) {
                    Some((a, td)) => world.own.unreadable_blocking_target(td, &a.id).map_err(ix_err)?,
                    None => None,
                };
                if let Some((u, is_jsonl_lines)) = blocked {
                    suppressed.record(u, is_jsonl_lines);
                    (None, RefStatus::Unreadable)
                } else {
                    diags.push(Diagnostic::error(
                        codes::REF_MISSING,
                        file.clone(),
                        at.line,
                        Some(at.col),
                        format!("`{}` points at {}, which does not exist", r.field_path, r.target),
                    ));
                    (None, RefStatus::Missing)
                }
            }
            None => (None, RefStatus::Missing),
        };
        outgoing.push(RefLine { address: r.target, field: r.field_path, inside: r.child_path, location, status });
    }
    diag::sort(&mut diags);
    // Incoming: references written in this model's instances.
    let wanted = address.clone();
    let mut incoming = Vec::new();
    let mut incoming_addrs = std::collections::BTreeSet::new();
    for r in world.own.refs_to(&loc.addr).map_err(ix_err)? {
        let row = world.own.get(&r.from_entity, &r.from_id).map_err(ix_err)?;
        let location = super::Location::line(r.path.clone(), row.as_ref().and_then(|row| row.line).unwrap_or(r.line));
        let from_addr = format!("{}/{}", r.from_entity, r.from_id);
        incoming_addrs.insert(from_addr.clone());
        incoming.push(RefLine {
            address: from_addr,
            field: r.field_path,
            inside: r.from_path,
            location: Some(location),
            status: RefStatus::Found,
        });
    }
    let mut notes = Vec::new();
    let mut incoming_unreadable_entities: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut invalid_incoming = 0usize;
    for e in model.root_entities() {
        if !targets_of(e).contains(&loc.addr.entity) {
            continue;
        }
        if e.repository.as_ref().is_some_and(|r| r.medium == "external") {
            notes.push(super::Note::ExternalIncomingNotIndexed { entity: e.name.clone() });
        } else {
            incoming_unreadable_entities.insert(e.name.clone());
            let rpaths = canon::ref_field_paths_to(e, &loc.addr.entity);
            if !rpaths.is_empty() {
                for id in world.own.ids_with_invalid_affecting_any(&e.name, &rpaths).map_err(ix_err)? {
                    if !incoming_addrs.contains(&format!("{}/{id}", e.name)) {
                        invalid_incoming += 1;
                    }
                }
            }
        }
    }
    // Combine distinct unreadable places from incoming-referencing entities and outgoing blocked targets.
    for e in &incoming_unreadable_entities {
        for u in world.own.unreadable_places_of(e).map_err(ix_err)? {
            suppressed.record(u, false);
        }
        suppressed.jsonl_entities.insert(e.clone());
    }
    let unreadable = suppressed.count(&world.own).map_err(ix_err)?;
    if unreadable > 0 {
        notes.push(super::Note::UnreadablePlaces { count: unreadable });
    }
    if invalid_incoming > 0 {
        notes.push(super::Note::InvalidValues { count: invalid_incoming });
    }
    let invariants = model
        .entity_ast(&decl.name)
        .map(|a| {
            a.invariants
                .iter()
                .map(|t| {
                    let end = t.pos.line + if t.multiline { t.line_count } else { 0 };
                    let start = if t.multiline { t.pos.line - 1 } else { t.pos.line };
                    Source { source: dedent(&model.source_lines(start, end)), span: model.span(crate::syntax::ast::Lines { start, end }) }
                })
                .collect()
        })
        .unwrap_or_default();
    let check = InstanceCheck {
        address: wanted,
        entity: loc.addr.entity,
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

/// Layer-1 declaration diagnostics of the model.
pub fn declaration_diagnostics(model: &Model) -> Vec<Diagnostic> {
    model.diagnostics.clone()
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
        let r = empty_report(vec![Diagnostic::warning(codes::TEXT_LEADING_QUOTE, ".adm/model.adm", 3, None, "quoted")]);
        assert!(!r.failed());
        assert_eq!(r.warnings, 1);
        assert!(!r.notes.contains(&super::super::Note::DeprecatedDeclarations));
        let text = render::check(&r);
        assert!(!text.contains("adm guide upgrade"), "{text}");
    }
}
