//! `adm search`: find instances by conditions across the closed world.

use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::index::{Index, Row};
use crate::layout::Address;
use crate::model::{ir, path};
use crate::query::{self, Cond};
use crate::syntax::ast::CmpOp;
use crate::value::canon::{self, CEnt, InvalidSlot};
use rayon::prelude::*;
use schemars::JsonSchema;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Results shown before `--all`.
pub const GUARD: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Updated,
    Id,
    Relevance,
}

impl std::str::FromStr for Sort {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "updated" => Ok(Sort::Updated),
            "id" => Ok(Sort::Id),
            "relevance" => Ok(Sort::Relevance),
            other => Err(format!("--sort takes updated, id or relevance, not `{other}`")),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SearchArgs {
    pub entities: Vec<String>,
    pub wheres: Vec<String>,
    pub spec: Option<String>,
    pub pattern: Option<String>,
    pub case_sensitive: bool,
    pub in_field: Option<String>,
    pub show: Vec<String>,
    pub ref_to: Option<String>,
    pub related_to: Option<String>,
    pub values: Option<String>,
    pub count: bool,
    pub sort: Option<Sort>,
    pub offset: usize,
    pub limit: Option<usize>,
    pub all: bool,
}

/// Why a result was found: a value of a condition's field, a matched value, or a reference.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Evidence {
    pub field: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inside: String,
    pub text: String,
}

/// A projected value requested with `--show`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Shown {
    pub path: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Hit {
    pub address: String,
    /// The place inside the instance where it matched (`Day/day-1`), if any.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inside: String,
    pub location: super::Location,
    pub evidence: Vec<Evidence>,
    /// Values requested with `--show` (omitted when `--show` is not given).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<Vec<Shown>>,
    #[serde(skip)]
    order: (i64, i64, usize),
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ValueCount {
    pub value: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct SearchReport {
    pub root: String,
    pub anchor: Anchor,
    /// Matching instances in all.
    pub total: usize,
    pub offset: usize,
    pub results: Vec<Hit>,
    /// `--values`: values of the path among the matches, most first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<ValueCount>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values_path: Option<String>,
    /// `--count`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    pub notes: Vec<super::Note>,
    #[serde(skip)]
    pub shown_limit: Option<usize>,
}

/// One Entity searched: its declaration and index.
struct Target<'w> {
    decl: &'w ir::Entity,
    index: &'w Index,
}

fn arg_error(msg: impl Into<String>) -> CmdError {
    CmdError::cannot_run("invalid-argument", msg)
}

fn ix_err(e: crate::index::IndexError) -> CmdError {
    CmdError::cannot_run("index-error", e.to_string())
}

fn is_file(e: &ir::Entity) -> bool {
    e.repository.as_ref().is_some_and(|r| r.medium != "external")
}

/// The Entities to search (`<Entity>…`).
fn targets<'w>(world: &'w World<'w>, names: &[String], notes: &mut Vec<super::Note>) -> Result<Vec<Target<'w>>, CmdError> {
    let mut out = Vec::new();
    if names.is_empty() {
        for e in world.model.root_entities().filter(|e| is_file(e)) {
            out.push(Target { decl: e, index: &world.own });
        }
        return Ok(out);
    }
    for n in names {
        let Some(decl) = world.model.entity(n) else {
            let roots = world.model.roots_containing(n);
            return Err(arg_error(if roots.is_empty() {
                format!("no root Entity `{n}`")
            } else {
                format!(
                    "`{n}` is inside Aggregate {}: search its root",
                    roots.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ")
                )
            }));
        };
        if !is_file(decl) {
            notes.push(super::Note::ExternalNotSearched { entity: n.clone() });
            continue;
        }
        out.push(Target { decl, index: &world.own });
    }
    Ok(out)
}

/// Find a Specification: `<Spec>` or `<Entity>.<Spec>`.
fn find_spec(world: &World, arg: &str, entities: &[String]) -> Result<(String, ir::Spec), CmdError> {
    let parts: Vec<&str> = arg.split('.').collect();
    let mut all: Vec<(String, ir::Spec)> = Vec::new();
    for e in world.model.root_entities() {
        all.extend(e.specs.iter().map(|s| (e.name.clone(), s.clone())));
    }
    let (entity, name) = match parts.as_slice() {
        [s] => (None, s.to_string()),
        [e, s] => (Some(e.to_string()), s.to_string()),
        _ => return Err(arg_error(format!("`{arg}` is not `[<Entity>.]<Spec>`"))),
    };
    let entity = entity.or_else(|| (entities.len() == 1).then(|| entities[0].clone()));
    let hits: Vec<&(String, ir::Spec)> = all.iter().filter(|(e, s)| s.name == name && entity.as_ref().is_none_or(|x| x == e)).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(arg_error(format!("no Specification `{arg}`"))),
        many => Err(arg_error(format!(
            "`{name}` is a Specification of {}: write <Entity>.{name}",
            many.iter().map(|(e, _)| e.as_str()).collect::<Vec<_>>().join(", ")
        ))),
    }
}

