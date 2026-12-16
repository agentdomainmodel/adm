//! `adm export` and `adm import`: canonical JSONL out and in (`spec/02` 6.2, `spec/04` 3.2).

use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::diag::{self, Diagnostic, codes};
use crate::instance::resolve::Target;
use crate::layout::{self, Address};
use crate::media::json;
use crate::model::{Model, ir};
use crate::value::canon::{self, CEnt, Interp};
use crate::value::raw::{At, Raw};
use schemars::JsonSchema;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

fn file_entity<'m>(m: &'m Model, name: &str) -> Result<&'m ir::Entity, CmdError> {
    if name.contains('.') {
        return Err(CmdError::cannot_run(
            "invalid-argument",
            format!("`{name}` belongs to an upstream: export and import work on this model's Entities"),
        ));
    }
    let e = m.entity(name).ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no root Entity `{name}`")))?;
    if e.repository.as_ref().is_none_or(|r| r.medium == "external") {
        return Err(CmdError::cannot_run("external", format!("{name} is external: export through its own store")));
    }
    Ok(e)
}

/// One canonical JSONL line: `"id"` first, then the canonical form (`spec/02` 3.3).
fn line(id: &str, data: &serde_json::Value) -> String {
    let mut m = serde_json::Map::new();
    m.insert("id".into(), serde_json::Value::String(id.into()));
    if let serde_json::Value::Object(o) = data {
        for (k, v) in o {
            m.insert(k.clone(), v.clone());
        }
    }
    serde_json::Value::Object(m).to_string()
}

/// `adm export <Entity>`: every instance as canonical JSONL, ordered by name. Refuses while the
/// Entity's files have format errors, which would drop data in the move.
pub fn export(ctx: &Context, entity: &str) -> Result<(String, usize), CmdError> {
    let model = ctx.open_strict()?;
    let e = file_entity(&model, entity)?;
    let world = World::open(&model)?;
    let ix_err = |x: crate::index::IndexError| CmdError::cannot_run("index-error", x.to_string());
    let errors = world.own.errors_of(&e.name).map_err(ix_err)?;
    if let Some(first) = errors.first() {
        return Err(CmdError::failed(
            "export-blocked",
            format!(
                "{} has {} format errors, which would be lost in export (first: {}) · run adm check",
                e.name,
                errors.len(),
                first.line_text()
            ),
        ));
    }
    let mut rows = world.own.rows(&e.name).map_err(ix_err)?;
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    let mut out = String::new();
    for r in &rows {
        let data: serde_json::Value = serde_json::from_str(&r.data).unwrap_or(serde_json::Value::Null);
        out.push_str(&line(&r.id, &data));
        out.push('\n');
    }
    Ok((out, rows.len()))
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ImportReport {
    pub root: String,
    pub anchor: Anchor,
    pub entity: String,
    pub input: String,
    pub dry_run: bool,
    /// Instances that passed every check.
    pub checked: usize,
    /// Instances written (0 on a dry run or when anything failed).
    pub imported: usize,
    pub diagnostics: Vec<Diagnostic>,
    /// Files written, relative to the model root.
    pub files: Vec<String>,
    pub notes: Vec<String>,
}

impl ImportReport {
    pub fn failed(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_error())
    }
}

