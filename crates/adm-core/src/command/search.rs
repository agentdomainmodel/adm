//! `adm search`: find instances by conditions across the closed world (`spec/04` 2.4).

use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::index::{Index, Row};
use crate::layout::Address;
use crate::model::{ir, path};
use crate::query::{self, Cond};
use crate::syntax::ast::CmpOp;
use crate::value::canon::{self, CEnt};
use rayon::prelude::*;
use schemars::JsonSchema;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Results shown before `--all` (`spec/04` 2.4).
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
    pub field: Option<String>,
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

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Hit {
    pub address: String,
    /// The place inside the instance where it matched (`Day/day-1`), if any.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inside: String,
    pub location: super::Location,
    pub evidence: Vec<Evidence>,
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
    /// Files that could not be indexed (parse errors).
    pub not_indexed: usize,
    /// Instances left unmatched because a date comparison mixed offsets.
    pub skipped: usize,
    pub notes: Vec<super::Note>,
    #[serde(skip)]
    pub shown_limit: Option<usize>,
}

/// One Entity searched: its model, index and how addresses are written.
struct Target<'w> {
    decl: &'w ir::Entity,
    index: &'w Index,
    alias: Option<String>,
}

fn t_address(alias: &Option<String>, decl: &ir::Entity, id: &str) -> String {
    match alias {
        Some(a) => format!("{a}.{}/{id}", decl.name),
        None => format!("{}/{id}", decl.name),
    }
}

impl Target<'_> {
    fn qualified(&self) -> String {
        match &self.alias {
            Some(a) => format!("{a}.{}", self.decl.name),
            None => self.decl.name.clone(),
        }
    }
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

/// The Entities to search (`spec/04` 2.4 `<Entity>…`).
fn targets<'w>(world: &'w World<'w>, names: &[String], notes: &mut Vec<super::Note>) -> Result<Vec<Target<'w>>, CmdError> {
    let mut out = Vec::new();
    if names.is_empty() {
        for e in world.model.root_entities().filter(|e| is_file(e)) {
            out.push(Target { decl: e, index: &world.own, alias: None });
        }
        for u in world.model.uses().filter(|u| u.element == crate::model::ir::UseKind::Entity) {
            match world.upstream_model(&u.alias) {
                Ok(up) => {
                    let Some(e) = up.entity(&u.name) else { continue };
                    if !is_file(e) {
                        continue;
                    }
                    let index = world.upstream_index(&u.alias).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?;
                    out.push(Target { decl: e, index, alias: Some(u.alias.clone()) });
                }
                Err(_) => {
                    let unreadable = world.model.upstream(&u.alias).is_some_and(|s| s.model.is_err());
                    let note = super::Note::UpstreamSkipped { alias: u.alias.clone(), unreadable };
                    if !notes.contains(&note) {
                        notes.push(note);
                    }
                }
            }
        }
        return Ok(out);
    }
    for n in names {
        let (alias, name) = match n.split_once('.') {
            Some((a, e)) => (Some(a.to_string()), e.to_string()),
            None => (None, n.clone()),
        };
        let (model, index) = match &alias {
            None => (world.model, &world.own),
            Some(a) => {
                let m = world.upstream_model(a).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?;
                (m, world.upstream_index(a).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?)
            }
        };
        let Some(decl) = model.entity(&name) else {
            let roots = model.roots_containing(&name);
            return Err(arg_error(if roots.is_empty() {
                format!("no root Entity `{n}`")
            } else {
                format!(
                    "`{name}` is inside Aggregate {}: search its root",
                    roots.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ")
                )
            }));
        };
        if !is_file(decl) {
            notes.push(super::Note::ExternalNotSearched { entity: n.clone() });
            continue;
        }
        out.push(Target { decl, index, alias });
    }
    Ok(out)
}