/// Snippet around the first match: up to 30 characters each side.
fn snippet(text: &str, start: usize, end: usize) -> String {
    let before: String = text[..start].chars().rev().take(30).collect::<Vec<_>>().into_iter().rev().collect();
    let after: String = text[end..].chars().take(30).collect();
    let lead = if before.chars().count() < text[..start].chars().count() { "…" } else { "" };
    let tail = if after.chars().count() < text[end..].chars().count() { "…" } else { "" };
    format!("{lead}{before}{}{after}{tail}", &text[start..end]).replace('\n', "⏎")
}

pub fn run(ctx: &Context, args: &SearchArgs) -> Result<SearchReport, CmdError> {
    if args.values.is_some() && args.count {
        return Err(arg_error("--values and --count cannot be used together"));
    }
    if !args.show.is_empty() && (args.count || args.values.is_some()) {
        return Err(arg_error("--show cannot be used with --count or --values"));
    }
    if args.in_field.is_some() && args.pattern.is_none() {
        return Err(arg_error("--in requires --pattern"));
    }
    let model = ctx.open_strict()?;
    let world = World::open(&model)?;
    search(ctx, &world, args)
}

/// The search itself over an opened, fresh world.
pub fn search(ctx: &Context, world: &World, args: &SearchArgs) -> Result<SearchReport, CmdError> {
    let mut notes = Vec::new();
    // Conditions from --where and --spec.
    let mut conds: Vec<Cond> =
        args.wheres.iter().map(|w| Cond::parse(w).map_err(|m| arg_error(format!("--where `{w}`: {m}")))).collect::<Result<_, _>>()?;
    let mut names = args.entities.clone();
    if let Some(s) = &args.spec {
        let (entity, spec) = find_spec(world, s, &args.entities)?;
        let Some(w) = &spec.where_ else {
            return Err(CmdError::result(
                "spec-without-where",
                format!("{} has no where: judge by criteria: {}", spec.name, spec.criteria),
            ));
        };
        conds.extend(w.iter().map(|c| {
            let op = match c.op.as_str() {
                "=" => CmpOp::Eq,
                "!=" => CmpOp::Ne,
                ">" => CmpOp::Gt,
                ">=" => CmpOp::Ge,
                "<" => CmpOp::Lt,
                "<=" => CmpOp::Le,
                "exists" => CmpOp::Exists,
                _ => CmpOp::Absent,
            };
            Cond::new(&c.path, op, c.value.clone())
        }));
        if names.is_empty() {
            names.push(entity);
        }
    }
    let mut targets = targets(world, &names, &mut notes)?;
    let initial_decls: Vec<&ir::Entity> = targets.iter().map(|t| t.decl).collect();
    // A condition path must exist in some target and its value must fit some target; Entities without
    // the path, or that cannot take the value (another choice, another type), never match.
    let fits = |decl: &ir::Entity, c: &Cond| -> Option<Result<(), String>> {
        let p = c.path.join(".");
        path::resolve_query(decl, &p).ok()?;
        Some(path::check_condition(decl, &p, c.op, c.value.as_deref()))
    };
    for c in &conds {
        let answers: Vec<(&ir::Entity, Result<(), String>)> = targets.iter().filter_map(|t| fits(t.decl, c).map(|r| (t.decl, r))).collect();
        if answers.is_empty() {
            return Err(arg_error(format!(
                "no Entity searched has the field path `{}` · {}",
                c.path.join("."),
                model_hint(&initial_decls)
            )));
        }
        if answers.iter().all(|(_, a)| a.is_err())
            && let Some((_, Err(m))) = answers.iter().find(|(_, a)| a.is_err())
        {
            let matched_decls: Vec<&ir::Entity> = answers.iter().map(|(d, _)| *d).collect();
            let msg = if m.contains("is not an option of") {
                format!("--where `{}`: {m} · {}", c.text(), model_hint(&matched_decls))
            } else {
                format!("--where `{}`: {m}", c.text())
            };
            return Err(arg_error(msg));
        }
    }
    targets.retain(|t| conds.iter().all(|c| matches!(fits(t.decl, c), Some(Ok(())))));
    let active_decls: Vec<&ir::Entity> = targets.iter().map(|t| t.decl).collect();
    let check_decls: &[&ir::Entity] = if active_decls.is_empty() { &initial_decls } else { &active_decls };
    // --values and --in name a field that holds values in some target.
    let value_field = |decl: &ir::Entity, p: &str| -> Option<Result<(), String>> {
        let r = path::resolve(decl, p).ok()?;
        Some(match r.target {
            path::Target::Field(f) if f.kind != "group" => Ok(()),
            path::Target::Field(f) => {
                Err(format!("`{p}` is a group: name one of its sub-fields (`{p}.{}`)", f.fields.first().map_or("…", |x| x.key.as_str())))
            }
            path::Target::Entity(e) => Err(format!(
                "`{p}` is an Entity, not a field: name one of its fields (`{p}.{}`)",
                e.fields.first().map_or("…", |x| x.key.as_str())
            )),
        })
    };
    for (flag, given) in [("--values", &args.values), ("--in", &args.in_field)] {
        let Some(v) = given else { continue };
        if flag == "--in" && v == "id" {
            continue;
        }
        let answers: Vec<Result<(), String>> = check_decls.iter().filter_map(|d| value_field(d, v)).collect();
        if answers.is_empty() {
            return Err(arg_error(format!("{flag}: no Entity searched has the field path `{v}` · {}", model_hint(check_decls))));
        }
        if !answers.iter().any(Result::is_ok)
            && let Some(Err(m)) = answers.into_iter().next()
        {
            return Err(arg_error(format!("{flag}: {m}")));
        }
    }
    // --show names scalar (or id / <Child>.id) paths in at least one target; deduplicate preserving order.
    let show_field = |decl: &ir::Entity, p: &str| -> Option<Result<(), String>> {
        match path::resolve_query(decl, p) {
            Ok(r) => Some(match r.target {
                path::QueryTarget::Id => Ok(()),
                path::QueryTarget::Field(f) if f.kind != "group" => Ok(()),
                path::QueryTarget::Field(f) => Err(format!(
                    "`{p}` is a group: name one of its sub-fields (`{p}.{}`)",
                    f.fields.first().map_or("…", |x| x.key.as_str())
                )),
                path::QueryTarget::Entity(e) => Err(format!(
                    "`{p}` is an Entity, not a field: name one of its fields (`{p}.{}`)",
                    e.fields.first().map_or("…", |x| x.key.as_str())
                )),
            }),
            Err(m) if m.contains("ends at an option") => Some(Err(m)),
            Err(_) => None,
        }
    };
    let mut show_paths: Vec<String> = Vec::new();
    for s in &args.show {
        if !show_paths.contains(s) {
            show_paths.push(s.clone());
        }
    }
    for s in &show_paths {
        let answers: Vec<Result<(), String>> = check_decls.iter().filter_map(|d| show_field(d, s)).collect();
        if answers.is_empty() {
            return Err(arg_error(format!("--show: no Entity searched has the field path `{s}` · {}", model_hint(check_decls))));
        }
        if !answers.iter().any(Result::is_ok)
            && let Some(Err(m)) = answers.into_iter().next()
        {
            return Err(arg_error(format!("--show: {m}")));
        }
    }
    let regex = match &args.pattern {
        Some(p) => Some(
            regex::RegexBuilder::new(p).case_insensitive(!args.case_sensitive).build().map_err(|e| arg_error(format!("--pattern: {e}")))?,
        ),
        None => None,
    };
    // Reference filters: keep each filter's allowed set separate so AND semantics apply to uncertain refs too.
    let mut ref_filters: Vec<(Address, bool, BTreeSet<String>)> = Vec::new();
    let mut ref_evidence: BTreeMap<String, Vec<Evidence>> = BTreeMap::new();
    for (flag, arg, both) in [("--ref-to", &args.ref_to, false), ("--related-to", &args.related_to, true)] {
        let Some(s) = arg else { continue };
        let a = Address::parse(s).ok_or_else(|| arg_error(format!("{flag} `{s}` is not an address")))?;
        let found = related(world, &a, both, &names, &mut notes)?;
        let set: BTreeSet<String> = found.keys().cloned().collect();
        for (k, v) in found {
            ref_evidence.entry(k).or_default().extend(v);
        }
        ref_filters.push((a, both, set));
    }
    let mut hits: Vec<Hit> = Vec::new();
    let mut values: BTreeMap<String, usize> = BTreeMap::new();
    let mut unreadable_entities: BTreeSet<String> = BTreeSet::new();
    let mut invalid_skipped_addrs: BTreeSet<String> = BTreeSet::new();
    let mut incomparable_skipped = 0usize;
    for (a, both, _) in &ref_filters {
        if !*both {
            continue;
        }
        let Ok(decl) = world.entity_of(a) else { continue };
        if !is_file(decl) {
            continue;
        }
        let mut out_paths = Vec::new();
        for t in &targets {
            out_paths.extend(canon::ref_field_paths_to(decl, &t.decl.name));
        }
        if out_paths.is_empty() {
            continue;
        }
        match world.find(a)? {
            Some(row) if row.unparsed => {
                unreadable_entities.insert(a.entity.clone());
            }
            Some(row) if row.broken => {
                let slots = world.own.invalid_slots_of(&a.entity, &a.id).map_err(ix_err)?;
                if out_paths.iter().any(|p| canon::invalid_affects_field(&slots, p)) {
                    invalid_skipped_addrs.insert(a.to_string());
                }
            }
            None if world.own.target_existence_uncertain(decl, &a.id).map_err(ix_err)? => {
                unreadable_entities.insert(a.entity.clone());
            }
            _ => {}
        }
    }
    for t in &targets {
        unreadable_entities.insert(t.decl.name.clone());
        let mut filter_uncertain: Vec<BTreeSet<String>> = Vec::with_capacity(ref_filters.len());
        for (a, _, _) in &ref_filters {
            let rpaths = canon::ref_field_paths_to(t.decl, &a.entity);
            let set = if rpaths.is_empty() {
                BTreeSet::new()
            } else {
                t.index.ids_with_invalid_affecting_any(&t.decl.name, &rpaths).map_err(ix_err)?
            };
            filter_uncertain.push(set);
        }
        let rows = candidates(t, &conds, args, regex.as_ref(), &ref_filters, &filter_uncertain)?;
        let mut invalid_map: BTreeMap<String, Vec<InvalidSlot>> = BTreeMap::new();
        for row in &rows {
            if !row.unparsed && row.broken {
                let slots = t.index.invalid_slots_of(&t.decl.name, &row.id).map_err(ix_err)?;
                if !slots.is_empty() {
                    invalid_map.insert(row.id.clone(), slots);
                }
            }
        }
        let decl = t.decl;
        struct JudgedRow {
            hit: Option<Hit>,
            invalid_addr: Option<String>,
            incomparable: bool,
            vals: Vec<String>,
        }
        let judged: Vec<JudgedRow> = rows
            .par_iter()
            .map(|row| {
                let skip = || JudgedRow { hit: None, invalid_addr: None, incomparable: false, vals: vec![] };
                if row.unparsed {
                    return Ok(skip());
                }
                let address = format!("{}/{}", decl.name, row.id);
                let mut ref_maybe = false;
                for (idx, (_, _, allowed_i)) in ref_filters.iter().enumerate() {
                    if !allowed_i.contains(&address) {
                        if filter_uncertain[idx].contains(&row.id) {
                            ref_maybe = true;
                        } else {
                            return Ok(skip());
                        }
                    }
                }
                let ent = row.canonical(decl)?;
                let slots: &[InvalidSlot] = invalid_map.get(&row.id).map(Vec::as_slice).unwrap_or(&[]);
                let mut evidence: Vec<Evidence> = ref_evidence.get(&address).cloned().unwrap_or_default();
                let mut inside = String::new();
                let mut where_invalid = false;
                let mut where_incomparable = false;
                let where_ok = if !conds.is_empty() {
                    let j = query::judge_with_invalid(decl, &row.id, &ent, slots, &conds);
                    if j.matched {
                        inside = j.witness.first().cloned().unwrap_or_default();
                        evidence.extend(where_evidence(decl, &row.id, &ent, &conds, &j.witness));
                        true
                    } else {
                        where_invalid = j.invalid;
                        where_incomparable = j.incomparable;
                        false
                    }
                } else {
                    true
                };
                if !where_ok && !where_invalid && !where_incomparable {
                    return Ok(skip());
                }
                let mut relevance = 0;
                let mut pattern_invalid = false;
                let pattern_ok = if let Some(re) = &regex {
                    let found = pattern_matches(&ent, &row.id, re, args.in_field.as_deref());
                    if found.is_empty() {
                        pattern_invalid = match args.in_field.as_deref() {
                            Some("id") => false,
                            Some(p) => canon::invalid_affects_field(slots, p),
                            None => !slots.is_empty(),
                        };
                        false
                    } else {
                        relevance = found.len();
                        if inside.is_empty() {
                            inside = found[0].inside.clone();
                        }
                        evidence.extend(found.into_iter().take(3));
                        true
                    }
                } else {
                    true
                };
                if !pattern_ok && !pattern_invalid {
                    return Ok(skip());
                }
                if !where_ok || !pattern_ok || ref_maybe {
                    let invalid = where_invalid || pattern_invalid || ref_maybe;
                    return Ok(JudgedRow {
                        hit: None,
                        invalid_addr: invalid.then_some(address),
                        incomparable: !invalid && where_incomparable,
                        vals: vec![],
                    });
                }
                let (vals, values_invalid) = match &args.values {
                    Some(v) => (query::values_at(&ent, v).into_iter().map(|(_, t)| t).collect(), canon::invalid_affects_field(slots, v)),
                    None => (vec![], false),
                };
                let shown = (!show_paths.is_empty()).then(|| {
                    show_paths
                        .iter()
                        .filter_map(|p| {
                            let r = path::resolve_query(decl, p).ok()?;
                            let scalar = matches!(r.target, path::QueryTarget::Id)
                                || matches!(r.target, path::QueryTarget::Field(f) if f.kind != "group");
                            scalar.then(|| Shown { path: p.clone(), value: query::project(&row.id, &ent, &r) })
                        })
                        .collect()
                });
                let order = (row.mtime_ms.unwrap_or(i64::MIN), row.line.map_or(i64::MIN, i64::from), relevance);
                let invalid_addr = values_invalid.then(|| address.clone());
                Ok(JudgedRow {
                    hit: Some(Hit { address, inside, location: row.place(), evidence, shown, order }),
                    invalid_addr,
                    incomparable: false,
                    vals,
                })
            })
            .collect::<Result<_, crate::index::IndexError>>()
            .map_err(ix_err)?;
        for JudgedRow { hit, invalid_addr, incomparable, vals } in judged {
            let had_invalid = if let Some(addr) = invalid_addr {
                invalid_skipped_addrs.insert(addr);
                true
            } else {
                false
            };
            incomparable_skipped += usize::from(!had_invalid && incomparable);
            for v in vals {
                *values.entry(v).or_default() += 1;
            }
            if let Some(h) = hit {
                hits.push(h);
            }
        }
    }
    let invalid_skipped = invalid_skipped_addrs.len();
    let unreadable_vec: Vec<String> = unreadable_entities.into_iter().collect();
    let unreadable = world.own.unreadable_count(&unreadable_vec).map_err(ix_err)?;
    let sort = args.sort.unwrap_or(if regex.is_some() { Sort::Relevance } else { Sort::Updated });
    match sort {
        Sort::Id => hits.sort_by(|a, b| a.address.cmp(&b.address)),
        Sort::Relevance => hits.sort_by(|a, b| b.order.2.cmp(&a.order.2).then_with(|| a.address.cmp(&b.address))),
        Sort::Updated => hits.sort_by(|a, b| {
            // Instances with a time first (newest first), then jsonl lines (last appended first).
            b.order.0.cmp(&a.order.0).then_with(|| b.order.1.cmp(&a.order.1)).then_with(|| a.address.cmp(&b.address))
        }),
    }
    let total = hits.len();
    if total == 0 && args.pattern.as_deref().is_some_and(has_escaped_pipe) {
        notes.push(super::Note::PatternEscapedOr);
    }
    let mut final_notes = Vec::new();
    if unreadable > 0 {
        final_notes.push(super::Note::UnreadablePlaces { count: unreadable });
    }
    if invalid_skipped > 0 {
        final_notes.push(super::Note::InvalidValues { count: invalid_skipped });
    }
    if incomparable_skipped > 0 {
        final_notes.push(super::Note::IncomparableDates { count: incomparable_skipped });
    }
    for n in notes {
        if !final_notes.contains(&n) {
            final_notes.push(n);
        }
    }
    let mut report = SearchReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        total,
        offset: args.offset,
        results: vec![],
        values: None,
        values_path: args.values.clone(),
        count: None,
        notes: final_notes,
        shown_limit: None,
    };
    if args.count {
        report.count = Some(total);
        return Ok(report);
    }
    if args.values.is_some() {
        let mut v: Vec<ValueCount> = values.into_iter().map(|(value, count)| ValueCount { value, count }).collect();
        v.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
        report.values = Some(v);
        return Ok(report);
    }
    let limit = match (args.limit, args.all) {
        (Some(l), _) => l,
        (None, true) => total,
        (None, false) => GUARD,
    };
    report.shown_limit = Some(limit);
    report.results = hits.into_iter().skip(args.offset).take(limit).collect();
    Ok(report)
}

