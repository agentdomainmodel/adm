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

/// One canonical object: `"id"` first, then the canonical form (`spec/02` 3.3).
fn object(id: &str, data: &serde_json::Value) -> serde_json::Value {
    let mut m = serde_json::Map::new();
    m.insert("id".into(), serde_json::Value::String(id.into()));
    if let serde_json::Value::Object(o) = data {
        for (k, v) in o {
            m.insert(k.clone(), v.clone());
        }
    }
    serde_json::Value::Object(m)
}

/// One canonical JSONL line.
fn line(id: &str, data: &serde_json::Value) -> String {
    object(id, data).to_string()
}

/// `adm export <Entity>`: every instance as canonical JSONL, ordered by name. Refuses while the
/// Entity's files have format errors, which would drop data in the move.
pub fn export(ctx: &Context, entity: &str) -> Result<(String, usize), CmdError> {
    let objects = export_objects(ctx, entity)?;
    let mut out = String::new();
    for o in &objects {
        out.push_str(&o.to_string());
        out.push('\n');
    }
    Ok((out, objects.len()))
}

/// The canonical objects `adm export` writes, `"id"` first, ordered by name (`adm serve` returns them).
pub fn export_objects(ctx: &Context, entity: &str) -> Result<Vec<serde_json::Value>, CmdError> {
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
    rows.iter()
        .map(|r| {
            // The index stores what it wrote itself: data it cannot read back is an index fault, not "nothing".
            let data: serde_json::Value = serde_json::from_str(&r.data)
                .map_err(|x| CmdError::cannot_run("index-error", format!("index: stored data of {}/{} is not JSON: {x}", e.name, r.id)))?;
            Ok(object(&r.id, &data))
        })
        .collect()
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
    pub notes: Vec<super::Note>,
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
        match existing(&id) {
            Ok(true) => {
                diags.push(err(codes::ID_EXISTS, at, format!("{}/{id} already exists: import does not overwrite", e.name)));
                continue;
            }
            Ok(false) => {}
            Err(why) => {
                diags.push(err(codes::PARSE_ERROR, at, why));
                continue;
            }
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
    // Every instance must come back unchanged from the medium it is written in. `yaml` holds every
    // canonical value; only a `markdown` body section can fail to (`spec/02` 6.1, `D119`). A problem the
    // re-read finds that has nothing to do with the medium keeps its own code.
    if let Some(r) = &e.repository
        && r.medium != "jsonl"
    {
        // Lines already wrong are not written anyway: the re-read would only repeat their problems.
        let wrong: BTreeSet<u32> = diags.iter().filter(|d| d.is_error()).map(|d| d.line).collect();
        for (id, data, line_no) in batch.iter().filter(|(_, _, l)| !wrong.contains(l)) {
            let text = render_card(e, data);
            let mut back_diags = Vec::new();
            let (back, _) = crate::instance::card_from_text(e, &text, "", &mut back_diags);
            let same = back_diags.is_empty() && back.to_json() == data.to_json();
            if same {
                continue;
            }
            match unfit_reason(e, data, &back, &r.body) {
                Some(why) => {
                    diags.push(Diagnostic::error(codes::MEDIUM_UNFIT, label, *line_no, Some(1), format!("{}/{id}: {why}", e.name)));
                }
                None if !back_diags.is_empty() => {
                    for d in &back_diags {
                        let msg = format!("{}/{id}: {}", e.name, d.message);
                        let line = *line_no;
                        diags.push(Diagnostic {
                            severity: d.severity,
                            code: d.code.clone(),
                            file: label.into(),
                            line,
                            col: Some(1),
                            message: msg,
                        });
                    }
                }
                None => {
                    let msg = format!("{}/{id}: cannot be written as {} without change", e.name, r.medium);
                    diags.push(Diagnostic::error(codes::MEDIUM_UNFIT, label, *line_no, Some(1), msg));
                }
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

/// Whether `<id>` exists; `Err` when that cannot be told (the place cannot be read).
type Exists<'a> = Box<dyn Fn(&str) -> Result<bool, String> + 'a>;

struct OnDisk<'a> {
    ids: Exists<'a>,
    /// Problems of a `jsonl` file that cannot be read whole: import writes nothing into it.
    unreadable: Vec<Diagnostic>,
}

/// Ids already in the Entity's place: a `yaml`·`markdown` file `<id>` exists whether it parses or not;
/// a `jsonl` file is read to its end.
fn existing_on_disk<'a>(m: &'a Model, e: &'a ir::Entity) -> OnDisk<'a> {
    let Some(place) = e.repository.as_ref().and_then(|r| r.resolved_path.clone()) else {
        return OnDisk { ids: Box::new(|_| Ok(false)), unreadable: vec![] };
    };
    let medium = e.repository.as_ref().map(|r| r.medium.as_str()).unwrap_or("yaml");
    if medium == "jsonl" {
        let read = crate::instance::read_jsonl(m, e, &place);
        let unread: BTreeSet<u32> = read.unread_lines.iter().copied().collect();
        let unreadable = read.diags.into_iter().filter(|d| unread.contains(&d.line)).collect();
        let ids: BTreeSet<String> = read.instances.into_iter().map(|i| i.id).collect();
        return OnDisk { ids: Box::new(move |id| Ok(ids.contains(id))), unreadable };
    }
    let ext = crate::instance::extension(medium);
    let exists = move |id: &str| {
        let rel = format!("{place}/{id}.{ext}");
        match std::fs::symlink_metadata(m.root.join(&rel)) {
            Ok(_) => Ok(true),
            Err(x) if crate::layout::absent(&x) => Ok(false),
            Err(x) => Err(format!("cannot tell whether {rel} exists: {x}")),
        }
    };
    OnDisk { ids: Box::new(exists), unreadable: vec![] }
}

/// Write the batch: every file goes to a staging folder under `.adm/` first and is renamed into place
/// only when all were written, so a failure before the renames changes nothing (`spec/04` 3.2, `D117`).
fn write(m: &Model, e: &ir::Entity, batch: &[(String, CEnt, u32)], report: &mut ImportReport) -> Result<(), CmdError> {
    let Some(r) = &e.repository else { return Ok(()) };
    let Some(place) = &r.resolved_path else { return Ok(()) };
    let io = |rel: &str, x: std::io::Error| CmdError::cannot_run("io-error", format!("{rel}: {x}"));
    let stage_rel = format!(".adm/import-{}", std::process::id());
    let stage = m.root.join(&stage_rel);
    std::fs::create_dir_all(&stage).map_err(|x| io(&stage_rel, x))?;
    let staged = (|| -> Result<Vec<(std::path::PathBuf, String)>, CmdError> {
        let mut planned = Vec::new();
        let mut put = |rel: String, bytes: &[u8], n: usize| -> Result<(), CmdError> {
            let tmp = stage.join(format!("{n}"));
            std::fs::write(&tmp, bytes).map_err(|x| io(&format!("{stage_rel}/{n}"), x))?;
            planned.push((tmp, rel));
            Ok(())
        };
        match r.medium.as_str() {
            "jsonl" => {
                let path = m.root.join(place);
                if let Some(dir) = path.parent() {
                    let dir_rel = std::path::Path::new(place).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
                    std::fs::create_dir_all(dir).map_err(|x| io(&dir_rel, x))?;
                }
                let mut bytes = match std::fs::read(&path) {
                    Ok(b) => b,
                    Err(x) if crate::layout::absent(&x) => Vec::new(),
                    Err(x) => return Err(io(place, x)),
                };
                if !bytes.is_empty() && !bytes.ends_with(b"\n") {
                    bytes.push(b'\n');
                }
                for (id, data, _) in batch {
                    bytes.extend_from_slice(line(id, &data.to_json()).as_bytes());
                    bytes.push(b'\n');
                }
                put(place.clone(), &bytes, 0)?;
            }
            medium => {
                std::fs::create_dir_all(m.root.join(place)).map_err(|x| io(place, x))?;
                let ext = crate::instance::extension(medium);
                for (n, (id, data, _)) in batch.iter().enumerate() {
                    put(format!("{place}/{id}.{ext}"), render_card(e, data).as_bytes(), n)?;
                }
            }
        }
        Ok(planned)
    })();
    let planned = match staged {
        Ok(p) => p,
        Err(err) => {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(err);
        }
    };
    for (tmp, rel) in planned {
        if let Err(x) = std::fs::rename(&tmp, m.root.join(&rel)) {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(io(&rel, x));
        }
        if r.medium == "jsonl" || !report.files.contains(&rel) {
            report.files.push(rel);
        }
    }
    let _ = std::fs::remove_dir_all(&stage);
    report.imported = batch.len();
    Ok(())
}

/// Files of another medium left in this Entity's default places after a medium change (`spec/04` 3.2).
fn old_files(m: &Model, e: &ir::Entity) -> Vec<super::Note> {
    let Some(r) = &e.repository else { return vec![] };
    let mut notes = Vec::new();
    let folder = layout::default_place(&e.name, "yaml");
    let jsonl = layout::default_place(&e.name, "jsonl");
    for (ext, medium) in [("yaml", "yaml"), ("md", "markdown")] {
        if r.medium == medium {
            continue;
        }
        let unreadable = std::fs::read_dir(m.root.join(&folder)).is_err_and(|x| !crate::layout::absent(&x));
        if unreadable || !crate::instance::card_files(m, &folder, ext).is_empty() {
            notes.push(super::Note::OldFilesRemain { place: format!("{folder}/*.{ext}"), single_file: false });
        }
    }
    if r.medium != "jsonl" && std::fs::symlink_metadata(m.root.join(&jsonl)).is_ok_and(|md| !md.is_dir()) {
        notes.push(super::Note::OldFilesRemain { place: jsonl, single_file: true });
    }
    notes
}

/// Why a value does not come back the same from its medium: a `markdown` body section, named with the
/// real cause (`D119`).
fn unfit_reason(e: &ir::Entity, data: &CEnt, back: &CEnt, body: &[String]) -> Option<String> {
    if e.repository.as_ref().is_none_or(|r| r.medium != "markdown") {
        return None;
    }
    for key in body {
        let Some(canon::CVal::Text(text)) = data.field(key).map(|f| &f.val) else { continue };
        let changed = data.field(key).map(|f| f.val.to_json()) != back.field(key).map(|f| f.val.to_json());
        if let Some(why) = section_trouble(text).or_else(|| changed.then(|| "it does not read back the same from a section".into())) {
            return Some(format!("`{key}` cannot be a markdown `## {key}` section as it is: {why}"));
        }
    }
    None
}

/// What in a text would change it in a `## <key>` section: a heading line, a setext underline, or blank
/// lines and spaces at its start.
fn section_trouble(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let heading = lines.iter().find(|l| {
        let hashes = l.chars().take_while(|c| *c == '#').count();
        (1..=2).contains(&hashes) && l[hashes..].chars().next().is_none_or(|c| c == ' ' || c == '\t')
    });
    if let Some(h) = heading {
        return Some(format!("the line `{}` would start a new section", h.trim_end()));
    }
    let underline = lines.windows(2).find(|w| {
        let u = w[1].trim();
        !w[0].trim().is_empty() && !u.is_empty() && (u.chars().all(|c| c == '-') || u.chars().all(|c| c == '='))
    });
    if let Some(w) = underline {
        return Some(format!("`{}` under `{}` would make a heading", w[1].trim(), w[0].trim_end()));
    }
    text.starts_with(['\n', ' ', '\t']).then(|| "a section does not keep blank lines or spaces at its start".to_string())
}

/// The file text of a `yaml` or `markdown` instance.
fn render_card(e: &ir::Entity, data: &CEnt) -> String {
    let view = super::read::full_view(data);
    match e.repository.as_ref() {
        Some(r) if r.medium == "markdown" => crate::render::body::markdown(&view, &r.body),
        _ => crate::render::body::yaml(&view, 0, &[]),
    }
}