/// Find a Specification: `<Spec>`, `<Entity>.<Spec>` or `<alias>.<Entity>.<Spec>` (`spec/04` 2.4).
fn find_spec(world: &World, arg: &str, entities: &[String]) -> Result<(String, ir::Spec), CmdError> {
    let parts: Vec<&str> = arg.split('.').collect();
    // Every (qualified Entity, spec) visible here: own Entities, used upstream Entities and their added specs.
    let mut all: Vec<(String, ir::Spec)> = Vec::new();
    // Used upstream Entities whose own specs cannot be seen (`D117`).
    let mut unavailable: Vec<(String, String)> = Vec::new();
    for e in world.model.root_entities() {
        all.extend(e.specs.iter().map(|s| (e.name.clone(), s.clone())));
    }
    for u in world.model.uses() {
        let q = format!("{}.{}", u.alias, u.name);
        all.extend(u.specs.iter().map(|s| (q.clone(), s.clone())));
        match world.upstream_model(&u.alias) {
            Ok(up) => {
                if let Some(e) = up.entity(&u.name) {
                    all.extend(e.specs.iter().map(|s| (q.clone(), s.clone())));
                }
            }
            Err(why) => unavailable.push((q.clone(), why)),
        }
    }
    let (entity, name) = match parts.as_slice() {
        [s] => (None, s.to_string()),
        [e, s] => (Some(e.to_string()), s.to_string()),
        [a, e, s] => (Some(format!("{a}.{e}")), s.to_string()),
        _ => return Err(arg_error(format!("`{arg}` is not `[<Entity>.]<Spec>`"))),
    };
    let entity = entity.or_else(|| (entities.len() == 1).then(|| entities[0].clone()));
    let hits: Vec<&(String, ir::Spec)> = all.iter().filter(|(e, s)| s.name == name && entity.as_ref().is_none_or(|x| x == e)).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => {
            let why: Vec<String> =
                unavailable.iter().filter(|(e, _)| entity.as_ref().is_none_or(|x| x == e)).map(|(e, w)| format!("{e}: {w}")).collect();
            if why.is_empty() {
                Err(arg_error(format!("no Specification `{arg}`")))
            } else {
                Err(CmdError::cannot_run(
                    "upstream-unavailable",
                    format!("no Specification `{arg}` found; not searched: {}", why.join("; ")),
                ))
            }
        }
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
    // A condition path must exist in some target and its value must fit some target; Entities without
    // the path, or that cannot take the value (another choice, another type), never match (`spec/04` 2.4, `D116`).
    let fits = |decl: &ir::Entity, c: &Cond| -> Option<Result<(), String>> {
        let p = c.path.join(".");
        path::resolve(decl, &p).ok()?;
        Some(path::check_condition(decl, &p, c.op, c.value.as_deref()))
    };
    for c in &conds {
        let answers: Vec<Result<(), String>> = targets.iter().filter_map(|t| fits(t.decl, c)).collect();
        if answers.is_empty() {
            return Err(arg_error(format!("no Entity searched has the field path `{}`", c.path.join("."))));
        }
        if let Some(Err(m)) = answers.iter().find(|a| a.is_err()).filter(|_| answers.iter().all(Result::is_err)) {
            return Err(arg_error(format!("--where `{}`: {m}", c.text())));
        }
    }
    targets.retain(|t| conds.iter().all(|c| matches!(fits(t.decl, c), Some(Ok(())))));
    // --values and --field name a field that holds values in some target (`spec/04` 2.4).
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
    for (flag, given) in [("--values", &args.values), ("--field", &args.field)] {
        let Some(v) = given else { continue };
        if flag == "--field" && v == "id" {
            continue;
        }
        let answers: Vec<Result<(), String>> = targets.iter().filter_map(|t| value_field(t.decl, v)).collect();
        if answers.is_empty() {
            return Err(arg_error(format!("{flag}: no Entity searched has the field path `{v}`")));
        }
        if !answers.iter().any(Result::is_ok)
            && let Some(Err(m)) = answers.into_iter().next()
        {
            return Err(arg_error(format!("{flag}: {m}")));
        }
    }
    let regex = match &args.pattern {
        Some(p) => Some(
            regex::RegexBuilder::new(p).case_insensitive(!args.case_sensitive).build().map_err(|e| arg_error(format!("--pattern: {e}")))?,
        ),
        None => None,
    };
    // Reference filters: an allowed set of addresses.
    let mut allowed: Option<BTreeSet<String>> = None;
    let mut ref_evidence: BTreeMap<String, Vec<Evidence>> = BTreeMap::new();
    for (flag, arg, both) in [("--ref-to", &args.ref_to, false), ("--related-to", &args.related_to, true)] {
        let Some(s) = arg else { continue };
        let a = Address::parse(s).ok_or_else(|| arg_error(format!("{flag} `{s}` is not an address")))?;
        let found = related(world, &a, both, &mut notes)?;
        let set: BTreeSet<String> = found.keys().cloned().collect();
        for (k, v) in found {
            ref_evidence.entry(k).or_default().extend(v);
        }
        allowed = Some(match allowed {
            Some(prev) => prev.intersection(&set).cloned().collect(),
            None => set,
        });
    }
    // Without Entities named, a reference filter may reach upstream Entities this model does not use
    // (kim's own outgoing refs): they are searched too, so related instances are never filtered out (`spec/04` 2.4).
    if names.is_empty()
        && let Some(set) = &allowed
    {
        let mut extra: BTreeSet<(String, String)> = BTreeSet::new();
        for addr in set {
            let Some(a) = Address::parse(addr) else { continue };
            let Some(alias) = a.alias else { continue };
            if !targets.iter().any(|t| t.alias.as_deref() == Some(alias.as_str()) && t.decl.name == a.entity) {
                extra.insert((alias, a.entity));
            }
        }
        for (alias, entity) in extra {
            let up = world.upstream_model(&alias).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?;
            let Some(decl) = up.entity(&entity).filter(|e| is_file(e)) else { continue };
            let index = world.upstream_index(&alias).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?;
            if conds.iter().all(|c| path::resolve(decl, &c.path.join(".")).is_ok()) {
                targets.push(Target { decl, index, alias: Some(alias) });
            }
        }
    }
    let mut hits: Vec<Hit> = Vec::new();
    let mut values: BTreeMap<String, usize> = BTreeMap::new();
    let mut not_indexed = 0;
    let mut skipped = 0;
    for t in &targets {
        not_indexed += t.index.not_indexed(std::slice::from_ref(&t.decl.name)).map_err(ix_err)?;
        let rows = candidates(t, &conds, args, regex.as_ref(), allowed.as_ref())?;
        let prefix = t.index.prefix().to_string();
        let decl = t.decl;
        let alias = t.alias.clone();
        let judged: Vec<(Option<Hit>, bool, Vec<String>)> = rows
            .par_iter()
            .map(|row| {
                if row.unparsed {
                    return Ok((None, false, vec![]));
                }
                let address = t_address(&alias, decl, &row.id);
                if allowed.as_ref().is_some_and(|a| !a.contains(&address)) {
                    return Ok((None, false, vec![]));
                }
                let ent = row.canonical(decl)?;
                let mut evidence: Vec<Evidence> = ref_evidence.get(&address).cloned().unwrap_or_default();
                let mut inside = String::new();
                if !conds.is_empty() {
                    let j = query::judge(decl, &ent, &conds);
                    if !j.matched {
                        return Ok((None, j.incomparable, vec![]));
                    }
                    inside = j.witness.first().cloned().unwrap_or_default();
                    evidence.extend(where_evidence(&ent, &conds, &j.witness));
                }
                let mut relevance = 0;
                if let Some(re) = &regex {
                    let found = pattern_matches(&ent, &row.id, re, args.field.as_deref());
                    if found.is_empty() {
                        return Ok((None, false, vec![]));
                    }
                    relevance = found.len();
                    if inside.is_empty() {
                        inside = found[0].inside.clone();
                    }
                    evidence.extend(found.into_iter().take(3));
                }
                let vals = match &args.values {
                    Some(v) => query::values_at(&ent, v).into_iter().map(|(_, t)| t).collect(),
                    None => vec![],
                };
                let order = (row.mtime_ms.unwrap_or(i64::MIN), row.line.map_or(i64::MIN, i64::from), relevance);
                Ok((Some(Hit { address, inside, location: row.place(&prefix), evidence, order }), false, vals))
            })
            .collect::<Result<_, crate::index::IndexError>>()
            .map_err(ix_err)?;
        for (hit, incomparable, vals) in judged {
            skipped += usize::from(incomparable);
            for v in vals {
                *values.entry(v).or_default() += 1;
            }
            if let Some(h) = hit {
                hits.push(h);
            }
        }
    }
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
    let mut report = SearchReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        total,
        offset: args.offset,
        results: vec![],
        values: None,
        values_path: args.values.clone(),
        count: None,
        not_indexed,
        skipped,
        notes,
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

/// Instances worth judging: narrowed by the index, never judged by it (`impl/architecture.md` 3.4).
fn candidates(
    t: &Target,
    conds: &[Cond],
    args: &SearchArgs,
    regex: Option<&regex::Regex>,
    allowed: Option<&BTreeSet<String>>,
) -> Result<Vec<Row>, CmdError> {
    let mut ids: Option<BTreeSet<String>> = None;
    let mut narrow = |set: BTreeSet<String>| {
        ids = Some(match ids.take() {
            Some(prev) => prev.intersection(&set).cloned().collect(),
            None => set,
        });
    };
    if let Some(allowed) = allowed {
        let prefix = format!("{}/", t.qualified());
        narrow(allowed.iter().filter_map(|a| a.strip_prefix(&prefix).map(str::to_string)).collect());
    }
    for c in conds {
        let p = c.path.join(".");
        let Ok(r) = path::resolve(t.decl, &p) else { continue };
        let path::Target::Field(f) = r.target else { continue };
        let v = c.value.as_deref().unwrap_or_default();
        match (c.op, f.kind.as_str()) {
            (CmpOp::Eq, "text" | "ref" | "choice") => match t.index.ids_with_text(&t.decl.name, &p, v).map_err(ix_err)? {
                Some(ids) => narrow(ids),
                // A long text: narrow by its words in FTS; the final judgment stays with `query::judge`.
                None => {
                    if let Some(ids) = t.index.fts_candidates(&t.decl.name, &[v.to_string()]).map_err(ix_err)? {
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
                narrow(t.index.ids_with_number(&t.decl.name, &p, lo, hi).map_err(ix_err)?);
            }
            (CmpOp::Eq | CmpOp::Gt | CmpOp::Ge | CmpOp::Lt | CmpOp::Le, "date") => {
                // Written dates sort as text; a two-day margin covers offsets and date-only rules.
                // Only a date-only value is comparable with every written date; otherwise judge all so
                // offset mismatches are counted (`spec/04` 2.3).
                let Some(crate::value::scalar::DateVal::Date(day)) = crate::value::scalar::parse_date(v) else {
                    continue;
                };
                let shift = |n: i32| day.checked_add(jiff::Span::new().days(n)).map(|d| d.to_string()).unwrap_or_default();
                let (lo, hi) = match c.op {
                    CmpOp::Eq => (shift(-2), shift(2) + "~"),
                    CmpOp::Gt | CmpOp::Ge => (shift(-2), "~".to_string()),
                    _ => (String::new(), shift(2) + "~"),
                };
                narrow(t.index.ids_with_text_range(&t.decl.name, &p, &lo, &hi).map_err(ix_err)?);
            }
            _ => {}
        }
    }
    if let (Some(_), Some(p)) = (regex, &args.pattern)
        && let Some(lits) = literals(p, !args.case_sensitive)
        && let Some(set) = t.index.fts_candidates(&t.decl.name, &lits).map_err(ix_err)?
    {
        narrow(set);
    }
    match ids {
        Some(ids) => t.index.rows_by_ids(&t.decl.name, &ids).map_err(ix_err),
        None => t.index.rows(&t.decl.name).map_err(ix_err),
    }
}

/// Literals that begin every match of a pattern, lowercased: the index narrows by them (`spec/03` 2.2).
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
fn where_evidence(ent: &CEnt, conds: &[Cond], witness: &[String]) -> Vec<Evidence> {
    let mut out: Vec<Evidence> = Vec::new();
    let mut seen = BTreeSet::new();
    for c in conds {
        let p = c.path.join(".");
        if !seen.insert(p.clone()) {
            continue;
        }
        let vals = query::values_at(ent, &p);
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

/// Addresses that point at `a` (and, with `both`, that `a` points at), with the field of each reference (`spec/04` 2.4).
fn related(world: &World, a: &Address, both: bool, notes: &mut Vec<super::Note>) -> Result<BTreeMap<String, Vec<Evidence>>, CmdError> {
    let mut out: BTreeMap<String, Vec<Evidence>> = BTreeMap::new();
    let (_, decl) = world.entity_of(a).map_err(|e| arg_error(e.to_string()))?;
    let mut add = |addr: String, field: String, inside: String, text: String| {
        out.entry(addr).or_default().push(Evidence { field, inside, text });
    };
    for r in world.own.refs_to(a).map_err(ix_err)? {
        add(format!("{}/{}", r.from_entity, r.from_id), r.field_path, r.from_path, a.to_string());
    }
    // Incoming inside the same used upstream: its instances write the address without the alias.
    let upstream_ix = a.alias.as_ref().map(|alias| (alias, world.upstream_index(alias)));
    if let Some((alias, Err(why))) = &upstream_ix {
        notes.push(super::Note::IndexUnavailable { alias: Some(alias.to_string()), message: why.clone() });
    }
    if let Some((alias, Ok(ix))) = upstream_ix {
        let local = Address { alias: None, entity: a.entity.clone(), id: a.id.clone() };
        for r in ix.refs_to(&local).map_err(ix_err)? {
            if world.model.use_of(alias, &r.from_entity).is_some() {
                add(format!("{alias}.{}/{}", r.from_entity, r.from_id), r.field_path, r.from_path, local.to_string());
            }
        }
    }
    let q = a.qualified_entity();
    for e in world.model.root_entities() {
        if !is_file(e) && super::check::targets_of(e).contains(&q) {
            notes.push(super::Note::ExternalIncomingNotIndexed { entity: e.name.clone() });
        }
    }
    if both {
        if !is_file(decl) {
            notes.push(super::Note::ExternalOutgoingUnknown { entity: q.clone() });
        } else {
            let ix = match &a.alias {
                None => &world.own,
                Some(alias) => world.upstream_index(alias).map_err(|e| CmdError::cannot_run("upstream-unavailable", e))?,
            };
            for r in ix.refs_from(&a.entity, &a.id).map_err(ix_err)? {
                let target = match (&a.alias, &r.to.alias) {
                    (Some(al), None) => format!("{al}.{}/{}", r.to.entity, r.to.id),
                    (Some(_), Some(_)) => continue, // an upstream's upstream: not followed
                    (None, _) => r.to.to_string(),
                };
                let from = if r.from_path.is_empty() { r.field_path.clone() } else { format!("{} › {}", r.from_path, r.field_path) };
                add(target, format!("← {a} {from}"), String::new(), String::new());
            }
        }
    }
    Ok(out)
}
