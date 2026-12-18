//! `adm impact <target>`: what follows a change before making it (`spec/04` 3.1).

use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::model::{Model, ir};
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
    /// Instances whose `ref` points at the target (`Trip`, `home.Email`).
    References { target: String },
    /// Instances with a value (or child instances) at `entity.path`.
    Holders { entity: String, path: String },
    /// Instances that chose `option` at `entity.path`.
    Choosing { entity: String, path: String, option: String },
    /// `ref` values written with the upstream alias.
    UpstreamRefs { alias: String },
}

impl ListKind {
    /// The text output's words after the count, singular or plural.
    pub fn text(&self, total: usize) -> String {
        let one = total == 1;
        let (instances, references, values) =
            if one { ("instance", "reference", "ref value") } else { ("instances", "references", "ref values") };
        match self {
            ListKind::Instances { entity } => format!("{instances} of {entity}"),
            ListKind::References { target } => format!("{references} to {target}"),
            ListKind::Holders { entity, path } => format!("{instances} with {entity}.{path}"),
            ListKind::Choosing { entity, path, option } => format!("{instances} choosing {entity}.{path} = {option}"),
            ListKind::UpstreamRefs { alias } => format!("{values} written with {alias}."),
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
    /// The text after the address: `Day/day-1 › stay → Lodging/x`, `Day/day-1 › 한라산`.
    pub fn detail(&self) -> String {
        let inside = if self.inside.is_empty() { String::new() } else { format!("{} › ", self.inside) };
        match (&self.field, &self.to, &self.value) {
            (Some(f), Some(t), _) => format!("{inside}{f} → {t}"),
            (_, _, Some(v)) => format!("{inside}{v}"),
            _ => String::new(),
        }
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
    Upstream,
    UpstreamElement,
    Instance,
    UpstreamInstance,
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
            ImpactKind::Upstream => "upstream",
            ImpactKind::UpstreamElement => "upstream element",
            ImpactKind::Instance => "instance",
            ImpactKind::UpstreamInstance => "upstream instance",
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
    /// Structural mentions in declarations (`ref` types, `use` lines, `body` lists, `where` paths).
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
    Upstream(String),
    UpstreamElement { alias: String, name: String, title: String, entity: bool },
    Instance { addr: crate::layout::Address, title: String },
}

fn resolve<'m>(m: &'m Model, t: &str) -> Result<Target<'m>, CmdError> {
    let unknown = || CmdError::result("not-found", format!("no element `{t}` · adm brief"));
    if let Some(alias) = t.strip_suffix('.') {
        return m.upstream(alias).map(|_| Target::Upstream(alias.to_string())).ok_or_else(unknown);
    }
    if t.contains('/') {
        let addr = crate::layout::Address::parse(t).ok_or_else(unknown)?;
        let title = match &addr.alias {
            None => m.entity(&addr.entity).ok_or_else(unknown)?.title.clone(),
            Some(alias) => match m.upstream(alias).ok_or_else(unknown)?.model.as_deref() {
                Ok(up) => up.entity(&addr.entity).ok_or_else(unknown)?.title.clone(),
                Err(_) => String::new(),
            },
        };
        return Ok(Target::Instance { addr, title });
    }
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() == 2 && m.upstream(parts[0]).is_some() {
        let (alias, name) = (parts[0], parts[1]);
        let up = m.upstream(alias).and_then(|s| s.model.as_deref().ok());
        let (title, entity) = match up {
            Some(up) => match (up.entity(name), up.services().find(|s| s.name == name), up.shared_policies().find(|p| p.name == name)) {
                (Some(e), _, _) => (e.title.clone(), true),
                (_, Some(s), _) => (s.title.clone(), false),
                (_, _, Some(p)) => (p.title.clone(), false),
                _ => match up.ir.model.policies.iter().find(|p| p.name == name) {
                    Some(p) => (p.title.clone(), false),
                    None => return Err(unknown()),
                },
            },
            None => (String::new(), false),
        };
        return Ok(Target::UpstreamElement { alias: alias.into(), name: name.into(), title, entity });
    }
    if parts.len() == 1 {
        if let Some(e) = m.entity(t) {
            return Ok(Target::Entity(e));
        }
        if let Some(p) = m.ir.model.policies.iter().chain(m.shared_policies()).find(|p| p.name == t) {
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

/// The declaration lines of a model that mention a word in a structural slot.
fn structural(m: &Model, wanted: &dyn Fn(&str) -> bool) -> Vec<Mention> {
    let mut out = Vec::new();
    for (i, line) in m.source.lines().enumerate() {
        let t = line.trim();
        let Some((kw, rest)) = t.split_once(char::is_whitespace) else { continue };
        let words: Vec<&str> = match kw {
            "use" | "upstream" => rest.split_whitespace().take(1).collect(),
            "body" => rest.split_whitespace().collect(),
            _ => {
                // `<key> (<title>) ref A | B`, and `where` conditions `<path> <op> …`.
                if let Some(pos) = t.find(") ref ") {
                    t[pos + 6..].split(['|', ' ']).filter(|w| !w.is_empty() && *w != "many" && *w != "required" && *w != "{").collect()
                } else if crate::syntax::parse_condition(t, 0).is_ok() && !t.contains(" (") {
                    vec![kw]
                } else {
                    vec![]
                }
            }
        };
        if words.iter().any(|w| wanted(w)) {
            out.push(Mention { file: m.file_label(), line: i as u32 + 1, text: t.trim_end_matches('{').trim_end().to_string() });
        }
    }
    out
}

/// Text slots and `SKILL.md` files where the key or the title appears.
fn text_candidates(m: &Model, unreadable: &mut Vec<super::Note>, key: &str, title: &str) -> Vec<Mention> {
    let word = regex::Regex::new(&format!(r"(^|[^A-Za-z0-9_-]){}($|[^A-Za-z0-9_-])", regex::escape(key))).ok();
    let hit = |s: &str| word.as_ref().is_some_and(|w| w.is_match(s)) || (!title.is_empty() && s.contains(title));
    let mut out = Vec::new();
    let slots = ["summary", "identity", "description", "invariant", "rule", "rationale", "criteria", "id"];
    let mut in_multi = false;
    for (i, line) in m.source.lines().enumerate() {
        let t = line.trim();
        if in_multi {
            if t == "\"\"\"" {
                in_multi = false;
            } else if hit(t) {
                out.push(Mention { file: m.file_label(), line: i as u32 + 1, text: snippet(t) });
            }
            continue;
        }
        let Some((kw, rest)) = t.split_once(char::is_whitespace) else { continue };
        if !slots.contains(&kw) || rest.trim_start().starts_with('(') && !rest.contains(") ") {
            continue;
        }
        if rest.trim() == "\"\"\"" {
            in_multi = true;
            continue;
        }
        if hit(rest) {
            out.push(Mention { file: m.file_label(), line: i as u32 + 1, text: snippet(t) });
        }
    }
    // SKILL.md files of the model's own Skills.
    let mut skills: BTreeSet<String> = BTreeSet::new();
    for e in m.root_entities() {
        skills.extend(e.methods.iter().filter_map(|x| x.skill.as_ref().map(|s| s.path.clone())));
        if let Some(r) = &e.repository {
            skills.extend(r.ops.iter().filter_map(|x| x.skill.as_ref().map(|s| s.path.clone())));
        }
    }
    skills.extend(m.services().filter_map(|s| s.skill.as_ref().map(|sk| sk.path.clone())));
    for u in m.uses() {
        skills.extend(u.methods.iter().filter_map(|x| x.skill.as_ref().map(|s| s.path.clone())));
    }
    for p in skills {
        let rel = format!("{}/SKILL.md", p.trim_end_matches('/'));
        let text = match std::fs::read(m.root.join(&rel)).map(crate::media::decode) {
            Ok(Ok(t)) => t,
            // A missing SKILL.md is adm check's to report; one that cannot be read loses its mentions.
            Err(x) if crate::layout::absent(&x) => continue,
            Err(x) => {
                unreadable.push(super::Note::SkillUnreadable { path: format!("{}{rel}", m.prefix), message: x.to_string() });
                continue;
            }
            Ok(Err((_, msg))) => {
                unreadable.push(super::Note::SkillUnreadable { path: format!("{}{rel}", m.prefix), message: msg });
                continue;
            }
        };
        for (i, line) in text.lines().enumerate() {
            if hit(line) {
                out.push(Mention { file: format!("{}{rel}", m.prefix), line: i as u32 + 1, text: snippet(line.trim()) });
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
        notes: vec![super::Note::DownstreamUnknown],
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
    let mut lists: Vec<AddressList> = Vec::new();
    let refs_to_entity = |w: &World, alias: Option<&str>, entity: &str| -> Result<AddressList, CmdError> {
        let rows = w.own.refs_all().map_err(ix_err)?.into_iter().filter(|x| x.to.alias.as_deref() == alias && x.to.entity == entity);
        Ok(references(rows, alias.map_or(entity.to_string(), |a| format!("{a}.{entity}"))))
    };
    match &t {
        Target::Entity(e) => {
            r.kind = ImpactKind::Entity;
            r.title = e.title.clone();
            let name = e.name.clone();
            r.declarations = structural(&model, &|w| w == name);
            r.candidates = text_candidates(&model, &mut r.notes, &e.name, &e.title);
            if let Some(w) = &world {
                if e.repository.as_ref().is_some_and(|x| x.medium != "external") {
                    let mut lines: Vec<AddressLine> = w
                        .own
                        .rows(&e.name)
                        .map_err(ix_err)?
                        .into_iter()
                        .map(|row| AddressLine {
                            address: format!("{}/{}", row.entity, row.id),
                            inside: String::new(),
                            field: None,
                            to: None,
                            value: None,
                            location: row.place(""),
                        })
                        .collect();
                    lines.sort_by(|a, b| a.address.cmp(&b.address));
                    lists.push(AddressList { list: ListKind::Instances { entity: e.name.clone() }, total: lines.len(), addresses: lines });
                }
                lists.push(refs_to_entity(w, None, &e.name)?);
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
            r.declarations = structural(&model, &|w| w == leaf || w.starts_with(&format!("{}.", path.join("."))));
            r.candidates = text_candidates(&model, &mut r.notes, &leaf, &r.title);
            if let Some(w) = &world {
                lists.push(holders(w, root, &path.join("."), None)?);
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
            let p = path.clone();
            r.declarations = structural(&model, &|w| w == leaf || w == p || w.starts_with(&format!("{p}.")));
            r.candidates = text_candidates(&model, &mut r.notes, &leaf, &r.title);
            if let Some(w) = &world {
                lists.push(holders(w, root, path, None)?);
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
            let fp = format!("{field}.{option}");
            let fq = field.clone();
            let opt = option.clone();
            r.declarations = structural(&model, &|w| w == fp || w.starts_with(&format!("{fp}.")));
            // `where` conditions `<field> = <option>`.
            for (i, line) in model.source.lines().enumerate() {
                if let Ok(c) = crate::syntax::parse_condition(line.trim(), 0)
                    && c.path.value == fq
                    && c.value.as_deref() == Some(opt.as_str())
                    && !line.contains(" (")
                {
                    r.declarations.push(Mention { file: model.file_label(), line: i as u32 + 1, text: line.trim().into() });
                }
            }
            r.declarations.sort_by_key(|m| m.line);
            r.candidates = text_candidates(&model, &mut r.notes, option, &r.title);
            if let Some(w) = &world {
                lists.push(holders(w, root, field, Some(option))?);
            }
        }
        Target::Policy(p) => {
            r.kind = ImpactKind::Policy;
            r.title = p.title.clone();
            let name = p.name.clone();
            r.declarations = structural(&model, &|w| w == name);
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
        Target::Upstream(alias) => {
            r.kind = ImpactKind::Upstream;
            let a = alias.clone();
            r.declarations = structural(&model, &|w| w == a || w.starts_with(&format!("{a}.")));
            if let Some(w) = &world {
                let mut lines: Vec<AddressLine> = w
                    .own
                    .refs_all()
                    .map_err(ix_err)?
                    .into_iter()
                    .filter(|x| x.to.alias.as_deref() == Some(alias.as_str()))
                    .map(|x| AddressLine {
                        address: format!("{}/{}", x.from_entity, x.from_id),
                        inside: String::new(),
                        field: Some(x.field_path.clone()),
                        to: Some(x.to.to_string()),
                        value: None,
                        location: super::Location::line(x.path.clone(), x.line),
                    })
                    .collect();
                lines.sort_by(|a, b| a.address.cmp(&b.address).then_with(|| a.detail().cmp(&b.detail())));
                lists.push(AddressList { list: ListKind::UpstreamRefs { alias: alias.clone() }, total: lines.len(), addresses: lines });
            }
        }
        Target::UpstreamElement { alias, name, title, entity } => {
            if let Some(Err(err)) = model.upstream(alias).map(|s| &s.model) {
                r.notes.push(super::Note::UpstreamUnreadable { alias: alias.clone(), message: err.to_string() });
            }
            r.kind = ImpactKind::UpstreamElement;
            r.title = title.clone();
            let q = format!("{alias}.{name}");
            r.declarations = structural(&model, &|w| w == q);
            r.candidates = text_candidates(&model, &mut r.notes, &q, title);
            if let (Some(w), true) = (&world, *entity) {
                lists.push(refs_to_entity(w, Some(alias), name)?);
            }
        }
        Target::Instance { addr, title } => {
            if let Some(alias) = &addr.alias
                && let Some(Err(err)) = model.upstream(alias).map(|s| &s.model)
            {
                r.notes.push(super::Note::UpstreamUnreadable { alias: alias.clone(), message: err.to_string() });
            }
            r.kind = if addr.alias.is_some() { ImpactKind::UpstreamInstance } else { ImpactKind::Instance };
            r.title = title.clone();
            let key = addr.to_string();
            r.candidates = text_candidates(&model, &mut r.notes, &key, "");
            if let Some(w) = &world {
                // Only refs written in this model's own files, so a host asking every model counts each once (`spec/05` 3).
                lists.push(references(w.own.refs_to(addr).map_err(ix_err)?, key));
                let q = addr.qualified_entity();
                for e in model.root_entities() {
                    if e.repository.as_ref().is_some_and(|x| x.medium == "external") && super::check::targets_of(e).contains(&q) {
                        r.notes.push(super::Note::ExternalIncomingNotIndexed { entity: e.name.clone() });
                    }
                }
            }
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
fn holders(w: &World, root: &ir::Entity, path: &str, option: Option<&str>) -> Result<AddressList, CmdError> {
    let ix_err = |e: crate::index::IndexError| CmdError::cannot_run("index-error", e.to_string());
    let mut lines = Vec::new();
    for row in w.own.rows(&root.name).map_err(ix_err)? {
        let ent = row.canonical(root).map_err(ix_err)?;
        let leaves = crate::value::canon::leaves(&ent);
        let hit: Vec<&crate::value::canon::Leaf> = leaves
            .iter()
            .filter(|l| l.field_path == path || l.field_path.starts_with(&format!("{path}.")))
            .filter(|l| option.is_none_or(|o| l.field_path == path && l.text == o))
            .collect();
        let has_child = option.is_none() && root_has_kind(&ent, path);
        if hit.is_empty() && !has_child {
            continue;
        }
        let first = hit.first();
        lines.push(AddressLine {
            address: format!("{}/{}", row.entity, row.id),
            inside: first.map(|l| l.child_path.clone()).unwrap_or_default(),
            field: None,
            to: None,
            value: first.map(|l| l.text.clone()),
            location: row.place(""),
        });
    }
    lines.sort_by(|a, b| a.address.cmp(&b.address));
    let list = match option {
        Some(o) => ListKind::Choosing { entity: root.name.clone(), path: path.into(), option: o.into() },
        None => ListKind::Holders { entity: root.name.clone(), path: path.into() },
    };
    Ok(AddressList { list, total: lines.len(), addresses: lines })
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