/// Instances worth judging: narrowed by the index, never judged by it.
fn candidates(
    t: &Target,
    conds: &[Cond],
    args: &SearchArgs,
    regex: Option<&regex::Regex>,
    ref_filters: &[(Address, bool, BTreeSet<String>)],
    filter_uncertain: &[BTreeSet<String>],
) -> Result<Vec<Row>, CmdError> {
    let mut ids: Option<BTreeSet<String>> = None;
    let mut narrow = |set: BTreeSet<String>| {
        ids = Some(match ids.take() {
            Some(prev) => prev.intersection(&set).cloned().collect(),
            None => set,
        });
    };
    let prefix = format!("{}/", t.decl.name);
    for (idx, (_, _, allowed_i)) in ref_filters.iter().enumerate() {
        let mut set: BTreeSet<String> = allowed_i.iter().filter_map(|a| a.strip_prefix(&prefix).map(str::to_string)).collect();
        set.extend(filter_uncertain[idx].iter().cloned());
        narrow(set);
    }
    for c in conds {
        if c.path.len() == 1 && c.path[0] == "id" && c.op == CmpOp::Eq {
            narrow(BTreeSet::from([c.value.clone().unwrap_or_default()]));
            continue;
        }
        let p = c.path.join(".");
        let Ok(r) = path::resolve(t.decl, &p) else { continue };
        let path::Target::Field(f) = r.target else { continue };
        let v = c.value.as_deref().unwrap_or_default();
        let invalid_ids = || t.index.ids_with_invalid_affecting(&t.decl.name, &p).map_err(ix_err);
        match (c.op, f.kind.as_str()) {
            (CmpOp::Eq, "text" | "ref" | "choice") => match t.index.ids_with_text(&t.decl.name, &p, v).map_err(ix_err)? {
                Some(mut ids) => {
                    ids.extend(invalid_ids()?);
                    narrow(ids);
                }
                // A long text: narrow by its words in FTS; the final judgment stays with `query::judge`.
                None => {
                    if let Some(mut ids) = t.index.fts_candidates(&t.decl.name, &[v.to_string()]).map_err(ix_err)? {
                        ids.extend(invalid_ids()?);
                        narrow(ids);
                    }
                }
            },
            (CmpOp::Eq | CmpOp::Gt | CmpOp::Ge | CmpOp::Lt | CmpOp::Le, "number") => {
                let n = crate::value::scalar::parse_number(v).unwrap_or(0.0);
                let (lo, hi) = match c.op {
                    CmpOp::Eq => (n, n),
                    CmpOp::Gt | CmpOp::Ge => (n, f64::MAX),
                    _ => (f64::MIN, n),
                };
                let mut set = t.index.ids_with_number(&t.decl.name, &p, lo, hi).map_err(ix_err)?;
                set.extend(invalid_ids()?);
                narrow(set);
            }
            (CmpOp::Eq | CmpOp::Gt | CmpOp::Ge | CmpOp::Lt | CmpOp::Le, "date") => {
                // Written dates sort as text; a two-day margin covers offsets and date-only rules.
                // Only a date-only value is comparable with every written date; otherwise judge all so
                // offset mismatches are counted.
                let Some(crate::value::scalar::DateVal::Date(day)) = crate::value::scalar::parse_date(v) else {
                    continue;
                };
                let shift = |n: i32| day.checked_add(jiff::Span::new().days(n)).map(|d| d.to_string()).unwrap_or_default();
                let (lo, hi) = match c.op {
                    CmpOp::Eq => (shift(-2), shift(2) + "~"),
                    CmpOp::Gt | CmpOp::Ge => (shift(-2), "~".to_string()),
                    _ => (String::new(), shift(2) + "~"),
                };
                let mut set = t.index.ids_with_text_range(&t.decl.name, &p, &lo, &hi).map_err(ix_err)?;
                set.extend(invalid_ids()?);
                narrow(set);
            }
            _ => {}
        }
    }
    if let (Some(_), Some(p)) = (regex, &args.pattern)
        && let Some(lits) = literals(p, !args.case_sensitive)
        && let Some(mut set) = t.index.fts_candidates(&t.decl.name, &lits).map_err(ix_err)?
    {
        match args.in_field.as_deref() {
            Some("id") => {}
            Some(fp) => set.extend(t.index.ids_with_invalid_affecting(&t.decl.name, fp).map_err(ix_err)?),
            None => set.extend(t.index.ids_with_any_invalid(&t.decl.name).map_err(ix_err)?),
        }
        narrow(set);
    }
    match ids {
        Some(ids) => t.index.rows_by_ids(&t.decl.name, &ids).map_err(ix_err),
        None => t.index.rows(&t.decl.name).map_err(ix_err),
    }
}

