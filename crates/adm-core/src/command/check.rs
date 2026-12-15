//! `adm check`: format checks in three layers (`spec/03` 4, `spec/04` 2.5).

use super::{Anchor, CmdError, Context, locate, not_found};
use crate::diag::{self, Diagnostic, Severity};
use crate::instance::resolve::{Resolver, Target};
use crate::instance::{self, Store};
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
    /// Computed notes (`→ …` lines), such as skipped layers.
    pub notes: Vec<String>,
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
    #[serde(skip_serializing_if = "String::is_empty")]
    pub inside: String,
    /// Where to read it: a file (`file` or `file:line`), or what is known about it.
    pub location: String,
    /// `found`, `missing`, `external`, `unavailable` or `unchecked`.
    pub status: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct InstanceCheck {
    pub address: String,
    pub entity: String,
    pub title: String,
    pub location: String,
    pub invariants: Vec<Source>,
    pub outgoing: Vec<RefLine>,
    pub incoming: Vec<RefLine>,
    pub notes: Vec<String>,
}

const SKIPPED: &str = "instance checks skipped: declaration errors";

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
            report.notes.push(SKIPPED.into());
            return Ok(finish(report));
        }
        Err(e) => return Err(CmdError::from_load(e)),
    };
    report.diagnostics.extend(declaration_diagnostics(&model));
    if model.has_errors() {
        report.notes.push(SKIPPED.into());
        return Ok(finish(report));
    }
    let store = Store::load(&model);
    match &args.target {
        None => {
            report.diagnostics.extend(closed::check(&model, &|e| jsonl_ids(&store, e)));
            let resolver = Resolver::new(&model, &store);
            let mut layer3 = store.diags.clone();
            for inst in store.instances.values() {
                layer3.extend(resolver.check_refs(&model, inst));
            }
            diag::sort(&mut layer3);
            report.diagnostics.extend(layer3);
        }
        Some(target) => {
            // Declaration problems stay visible only when they are errors of the own model.
            report.diagnostics.retain(|d| d.is_error());
            let one = single(&model, &store, target)?;
            report.diagnostics.extend(one.0);
            report.instance = Some(one.1);
        }
    }
    Ok(finish(report))
}

fn jsonl_ids(store: &Store, entity: &str) -> std::collections::BTreeSet<String> {
    store.instances.keys().filter(|(e, _)| e == entity).map(|(_, id)| id.clone()).collect()
}

fn single(model: &Model, store: &Store, target: &str) -> Result<(Vec<Diagnostic>, InstanceCheck), CmdError> {
    let loc = locate(model, target)?;
    let owner = loc.owner;
    let decl = loc.entity;
    if decl.repository.as_ref().is_some_and(|r| r.medium == "external") {
        return Err(CmdError::cannot_run(
            "external-not-supported",
            format!("{} is an external Entity: checking it runs its op get (not yet available)", loc.addr.qualified_entity()),
        ));
    }
    let read = instance::find(owner, decl, &loc.addr.id).ok_or_else(|| not_found(&loc.addr))?;
    let Some(inst) = read.instances.into_iter().next() else { return Err(not_found(&loc.addr)) };
    let mut diags = read.diags;
    // References are read from the owner's point of view.
    let up_store;
    let res_store: &Store = if std::ptr::eq(owner, model) {
        store
    } else {
        up_store = Store::load(owner);
        &up_store
    };
    let resolver = Resolver::new(owner, res_store);
    diags.extend(resolver.check_refs(owner, &inst));
    diag::sort(&mut diags);
    let mut outgoing = Vec::new();
    for r in canon::refs(decl, &inst.data) {
        let (location, status) = match Address::parse(&r.target).map(|a| resolver.target(&a)) {
            Some(Target::Found(l)) => (l, "found"),
            Some(Target::Missing) | None => ("not found".to_string(), "missing"),
            Some(Target::External) => ("external store: adm read runs its op get".to_string(), "external"),
            Some(Target::Unavailable(why)) => (why, "unavailable"),
            Some(Target::Unchecked) => ("upstream of an upstream: not followed".to_string(), "unchecked"),
        };
        outgoing.push(RefLine { address: r.target, field: r.field_path, inside: r.child_path, location, status: status.into() });
    }
    // Incoming: references written in this model's instances.
    let wanted = loc.addr.to_string();
    let mut incoming = Vec::new();
    for other in store.instances.values() {
        let Some(od) = model.entity(&other.entity) else { continue };
        for r in canon::refs(od, &other.data) {
            if r.target == wanted {
                incoming.push(RefLine {
                    address: format!("{}/{}", other.entity, other.id),
                    field: r.field_path,
                    inside: r.child_path,
                    location: match other.line {
                        Some(_) => other.location(),
                        None => format!("{}:{}", other.file, r.at.line),
                    },
                    status: "found".into(),
                });
            }
        }
    }
    let mut notes = Vec::new();
    let qualified = loc.addr.qualified_entity();
    for e in model.root_entities() {
        if e.repository.as_ref().is_some_and(|r| r.medium == "external") && targets_of(e).contains(&qualified) {
            notes.push(format!("incoming refs from external Entity {} are not indexed", e.name));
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
        location: inst.location(),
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
