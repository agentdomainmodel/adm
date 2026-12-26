//! `adm impact <target>`: what follows a change before making it (`spec/04` 3.1).

use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::model::{Model, ir};
use crate::syntax::ast;
use schemars::JsonSchema;
use serde::Serialize;
use std::collections::BTreeSet;

/// Addresses listed before `--all` (`spec/04` 0.3).
pub const GUARD: usize = 20;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Mention {
    pub file: String,
    pub line: u32,
    /// The line as written (declarations) or a snippet around the match (text candidates).
    pub text: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AddressList {
    /// What the addresses are.
    pub list: ListKind,
    pub total: usize,
    pub addresses: Vec<AddressLine>,
}

/// What an address list holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ListKind {
    /// Every instance of the Entity.
    Instances { entity: String },
    /// Instances whose `ref` points at the target (`Trip`).
    References { target: String },
    /// Instances with a value (or child instances) at `entity.path`.
    Holders { entity: String, path: String },
    /// Instances that chose `option` at `entity.path`.
    Choosing { entity: String, path: String, option: String },
}

impl ListKind {
    /// The text output's words after the count, singular or plural.
    pub fn text(&self, total: usize) -> String {
        let one = total == 1;
        let (instances, references) = if one { ("instance", "reference") } else { ("instances", "references") };
        match self {
            ListKind::Instances { entity } => format!("{instances} of {entity}"),
            ListKind::References { target } => format!("{references} to {target}"),
            ListKind::Holders { entity, path } => format!("{instances} with {entity}.{path}"),
            ListKind::Choosing { entity, path, option } => format!("{instances} choosing {entity}.{path} = {option}"),
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AddressLine {
    pub address: String,
    /// The place inside the instance (`Day/day-1`), if any.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inside: String,
    /// The `ref` field path and its target (reference lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The first value found at the path (holder lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub location: super::Location,
}

impl AddressLine {
    /// The single-line text after the address: `Day/day-1 › stay → Lodging/x`, `Day/day-1 › 한라산`.
    pub fn detail(&self) -> String {
        let inside = if self.inside.is_empty() { String::new() } else { format!("{} › ", self.inside) };
        match (&self.field, &self.to, &self.value) {
            (Some(f), Some(t), _) => format!("{inside}{f} → {t}"),
            (_, _, Some(v)) => format!("{inside}{}", one_line_value(v)),
            _ => String::new(),
        }
    }
}

const VALUE_MAX_CHARS: usize = 120;

fn one_line_value(v: &str) -> String {
    let flat = v.replace("\r\n", " ").replace(['\n', '\r'], " ");
    if flat.chars().count() > VALUE_MAX_CHARS {
        let mut cut: String = flat.chars().take(VALUE_MAX_CHARS).collect();
        cut.push('…');
        cut
    } else {
        flat
    }
}

/// What kind of element an impact is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImpactKind {
    Entity,
    EntityInside,
    Field,
    Option,
    Policy,
    Spec,
    Method,
    Op,
    Service,
    Instance,
}

impl ImpactKind {
    pub fn text(self) -> &'static str {
        match self {
            ImpactKind::Entity => "entity",
            ImpactKind::EntityInside => "entity inside",
            ImpactKind::Field => "field",
            ImpactKind::Option => "option",
            ImpactKind::Policy => "policy",
            ImpactKind::Spec => "spec",
            ImpactKind::Method => "method",
            ImpactKind::Op => "op",
            ImpactKind::Service => "service",
            ImpactKind::Instance => "instance",
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ImpactReport {
    pub root: String,
    pub anchor: Anchor,
    pub target: String,
    pub kind: ImpactKind,
    pub title: String,
    pub notes: Vec<super::Note>,
    /// Structural mentions in declarations (`ref` types, `body` lists, `where` paths).
    pub declarations: Vec<Mention>,
    /// Instance data: `None` when declaration errors keep it out (`spec/03` 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instances: Option<Vec<AddressList>>,
    /// Where the key or the title appears in text: letter matches, so there can be false positives.
    pub candidates: Vec<Mention>,
    #[serde(skip)]
    pub guard: bool,
}

/// What a target names.
enum Target<'m> {
    Entity(&'m ir::Entity),
    Inside { root: &'m ir::Entity, path: Vec<String> },
    Field { root: &'m ir::Entity, path: String },
    Option { root: &'m ir::Entity, field: String, option: String },
    Policy(&'m ir::Policy),
    EntityPart { root: &'m ir::Entity, kind: ImpactKind, name: String, title: String },
    Service(&'m ir::Service),
    Instance { addr: crate::layout::Address, title: String },
}

fn resolve<'m>(m: &'m Model, t: &str) -> Result<Target<'m>, CmdError> {
    let unknown = || CmdError::result("not-found", format!("no element `{t}` · adm brief"));
    if t.contains('/') {
        let addr = crate::layout::Address::parse(t).ok_or_else(unknown)?;
        let title = m.entity(&addr.entity).ok_or_else(unknown)?.title.clone();
        return Ok(Target::Instance { addr, title });
    }
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() == 1 {
        if let Some(e) = m.entity(t) {
            return Ok(Target::Entity(e));
        }
        if let Some(p) = m.ir.model.policies.iter().find(|p| p.name == t) {
            return Ok(Target::Policy(p));
        }
        if let Some(s) = m.services().find(|s| s.name == t) {
            return Ok(Target::Service(s));
        }
        return Err(unknown());
    }
    let root = m.entity(parts[0]).ok_or_else(unknown)?;
    if parts.len() == 2 {
        let n = parts[1];
        if let Some(p) = root.policies.iter().find(|p| p.name == n) {
            return Ok(Target::EntityPart { root, kind: ImpactKind::Policy, name: n.into(), title: p.title.clone() });
        }
        if let Some(s) = root.specs.iter().find(|s| s.name == n) {
            return Ok(Target::EntityPart { root, kind: ImpactKind::Spec, name: n.into(), title: s.title.clone() });
        }
        if let Some(x) = root.methods.iter().find(|x| x.name == n) {
            return Ok(Target::EntityPart { root, kind: ImpactKind::Method, name: n.into(), title: x.title.clone() });
        }
        if let Some(o) = root.repository.as_ref().and_then(|r| r.ops.iter().find(|o| o.name == n)) {
            return Ok(Target::EntityPart { root, kind: ImpactKind::Op, name: n.into(), title: o.title.clone() });
        }
    }
    // A path inside the Entity: a child Entity, a field, or an option.
    let rest = parts[1..].join(".");
    match crate::model::path::resolve(root, &rest) {
        Ok(r) => match r.target {
            crate::model::path::Target::Entity(_) => Ok(Target::Inside { root, path: parts[1..].iter().map(|s| s.to_string()).collect() }),
            crate::model::path::Target::Field(_) => Ok(Target::Field { root, path: rest }),
        },
        Err(_) => {
            // `status.cancelled`: an option of a choice.
            let (field, option) = rest.rsplit_once('.').ok_or_else(unknown)?;
            match crate::model::path::resolve(root, field) {
                Ok(crate::model::path::Resolved { target: crate::model::path::Target::Field(f), .. })
                    if f.kind == "choice" && f.options.iter().any(|o| o.key == option) =>
                {
                    Ok(Target::Option { root, field: field.into(), option: option.into() })
                }
                _ => Err(unknown()),
            }
        }
    }
}

fn line_text(m: &Model, line: u32, strip_open_brace: bool) -> String {
    let t = m.source_lines(line, line);
    let t = t.trim();
    if strip_open_brace { t.trim_end_matches('{').trim_end().to_string() } else { t.to_string() }
}

fn finalize_mentions(out: &mut Vec<Mention>) {
    out.sort_by(|a, b| a.file.cmp(&b.file).then_with(|| a.line.cmp(&b.line)));
    out.dedup_by(|a, b| a.file == b.file && a.line == b.line);
}

fn is_ref_or_unresolved(m: &Model, root_name: &str, field_path: &str) -> bool {
    let Some(root) = m.entity(root_name) else { return true };
    match crate::model::path::resolve_query(root, field_path) {
        Ok(crate::model::path::QueryResolved { target: crate::model::path::QueryTarget::Field(f), .. }) => f.kind == "ref",
        Ok(crate::model::path::QueryResolved {
            target: crate::model::path::QueryTarget::Entity(_) | crate::model::path::QueryTarget::Id,
            ..
        }) => false,
        Err(_) => true,
    }
}

fn collect_ref_fields_in_fields(m: &Model, fields: &[ast::Field], target_entity: &str, out: &mut Vec<Mention>) {
    for f in fields {
        if let ast::TypeExpr::Ref(targets) = &f.ty
            && targets.iter().any(|w| w.value == target_entity)
        {
            out.push(Mention { file: m.file_label(), line: f.lines.start, text: line_text(m, f.lines.start, f.has_block) });
        }
        collect_ref_fields_in_fields(m, &f.fields, target_entity, out);
        for o in &f.options {
            collect_ref_fields_in_fields(m, &o.fields, target_entity, out);
        }
    }
}

fn collect_ref_fields_in_entity(m: &Model, e: &ast::EntityBlock, target_entity: &str, out: &mut Vec<Mention>) {
    collect_ref_fields_in_fields(m, &e.fields, target_entity, out);
    for c in &e.entities {
        collect_ref_fields_in_entity(m, c, target_entity, out);
    }
}

fn for_each_where_condition(e: &ast::EntityBlock, mut f: impl FnMut(&ast::Condition)) {
    for s in &e.specs {
        for w in &s.wheres {
            for c in &w.conditions {
                f(c);
            }
        }
    }
}

fn entity_declarations(m: &Model, target_entity: &str) -> Vec<Mention> {
    let mut out = Vec::new();
    let prefix = format!("{target_entity}/");
    for item in &m.ast.items {
        let ast::TopItem::Entity(e) = item else { continue };
        collect_ref_fields_in_entity(m, e, target_entity, &mut out);
        for_each_where_condition(e, |c| {
            if c.value.as_deref().is_some_and(|v| v.starts_with(&prefix)) && is_ref_or_unresolved(m, &e.name.value, &c.path.value) {
                out.push(Mention { file: m.file_label(), line: c.pos.line, text: line_text(m, c.pos.line, false) });
            }
        });
    }
    finalize_mentions(&mut out);
    out
}

fn inside_declarations(m: &Model, root_name: &str, path: &[String]) -> Vec<Mention> {
    let mut out = Vec::new();
    let Some(e) = m.entity_ast(root_name) else { return out };
    let full = path.join(".");
    let prefix = format!("{full}.");
    if path.len() == 1 {
        for r in &e.repositories {
            for b in &r.bodies {
                for w in b {
                    if w.value == full {
                        out.push(Mention { file: m.file_label(), line: w.pos.line, text: line_text(m, w.pos.line, false) });
                    }
                }
            }
        }
    }
    for_each_where_condition(e, |c| {
        if c.path.value == full || c.path.value.starts_with(&prefix) {
            out.push(Mention { file: m.file_label(), line: c.pos.line, text: line_text(m, c.pos.line, false) });
        }
    });
    finalize_mentions(&mut out);
    out
}

fn field_declarations(m: &Model, root_name: &str, path: &str) -> Vec<Mention> {
    let mut out = Vec::new();
    let Some(e) = m.entity_ast(root_name) else { return out };
    let prefix = format!("{path}.");
    if !path.contains('.') {
        for r in &e.repositories {
            for b in &r.bodies {
                for w in b {
                    if w.value == path {
                        out.push(Mention { file: m.file_label(), line: w.pos.line, text: line_text(m, w.pos.line, false) });
                    }
                }
            }
        }
    }
    for_each_where_condition(e, |c| {
        if c.path.value == path || c.path.value.starts_with(&prefix) {
            out.push(Mention { file: m.file_label(), line: c.pos.line, text: line_text(m, c.pos.line, false) });
        }
    });
    finalize_mentions(&mut out);
    out
}

fn option_declarations(m: &Model, root_name: &str, field: &str, option: &str) -> Vec<Mention> {
    let mut out = Vec::new();
    let Some(e) = m.entity_ast(root_name) else { return out };
    let fp = format!("{field}.{option}");
    let prefix = format!("{fp}.");
    for_each_where_condition(e, |c| {
        if c.path.value == fp || c.path.value.starts_with(&prefix) || (c.path.value == field && c.value.as_deref() == Some(option)) {
            out.push(Mention { file: m.file_label(), line: c.pos.line, text: line_text(m, c.pos.line, false) });
        }
    });
    finalize_mentions(&mut out);
    out
}

fn instance_declarations(m: &Model, addr: &crate::layout::Address) -> Vec<Mention> {
    let mut out = Vec::new();
    let key = addr.to_string();
    for item in &m.ast.items {
        let ast::TopItem::Entity(e) = item else { continue };
        for_each_where_condition(e, |c| {
            if c.value.as_deref() == Some(key.as_str()) && is_ref_or_unresolved(m, &e.name.value, &c.path.value) {
                out.push(Mention { file: m.file_label(), line: c.pos.line, text: line_text(m, c.pos.line, false) });
            }
        });
    }
    finalize_mentions(&mut out);
    out
}

fn scan_text(m: &Model, t: &ast::Text, hit: &dyn Fn(&str) -> bool, out: &mut Vec<Mention>) {
    if t.multiline {
        for (idx, l) in t.value.split('\n').enumerate() {
            if hit(l) {
                let line = t.pos.line + idx as u32;
                out.push(Mention { file: m.file_label(), line, text: snippet(m.source_lines(line, line).trim()) });
            }
        }
    } else if hit(&t.value) {
        let line = t.pos.line;
        out.push(Mention { file: m.file_label(), line, text: snippet(m.source_lines(line, line).trim()) });
    }
}

fn scan_texts(m: &Model, texts: &[ast::Text], hit: &dyn Fn(&str) -> bool, out: &mut Vec<Mention>) {
    for t in texts {
        scan_text(m, t, hit, out);
    }
}

fn scan_policy_texts(m: &Model, p: &ast::PolicyBlock, hit: &dyn Fn(&str) -> bool, out: &mut Vec<Mention>) {
    scan_texts(m, &p.summary, hit, out);
    scan_texts(m, &p.rule, hit, out);
    scan_texts(m, &p.rationale, hit, out);
}

fn scan_field_texts(m: &Model, f: &ast::Field, hit: &dyn Fn(&str) -> bool, out: &mut Vec<Mention>) {
    scan_texts(m, &f.descriptions, hit, out);
    for sub in &f.fields {
        scan_field_texts(m, sub, hit, out);
    }
    for o in &f.options {
        scan_texts(m, &o.descriptions, hit, out);
        for sub in &o.fields {
            scan_field_texts(m, sub, hit, out);
        }
    }
}

fn scan_entity_texts(m: &Model, e: &ast::EntityBlock, hit: &dyn Fn(&str) -> bool, out: &mut Vec<Mention>) {
    scan_texts(m, &e.summary, hit, out);
    scan_texts(m, &e.identity, hit, out);
    scan_texts(m, &e.invariants, hit, out);
    for r in &e.repositories {
        scan_texts(m, &r.ids, hit, out);
        for op in &r.ops {
            scan_texts(m, &op.descriptions, hit, out);
        }
    }
    for f in &e.fields {
        scan_field_texts(m, f, hit, out);
    }
    for p in &e.policies {
        scan_policy_texts(m, p, hit, out);
    }
    for s in &e.specs {
        scan_texts(m, &s.criteria, hit, out);
    }
    for method in &e.methods {
        scan_texts(m, &method.descriptions, hit, out);
    }
    for c in &e.entities {
        scan_entity_texts(m, c, hit, out);
    }
}

/// Text slots (parsed from the AST) and `SKILL.md` files where the key or the title appears.
fn text_candidates(m: &Model, unreadable: &mut Vec<super::Note>, key: &str, title: &str) -> Vec<Mention> {
    let word = regex::Regex::new(&format!(r"(^|[^A-Za-z0-9_-]){}($|[^A-Za-z0-9_-])", regex::escape(key))).ok();
    let hit = |s: &str| word.as_ref().is_some_and(|w| w.is_match(s)) || (!title.is_empty() && s.contains(title));
    let mut out = Vec::new();
    scan_texts(m, &m.ast.model.summary, &hit, &mut out);
    for p in &m.ast.model.policies {
        scan_policy_texts(m, p, &hit, &mut out);
    }
    for item in &m.ast.items {
        match item {
            ast::TopItem::Entity(e) => scan_entity_texts(m, e, &hit, &mut out),
            ast::TopItem::Service(s) => scan_texts(m, &s.descriptions, &hit, &mut out),
        }
    }
    finalize_mentions(&mut out);
    // SKILL.md files of the model's own Skills.
    let mut skills: BTreeSet<String> = BTreeSet::new();
    let mut push_skill = |path: &str| {
        if let Ok(norm) = crate::layout::normalize_rel(path) {
            skills.insert(norm);
        }
    };
    for e in m.root_entities() {
        for x in &e.methods {
            if let Some(s) = &x.skill {
                push_skill(&s.path);
            }
        }
        if let Some(r) = &e.repository {
            for x in &r.ops {
                if let Some(s) = &x.skill {
                    push_skill(&s.path);
                }
            }
        }
    }
    for s in m.services() {
        if let Some(sk) = &s.skill {
            push_skill(&sk.path);
        }
    }
    for p in skills {
        let rel = format!("{p}/SKILL.md");
        let text = match std::fs::read(m.root.join(&rel)).map(crate::media::decode) {
            Ok(Ok(t)) => t,
            // A missing SKILL.md is adm check's to report; one that cannot be read loses its mentions.
            Err(x) if crate::layout::absent(&x) => continue,
            Err(x) => {
                unreadable.push(super::Note::SkillUnreadable { path: rel, message: x.to_string() });
                continue;
            }
            Ok(Err((_, msg))) => {
                unreadable.push(super::Note::SkillUnreadable { path: rel, message: msg });
                continue;
            }
        };
        for (i, line) in text.lines().enumerate() {
            if hit(line) {
                out.push(Mention { file: rel.clone(), line: i as u32 + 1, text: snippet(line.trim()) });
            }
        }
    }
    out
}

fn snippet(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= 100 { s.to_string() } else { format!("{}…", chars[..100].iter().collect::<String>()) }
}

pub fn run(ctx: &Context, target: &str, all: bool) -> Result<ImpactReport, CmdError> {
    let model = ctx.open()?;
    let t = resolve(&model, target)?;
    let mut r = ImpactReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        target: target.into(),
        kind: ImpactKind::Entity,
        title: String::new(),
        notes: vec![],
        declarations: vec![],
        instances: None,
        candidates: vec![],
        guard: !all,
    };
    let world = if model.has_errors() {
        r.notes.push(super::Note::InstanceDataSkipped);
        None
    } else {
        Some(World::open(&model)?)
    };
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let refs_to_entity = |w: &World, entity: &str| -> Result<AddressList, CmdError> {
        let rows = w.own.refs_all().map_err(ix_err)?.into_iter().filter(|x| x.to.entity == entity);
        Ok(references(rows, entity.to_string()))
    };
    let mut lists: Vec<AddressList> = Vec::new();
    let mut unreadable_entities: BTreeSet<String> = BTreeSet::new();
    let mut invalid_count = 0usize;
    let collect_incoming_unverified = |w: &World,
                                       target_entity: &str,
                                       listed_addrs: &BTreeSet<String>,
                                       unreadable_entities: &mut BTreeSet<String>,
                                       invalid_count: &mut usize|
     -> Result<(), CmdError> {
        for other in model.root_entities() {
            if other.repository.as_ref().is_none_or(|x| x.medium == "external") {
                continue;
            }
            if !super::check::targets_of(other).contains(&target_entity.to_string()) {
                continue;
            }
            unreadable_entities.insert(other.name.clone());
            let rpaths = crate::value::canon::ref_field_paths_to(other, target_entity);
            if !rpaths.is_empty() {
                for id in w.own.ids_with_invalid_affecting_any(&other.name, &rpaths).map_err(ix_err)? {
                    if !listed_addrs.contains(&format!("{}/{id}", other.name)) {
                        *invalid_count += 1;
                    }
                }
            }
        }
        Ok(())
    };
    match &t {
        Target::Entity(e) => {
            r.kind = ImpactKind::Entity;
            r.title = e.title.clone();
            r.declarations = entity_declarations(&model, &e.name);
            r.candidates = text_candidates(&model, &mut r.notes, &e.name, &e.title);
            if let Some(w) = &world {
                if e.repository.as_ref().is_some_and(|x| x.medium == "external") {
                    r.notes.push(super::Note::ExternalNotSearched { entity: e.name.clone() });
                } else if e.repository.is_some() {
                    unreadable_entities.insert(e.name.clone());
                    let mut lines: Vec<AddressLine> = w
                        .own
                        .rows(&e.name)
                        .map_err(ix_err)?
                        .into_iter()
                        .filter(|row| !row.unparsed)
                        .map(|row| AddressLine {
                            address: format!("{}/{}", row.entity, row.id),
                            inside: String::new(),
                            field: None,
                            to: None,
                            value: None,
                            location: row.place(),
                        })
                        .collect();
                    lines.sort_by(|a, b| a.address.cmp(&b.address));
                    lists.push(AddressList { list: ListKind::Instances { entity: e.name.clone() }, total: lines.len(), addresses: lines });
                }
                let refs = refs_to_entity(w, &e.name)?;
                let listed: BTreeSet<String> = refs.addresses.iter().map(|a| a.address.clone()).collect();
                collect_incoming_unverified(w, &e.name, &listed, &mut unreadable_entities, &mut invalid_count)?;
                lists.push(refs);
                for other in model.root_entities() {
                    if other.repository.as_ref().is_some_and(|x| x.medium == "external")
                        && super::check::targets_of(other).contains(&e.name)
                    {
                        r.notes.push(super::Note::ExternalIncomingNotIndexed { entity: other.name.clone() });
                    }
                }
            }
        }
        Target::Inside { root, path } => {
            r.kind = ImpactKind::EntityInside;
            let leaf = path.last().cloned().unwrap_or_default();
            let decl = crate::model::path::resolve(root, &path.join("."));
            r.title = match decl.map(|d| d.target) {
                Ok(crate::model::path::Target::Entity(c)) => c.title.clone(),
                _ => String::new(),
            };
            r.declarations = inside_declarations(&model, &root.name, path);
            r.candidates = text_candidates(&model, &mut r.notes, &leaf, &r.title);
            if let Some(w) = &world {
                if root.repository.as_ref().is_some_and(|x| x.medium == "external") {
                    r.notes.push(super::Note::ExternalNotSearched { entity: root.name.clone() });
                } else {
                    unreadable_entities.insert(root.name.clone());
                    let (list, inv) = holders(w, root, &path.join("."), None)?;
                    invalid_count += inv;
                    lists.push(list);
                }
            }
        }
        Target::Field { root, path } => {
            r.kind = ImpactKind::Field;
            let f = match crate::model::path::resolve(root, path).map(|x| x.target) {
                Ok(crate::model::path::Target::Field(f)) => Some(f),
                _ => None,
            };
            r.title = f.map(|f| f.title.clone()).unwrap_or_default();
            let leaf = path.rsplit('.').next().unwrap_or(path).to_string();
            r.declarations = field_declarations(&model, &root.name, path);
            r.candidates = text_candidates(&model, &mut r.notes, &leaf, &r.title);
            if let Some(w) = &world {
                if root.repository.as_ref().is_some_and(|x| x.medium == "external") {
                    r.notes.push(super::Note::ExternalNotSearched { entity: root.name.clone() });
                } else {
                    unreadable_entities.insert(root.name.clone());
                    let (list, inv) = holders(w, root, path, None)?;
                    invalid_count += inv;
                    lists.push(list);
                }
            }
        }
        Target::Option { root, field, option } => {
            r.kind = ImpactKind::Option;
            r.title = match crate::model::path::resolve(root, field).map(|x| x.target) {
                Ok(crate::model::path::Target::Field(f)) => {
                    f.options.iter().find(|o| o.key == *option).map(|o| o.title.clone()).unwrap_or_default()
                }
                _ => String::new(),
            };
            r.declarations = option_declarations(&model, &root.name, field, option);
            r.candidates = text_candidates(&model, &mut r.notes, option, &r.title);
            if let Some(w) = &world {
                if root.repository.as_ref().is_some_and(|x| x.medium == "external") {
                    r.notes.push(super::Note::ExternalNotSearched { entity: root.name.clone() });
                } else {
                    unreadable_entities.insert(root.name.clone());
                    let (list, inv) = holders(w, root, field, Some(option))?;
                    invalid_count += inv;
                    lists.push(list);
                }
            }
        }
        Target::Policy(p) => {
            r.kind = ImpactKind::Policy;
            r.title = p.title.clone();
            r.candidates = text_candidates(&model, &mut r.notes, &p.name, &p.title);
        }
        Target::EntityPart { root, kind, name, title } => {
            r.kind = *kind;
            r.title = title.clone();
            r.candidates = text_candidates(&model, &mut r.notes, name, title);
            let _ = root;
        }
        Target::Service(s) => {
            r.kind = ImpactKind::Service;
            r.title = s.title.clone();
            r.candidates = text_candidates(&model, &mut r.notes, &s.name, &s.title);
        }
        Target::Instance { addr, title } => {
            r.kind = ImpactKind::Instance;
            r.title = title.clone();
            let key = addr.to_string();
            r.declarations = instance_declarations(&model, addr);
            r.candidates = text_candidates(&model, &mut r.notes, &key, "");
            if let Some(w) = &world {
                let refs = references(w.own.refs_to(addr).map_err(ix_err)?, key);
                let listed: BTreeSet<String> = refs.addresses.iter().map(|a| a.address.clone()).collect();
                collect_incoming_unverified(w, &addr.entity, &listed, &mut unreadable_entities, &mut invalid_count)?;
                lists.push(refs);
                for e in model.root_entities() {
                    if e.repository.as_ref().is_some_and(|x| x.medium == "external") && super::check::targets_of(e).contains(&addr.entity) {
                        r.notes.push(super::Note::ExternalIncomingNotIndexed { entity: e.name.clone() });
                    }
                }
            }
        }
    }
    if let Some(w) = &world {
        if !unreadable_entities.is_empty() {
            let names: Vec<String> = unreadable_entities.into_iter().collect();
            let unreadable = w.own.unreadable_count(&names).map_err(ix_err)?;
            if unreadable > 0 {
                r.notes.push(super::Note::UnreadablePlaces { count: unreadable });
            }
        }
        if invalid_count > 0 {
            r.notes.push(super::Note::InvalidValues { count: invalid_count });
        }
    }
    if world.is_some() && !lists.is_empty() {
        r.instances = Some(lists);
    }
    Ok(r)
}

/// A reference list from stored `ref` rows.
fn references(rows: impl IntoIterator<Item = crate::index::RefRow>, target: String) -> AddressList {
    let mut lines: Vec<AddressLine> = rows
        .into_iter()
        .map(|x| AddressLine {
            address: format!("{}/{}", x.from_entity, x.from_id),
            inside: x.from_path,
            field: Some(x.field_path),
            to: Some(x.to.to_string()),
            value: None,
            location: super::Location::line(x.path, x.line),
        })
        .collect();
    lines.sort_by(|a, b| a.address.cmp(&b.address).then_with(|| a.detail().cmp(&b.detail())));
    AddressList { list: ListKind::References { target }, total: lines.len(), addresses: lines }
}

/// Instances with a value at a path (or with that option chosen), from the index.
/// Also returns how many instances were skipped because of invalid values affecting `path`.
fn holders(w: &World, root: &ir::Entity, path: &str, option: Option<&str>) -> Result<(AddressList, usize), CmdError> {
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let mut lines = Vec::new();
    let mut invalid = 0usize;
    for row in w.own.rows(&root.name).map_err(ix_err)? {
        if row.unparsed {
            continue;
        }
        let ent = row.canonical(root).map_err(ix_err)?;
        let leaves = crate::value::canon::leaves(&ent);
        let hit: Vec<&crate::value::canon::Leaf> = leaves
            .iter()
            .filter(|l| l.field_path == path || l.field_path.starts_with(&format!("{path}.")))
            .filter(|l| option.is_none_or(|o| l.field_path == path && l.text == o))
            .collect();
        let has_child = option.is_none() && root_has_kind(&ent, path);
        if hit.is_empty() && !has_child {
            if row.broken {
                let slots = w.own.invalid_slots_of(&root.name, &row.id).map_err(ix_err)?;
                if crate::value::canon::invalid_affects_field(&slots, path) {
                    invalid += 1;
                }
            }
            continue;
        }
        let first = hit.first();
        lines.push(AddressLine {
            address: format!("{}/{}", row.entity, row.id),
            inside: first.map(|l| l.child_path.clone()).unwrap_or_default(),
            field: None,
            to: None,
            value: first.map(|l| l.text.clone()),
            location: row.place(),
        });
    }
    lines.sort_by(|a, b| a.address.cmp(&b.address));
    let list = match option {
        Some(o) => ListKind::Choosing { entity: root.name.clone(), path: path.into(), option: o.into() },
        None => ListKind::Holders { entity: root.name.clone(), path: path.into() },
    };
    Ok((AddressList { list, total: lines.len(), addresses: lines }, invalid))
}

/// Whether an instance holds child instances along a kind path (`Day`, `Day.Stop`).
fn root_has_kind(e: &crate::value::canon::CEnt, path: &str) -> bool {
    let mut parts = path.split('.');
    let Some(first) = parts.next() else { return false };
    let Some(k) = e.kind(first) else { return false };
    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        return !k.items.is_empty();
    }
    k.items.iter().any(|c| root_has_kind(&c.ent, &rest.join(".")))
}