/// Literals that begin every match of a pattern, lowercased: the index narrows by them.
/// `None` when the pattern has no such finite set.
pub fn literals(pattern: &str, case_insensitive: bool) -> Option<Vec<String>> {
    use regex_syntax::hir::literal::{ExtractKind, Extractor};
    let hir = regex_syntax::ParserBuilder::new().case_insensitive(case_insensitive).build().parse(pattern).ok()?;
    let mut ex = Extractor::new();
    ex.kind(ExtractKind::Prefix).limit_class(16).limit_total(256);
    let seq = ex.extract(&hir);
    let mut out: Vec<String> = Vec::new();
    for lit in seq.literals()? {
        let s = crate::index::fold(std::str::from_utf8(lit.as_bytes()).ok()?);
        crate::index::fts_query(&s)?;
        if !out.contains(&s) {
            out.push(s);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Values of the condition fields, at the matched element when there is one.
fn where_evidence(decl: &ir::Entity, id: &str, ent: &CEnt, conds: &[Cond], witness: &[String]) -> Vec<Evidence> {
    let mut out: Vec<Evidence> = Vec::new();
    let mut seen = BTreeSet::new();
    for c in conds {
        let p = c.path.join(".");
        if !seen.insert(p.clone()) {
            continue;
        }
        let vals = query::values_at_with_id(decl, id, ent, &p);
        let at_witness: Vec<&(String, String)> = vals
            .iter()
            .filter(|(place, _)| witness.is_empty() || place.is_empty() || witness.iter().any(|w| query::same_branch(w, place)))
            .collect();
        if at_witness.is_empty() {
            out.push(Evidence { field: p, inside: String::new(), text: "(absent)".into() });
            continue;
        }
        for (place, text) in at_witness.into_iter().take(3) {
            out.push(Evidence { field: p.clone(), inside: place.clone(), text: text.clone() });
        }
    }
    out
}

/// Next-step hint pointing at `adm model` for schema-mismatch search errors.
fn model_hint(decls: &[&ir::Entity]) -> String {
    match decls {
        [only] => format!("run adm model {}", only.name),
        _ => "run adm model <Entity>".into(),
    }
}

/// True when `pattern` contains an unescaped `\|` (odd count of backslashes before `|`).
fn has_escaped_pipe(pattern: &str) -> bool {
    let mut backslashes = 0usize;
    for c in pattern.chars() {
        if c == '\\' {
            backslashes += 1;
        } else {
            if c == '|' && backslashes % 2 == 1 {
                return true;
            }
            backslashes = 0;
        }
    }
    false
}

/// Leaves (and the id) a pattern finds, in written order.
fn pattern_matches(ent: &CEnt, id: &str, re: &regex::Regex, field: Option<&str>) -> Vec<Evidence> {
    let mut out = Vec::new();
    if field.is_none_or(|f| f == "id")
        && let Some(m) = re.find(id)
    {
        out.push(Evidence { field: "id".into(), inside: String::new(), text: snippet(id, m.start(), m.end()) });
    }
    for l in canon::leaves(ent) {
        if field.is_some_and(|f| f != l.field_path) {
            continue;
        }
        if let Some(m) = re.find(&l.text) {
            out.push(Evidence { field: l.field_path, inside: l.child_path, text: snippet(&l.text, m.start(), m.end()) });
        }
    }
    out
}

/// Addresses that point at `a` (and, with `both`, that `a` points at), with the field of each reference.
fn related(
    world: &World,
    a: &Address,
    both: bool,
    entity_filter: &[String],
    notes: &mut Vec<super::Note>,
) -> Result<BTreeMap<String, Vec<Evidence>>, CmdError> {
    let mut out: BTreeMap<String, Vec<Evidence>> = BTreeMap::new();
    let decl = world.entity_of(a).map_err(arg_error)?;
    let mut add = |addr: String, field: String, inside: String, text: String| {
        out.entry(addr).or_default().push(Evidence { field, inside, text });
    };
    for r in world.own.refs_to(a).map_err(ix_err)? {
        add(format!("{}/{}", r.from_entity, r.from_id), r.field_path, r.from_path, a.to_string());
    }
    for e in world.model.root_entities() {
        if !is_file(e) && super::check::targets_of(e).contains(&a.entity) {
            notes.push(super::Note::ExternalIncomingNotIndexed { entity: e.name.clone() });
        }
    }
    if both {
        if !is_file(decl) {
            notes.push(super::Note::ExternalOutgoingUnknown { entity: a.entity.clone() });
        } else {
            let mut omitted_external: BTreeSet<String> = BTreeSet::new();
            for r in world.own.refs_from(&a.entity, &a.id).map_err(ix_err)? {
                if world.entity_of(&r.to).is_ok_and(|target_decl| !is_file(target_decl)) {
                    if entity_filter.is_empty() {
                        omitted_external.insert(r.to.entity.clone());
                    }
                    continue;
                }
                let from = if r.from_path.is_empty() { r.field_path.clone() } else { format!("{} › {}", r.from_path, r.field_path) };
                add(r.to.to_string(), format!("← {a} {from}"), String::new(), String::new());
            }
            for entity in omitted_external {
                notes.push(super::Note::ExternalOutgoingNotListed { entity });
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::has_escaped_pipe;

    #[test]
    fn escaped_pipe_detection() {
        assert!(has_escaped_pipe(r"a\|b"));
        assert!(has_escaped_pipe(r"a\\\|b"));
        assert!(!has_escaped_pipe("a|b"));
        assert!(!has_escaped_pipe(r"a\\|b"));
        assert!(!has_escaped_pipe("plain"));
    }
}