/// `adm import <Entity>`: check every line against the current declaration and write all or nothing.
pub fn import(ctx: &Context, entity: &str, input: &str, label: &str, dry_run: bool) -> Result<ImportReport, CmdError> {
    let model = ctx.open_strict()?;
    let e = file_entity(&model, entity)?;
    let world = World::open(&model)?;
    let mut report = ImportReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        entity: e.name.clone(),
        input: label.into(),
        dry_run,
        checked: 0,
        imported: 0,
        diagnostics: vec![],
        files: vec![],
        notes: vec![],
    };
    let mut diags: Vec<Diagnostic> = Vec::new();
    // What already exists is judged on disk, not by the index (`spec/04` 3.2, `D117`).
    let on_disk = existing_on_disk(&model, e);
    diags.extend(on_disk.unreadable);
    let existing = on_disk.ids;
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut batch: Vec<(String, CEnt, u32)> = Vec::new();
    for (i, text) in input.split('\n').enumerate() {
        let line_no = i as u32 + 1;
        let text = text.trim_end_matches('\r');
        if text.trim().is_empty() {
            continue;
        }
        let err = |code: &str, at: At, msg: String| Diagnostic::error(code, label, at.line, Some(at.col), msg);
        let raw = match json::parse(text, line_no) {
            Ok(r) => r,
            Err(x) => {
                diags.push(err(
                    if x.duplicate_key { codes::DUPLICATE_KEY } else { codes::PARSE_ERROR },
                    x.at,
                    format!("JSON: {}", x.message),
                ));
                continue;
            }
        };
        let Raw::Map { mut entries, at } = raw else {
            diags.push(err(codes::PARSE_ERROR, At { line: line_no, col: 1 }, "a line holds one JSON object".into()));
            continue;
        };
        let id = match entries.iter().position(|(k, _, _)| k == "id") {
            Some(p) => match entries.remove(p) {
                (_, _, Raw::Str { text, .. }) if layout::is_instance_name(&text) => text,
                (_, iat, v) => {
                    diags.push(err(codes::ID_INVALID, iat, format!("\"id\" must be a lowercase kebab-case name, not {}", v.describe())));
                    continue;
                }
            },
            None => {
                diags.push(err(codes::ID_INVALID, at, "the line has no \"id\"".into()));
                continue;
            }
        };
        if let Some(prev) = seen.get(&id) {
            diags.push(err(codes::ID_DUPLICATE, at, format!("id `{id}` is already on line {prev} of the input")));
            continue;
        }
        seen.insert(id.clone(), line_no);
        if existing(&id) {
            diags.push(err(codes::ID_EXISTS, at, format!("{}/{id} already exists: import does not overwrite", e.name)));
            continue;
        }
        let mut it = Interp::new(label);
        let data = it.entity(e, &Raw::Map { entries, at }, at);
        diags.extend(it.diags);
        batch.push((id, data, line_no));
    }
    // References: existing instances, the batch itself, upstreams; external targets by shape and kind only.
    let in_batch: BTreeSet<String> = batch.iter().map(|(id, _, _)| format!("{}/{id}", e.name)).collect();
    for (_, data, _) in &batch {
        for r in canon::refs(e, data) {
            let Some(a) = Address::parse(&r.target) else { continue };
            if in_batch.contains(&r.target) {
                continue;
            }
            let at = r.at;
            match world.target(&a) {
                Target::Found(_) | Target::External | Target::Unchecked => {}
                Target::Missing => diags.push(Diagnostic::error(
                    codes::REF_MISSING,
                    label,
                    at.line,
                    Some(at.col),
                    format!("`{}` points at {}, which does not exist", r.field_path, r.target),
                )),
                Target::Unavailable(why) => diags.push(Diagnostic::error(
                    codes::UPSTREAM_UNAVAILABLE,
                    label,
                    at.line,
                    Some(at.col),
                    format!("`{}` → {} cannot be checked: {why}", r.field_path, r.target),
                )),
            }
        }
    }
    // Every instance must come back unchanged from the medium it is written in.
    if let Some(r) = &e.repository
        && r.medium != "jsonl"
    {
        for (id, data, line_no) in &batch {
            let text = render_card(e, data);
            let mut back_diags = Vec::new();
            let (back, _) = crate::instance::card_from_text(e, &text, "", &mut back_diags);
            if !back_diags.is_empty() || back.to_json() != data.to_json() {
                diags.push(Diagnostic::error(
                    codes::MEDIUM_UNFIT,
                    label,
                    *line_no,
                    Some(1),
                    format!(
                        "{}/{id} cannot be written as {} without change (a `##` or `#` heading line or leading blank lines in a body text)",
                        e.name, r.medium
                    ),
                ));
            }
        }
    }
    diag::sort(&mut diags);
    report.checked = batch.len();
    report.diagnostics = diags;
    if report.failed() || dry_run {
        return Ok(report);
    }
    write(&model, e, &batch, &mut report)?;
    report.notes.extend(old_files(&model, e));
    Ok(report)
}

struct OnDisk<'a> {
    ids: Box<dyn Fn(&str) -> bool + 'a>,
    /// Problems of a `jsonl` file that cannot be read whole: import writes nothing into it.
    unreadable: Vec<Diagnostic>,
}

/// Ids already in the Entity's place: a `yaml`·`markdown` file `<id>` exists whether it parses or not;
/// a `jsonl` file is read to its end.
fn existing_on_disk<'a>(m: &'a Model, e: &'a ir::Entity) -> OnDisk<'a> {
    let Some(place) = e.repository.as_ref().and_then(|r| r.resolved_path.clone()) else {
        return OnDisk { ids: Box::new(|_| false), unreadable: vec![] };
    };
    let medium = e.repository.as_ref().map(|r| r.medium.as_str()).unwrap_or("yaml");
    if medium == "jsonl" {
        let read = crate::instance::read_jsonl(m, e, &place);
        let unread: BTreeSet<u32> = read.unread_lines.iter().copied().collect();
        let unreadable = read.diags.into_iter().filter(|d| unread.contains(&d.line)).collect();
        let ids: BTreeSet<String> = read.instances.into_iter().map(|i| i.id).collect();
        return OnDisk { ids: Box::new(move |id| ids.contains(id)), unreadable };
    }
    let ext = crate::instance::extension(medium);
    OnDisk { ids: Box::new(move |id| std::fs::symlink_metadata(m.root.join(format!("{place}/{id}.{ext}"))).is_ok()), unreadable: vec![] }
}

fn write(m: &Model, e: &ir::Entity, batch: &[(String, CEnt, u32)], report: &mut ImportReport) -> Result<(), CmdError> {
    let io = |x: std::io::Error| CmdError::failed("io-error", x.to_string());
    let Some(r) = &e.repository else { return Ok(()) };
    let Some(place) = &r.resolved_path else { return Ok(()) };
    match r.medium.as_str() {
        "jsonl" => {
            let path = m.root.join(place);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(io)?;
            }
            let mut text = std::fs::read_to_string(&path).unwrap_or_default();
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            for (id, data, _) in batch {
                text.push_str(&line(id, &data.to_json()));
                text.push('\n');
            }
            std::fs::write(&path, text).map_err(io)?;
            report.files.push(place.clone());
        }
        medium => {
            std::fs::create_dir_all(m.root.join(place)).map_err(io)?;
            let ext = crate::instance::extension(medium);
            for (id, data, _) in batch {
                let rel = format!("{place}/{id}.{ext}");
                let text = render_card(e, data);
                std::fs::write(m.root.join(&rel), text).map_err(io)?;
                report.files.push(rel);
            }
        }
    }
    report.imported = batch.len();
    Ok(())
}

/// Files of another medium left in this Entity's default places after a medium change (`spec/04` 3.2).
fn old_files(m: &Model, e: &ir::Entity) -> Vec<String> {
    let Some(r) = &e.repository else { return vec![] };
    let mut notes = Vec::new();
    let folder = layout::default_place(&e.name, "yaml");
    let jsonl = layout::default_place(&e.name, "jsonl");
    for (ext, medium) in [("yaml", "yaml"), ("md", "markdown")] {
        if r.medium == medium {
            continue;
        }
        if !crate::instance::card_files(m, &folder, ext).is_empty() {
            notes.push(format!("old files remain: {folder}/*.{ext} · remove them, then run adm check"));
        }
    }
    if r.medium != "jsonl" && m.root.join(&jsonl).is_file() {
        notes.push(format!("old files remain: {jsonl} · remove it, then run adm check"));
    }
    notes
}

/// The file text of a `yaml` or `markdown` instance.
fn render_card(e: &ir::Entity, data: &CEnt) -> String {
    let view = super::read::full_view(data);
    match e.repository.as_ref() {
        Some(r) if r.medium == "markdown" => crate::render::body::markdown(&view, &r.body),
        _ => crate::render::body::yaml(&view, 0, &[]),
    }
}
