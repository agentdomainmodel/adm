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
use std::sync::atomic::{AtomicU64, Ordering};

fn file_entity<'m>(m: &'m Model, name: &str) -> Result<&'m ir::Entity, CmdError> {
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
            if k != "id" {
                m.insert(k.clone(), v.clone());
            }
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
    if let Some(r) = &e.repository
        && let Some(place) = r.resolved_path.as_deref()
    {
        if let Some(link) = layout::closed::symlink_along(&model.root, place) {
            return Err(CmdError::failed(
                "export-blocked",
                format!("{} cannot be exported because `{link}` is a symbolic link · run adm check", e.name),
            ));
        }
        if r.medium != "jsonl"
            && let Ok(rd) = std::fs::read_dir(model.root.join(place))
        {
            for entry in rd.flatten() {
                let is_link = entry
                    .file_type()
                    .or_else(|_| std::fs::symlink_metadata(entry.path()).map(|md| md.file_type()))
                    .is_ok_and(|t| t.is_symlink());
                if is_link {
                    let rel = format!("{place}/{}", entry.file_name().to_string_lossy());
                    return Err(CmdError::failed(
                        "export-blocked",
                        format!("{} cannot be exported because `{rel}` is a symbolic link · run adm check", e.name),
                    ));
                }
            }
        }
    }
    let world = World::open(&model)?;
    let ix_err = |x: crate::index::IndexError| CmdError::cannot_run("index-error", x.to_string());
    let unreadable = world.own.unreadable_places_of(&e.name).map_err(ix_err)?;
    if let Some(first) = unreadable.first() {
        return Err(CmdError::failed(
            "export-blocked",
            format!("{} cannot be exported because `{}` cannot be read ({}) · run adm check", e.name, first.path, first.message),
        ));
    }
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

/// Acquire a per-model exclusive lock in the OS temp directory so concurrent `adm import` runs
/// serialize cleanly without creating untracked files under `.adm/` or locking target files across
/// rename (which fails on Windows).
fn acquire_import_lock(root: &std::path::Path) -> Result<std::fs::File, CmdError> {
    let key = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let hash = blake3::hash(key.as_os_str().as_encoded_bytes()).to_hex();
    let lock_path = std::env::temp_dir().join(format!("adm-import-{}.lock", &hash[..16]));
    let f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|x| CmdError::cannot_run("io-error", format!("{}: {x}", lock_path.display())))?;
    f.lock().map_err(|x| CmdError::cannot_run("io-error", format!("{}: {x}", lock_path.display())))?;
    Ok(f)
}

/// `adm import <Entity>`: check every line against the current declaration and write all or nothing.
pub fn import(ctx: &Context, entity: &str, input: &str, label: &str, dry_run: bool) -> Result<ImportReport, CmdError> {
    let model = ctx.open_strict()?;
    let e = file_entity(&model, entity)?;
    let _import_lock = acquire_import_lock(&model.root)?;
    let stale = layout::closed::stale_imports(&model.root);
    if !stale.is_empty() {
        return Err(CmdError::cannot_run(
            codes::STALE_IMPORT,
            format!("interrupted import left {} behind: inspect and remove it before running adm import", stale.join(", ")),
        ));
    }
    let world = World::open(&model)?;
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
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
    let jsonl_stamp = on_disk.jsonl_stamp;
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
    // References: existing instances and the batch itself; external targets by shape and kind only.
    let in_batch: BTreeSet<String> = batch.iter().map(|(id, _, _)| format!("{}/{id}", e.name)).collect();
    for (_, data, _) in &batch {
        for r in canon::refs(e, data) {
            let Some(a) = Address::parse(&r.target) else { continue };
            if in_batch.contains(&r.target) {
                continue;
            }
            let at = r.at;
            match world.target(&a)? {
                Target::Found(_) | Target::External => {}
                Target::Missing => {
                    let blocked = match world.entity_of(&a) {
                        Ok(td) => world
                            .own
                            .unreadable_blocking_target(td, &a.id)
                            .map_err(|x| CmdError::cannot_run("index-error", x.to_string()))?,
                        Err(_) => None,
                    };
                    if let Some((u, is_jsonl_lines)) = blocked {
                        let why = if is_jsonl_lines {
                            format!("`{}` has unreadable lines", u.path)
                        } else {
                            format!("`{}` ({})", u.path, u.message)
                        };
                        diags.push(Diagnostic::error(
                            codes::PARSE_ERROR,
                            label,
                            at.line,
                            Some(at.col),
                            format!("cannot verify `{}` → {}: {why} · run adm check", r.field_path, r.target),
                        ));
                    } else {
                        diags.push(Diagnostic::error(
                            codes::REF_MISSING,
                            label,
                            at.line,
                            Some(at.col),
                            format!("`{}` points at {}, which does not exist", r.field_path, r.target),
                        ));
                    }
                }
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
        let wrong: BTreeSet<u32> = diags.iter().filter(|d| d.is_error() && d.file == label).map(|d| d.line).collect();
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
    write(&model, e, &batch, jsonl_stamp.as_ref(), &mut report)?;
    report.notes.extend(old_files(&model, e));
    Ok(report)
}

/// Fingerprint of a `jsonl` file captured when checking existing ids, so a concurrent write before
/// commit is detected instead of silently overwritten.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FileStamp {
    exists: bool,
    len: u64,
    mtime: Option<std::time::SystemTime>,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    dev: u64,
}

fn file_stamp(path: &std::path::Path) -> Result<FileStamp, std::io::Error> {
    match std::fs::symlink_metadata(path) {
        Ok(md) => {
            #[cfg(unix)]
            let (ino, dev) = {
                use std::os::unix::fs::MetadataExt;
                (md.ino(), md.dev())
            };
            Ok(FileStamp {
                exists: true,
                len: md.len(),
                mtime: md.modified().ok(),
                #[cfg(unix)]
                ino,
                #[cfg(unix)]
                dev,
            })
        }
        Err(e) if layout::absent(&e) => Ok(FileStamp {
            exists: false,
            len: 0,
            mtime: None,
            #[cfg(unix)]
            ino: 0,
            #[cfg(unix)]
            dev: 0,
        }),
        Err(e) => Err(e),
    }
}

/// Whether `<id>` exists; `Err` when that cannot be told (the place cannot be read).
type Exists<'a> = Box<dyn Fn(&str) -> Result<bool, String> + 'a>;

struct OnDisk<'a> {
    ids: Exists<'a>,
    /// Problems of a `jsonl` file or symlinked place that cannot be read whole: import writes nothing.
    unreadable: Vec<Diagnostic>,
    jsonl_stamp: Option<FileStamp>,
}

/// Ids already in the Entity's place: a `yaml`·`markdown` file `<id>` exists whether it parses or not;
/// a `jsonl` file is read to its end.
fn existing_on_disk<'a>(m: &'a Model, e: &'a ir::Entity) -> OnDisk<'a> {
    let Some(place) = e.repository.as_ref().and_then(|r| r.resolved_path.clone()) else {
        return OnDisk { ids: Box::new(|_| Ok(false)), unreadable: vec![], jsonl_stamp: None };
    };
    let medium = e.repository.as_ref().map(|r| r.medium.as_str()).unwrap_or("yaml");
    if medium == "jsonl" {
        let stamp = file_stamp(&m.root.join(&place)).ok();
        let read = crate::instance::read_jsonl(m, e, &place);
        let unread: BTreeSet<u32> = read.unread_lines.iter().copied().collect();
        let unreadable = read.diags.into_iter().filter(|d| unread.contains(&d.line)).collect();
        let ids: BTreeSet<String> = read.instances.into_iter().map(|i| i.id).collect();
        return OnDisk { ids: Box::new(move |id| Ok(ids.contains(id))), unreadable, jsonl_stamp: stamp };
    }
    if let Some(link) = layout::closed::symlink_along(&m.root, &place) {
        let diag = Diagnostic::error(
            codes::UNDECLARED_ENTRY,
            link.clone(),
            1,
            None,
            format!("`{link}` is a symbolic link: adm does not follow links in closed places"),
        );
        return OnDisk { ids: Box::new(|_| Ok(false)), unreadable: vec![diag], jsonl_stamp: None };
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
    OnDisk { ids: Box::new(exists), unreadable: vec![], jsonl_stamp: None }
}

fn create_stage_dir(stage: &std::path::Path) -> std::io::Result<()> {
    if let Some(parent) = stage.parent() {
        std::fs::create_dir_all(parent)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new().mode(0o700).create(stage)
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir(stage)
    }
}

/// Move a staged file into a new destination without overwriting an existing file.
fn place_new_file(tmp: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    match std::fs::hard_link(tmp, dst) {
        Ok(()) => {
            let _ = std::fs::remove_file(tmp);
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::Unsupported => match std::fs::symlink_metadata(dst) {
            Ok(_) => Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "destination already exists")),
            Err(m) if layout::absent(&m) => std::fs::rename(tmp, dst),
            Err(m) => Err(m),
        },
        Err(e) => Err(e),
    }
}

/// Place all staged card files, rolling back every already-placed file if any step fails.
fn commit_cards(
    root: &std::path::Path,
    stage: &std::path::Path,
    planned: Vec<(std::path::PathBuf, String)>,
) -> Result<Vec<String>, CmdError> {
    let mut moved: Vec<String> = Vec::new();
    for (tmp, rel) in planned {
        if let Err(x) = place_new_file(&tmp, &root.join(&rel)) {
            let mut stuck = Vec::new();
            for done in &moved {
                if std::fs::remove_file(root.join(done)).is_err() {
                    stuck.push(done.clone());
                }
            }
            let _ = std::fs::remove_dir_all(stage);
            let msg = if stuck.is_empty() {
                format!("{rel}: {x}")
            } else {
                format!("{rel}: {x} (rollback could not remove: {})", stuck.join(", "))
            };
            return Err(CmdError::cannot_run("io-error", msg));
        }
        moved.push(rel);
    }
    let _ = std::fs::remove_dir_all(stage);
    Ok(moved)
}

static STAGE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Write the batch: every file goes to a staging folder under `.adm/` first and is moved into place
/// only when all were written, so a failure before commit changes nothing (`spec/04` 3.2, `D117`).
fn write(
    m: &Model,
    e: &ir::Entity,
    batch: &[(String, CEnt, u32)],
    jsonl_stamp: Option<&FileStamp>,
    report: &mut ImportReport,
) -> Result<(), CmdError> {
    let Some(r) = &e.repository else { return Ok(()) };
    let Some(place) = &r.resolved_path else { return Ok(()) };
    let io = |rel: &str, x: std::io::Error| CmdError::cannot_run("io-error", format!("{rel}: {x}"));
    let seq = STAGE_SEQ.fetch_add(1, Ordering::Relaxed);
    let stage_rel = format!(".adm/import-{}-{seq}", std::process::id());
    let stage = m.root.join(&stage_rel);
    create_stage_dir(&stage).map_err(|x| io(&stage_rel, x))?;
    match r.medium.as_str() {
        "jsonl" => {
            let res = commit_jsonl(m, place, batch, jsonl_stamp, &stage, &stage_rel);
            let _ = std::fs::remove_dir_all(&stage);
            res?;
            report.files.push(place.clone());
            report.imported = batch.len();
            Ok(())
        }
        medium => {
            if let Some(link) = layout::closed::symlink_along(&m.root, place) {
                let _ = std::fs::remove_dir_all(&stage);
                return Err(CmdError::cannot_run(
                    "io-error",
                    format!("`{link}` is a symbolic link: adm does not follow links in closed places"),
                ));
            }
            let staged = (|| -> Result<Vec<(std::path::PathBuf, String)>, CmdError> {
                std::fs::create_dir_all(m.root.join(place)).map_err(|x| io(place, x))?;
                let ext = crate::instance::extension(medium);
                let mut planned = Vec::with_capacity(batch.len());
                for (n, (id, data, _)) in batch.iter().enumerate() {
                    let tmp = stage.join(format!("{n}"));
                    std::fs::write(&tmp, render_card(e, data).as_bytes()).map_err(|x| io(&format!("{stage_rel}/{n}"), x))?;
                    planned.push((tmp, format!("{place}/{id}.{ext}")));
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
            let moved = commit_cards(&m.root, &stage, planned)?;
            for rel in moved {
                if !report.files.contains(&rel) {
                    report.files.push(rel);
                }
            }
            report.imported = batch.len();
            Ok(())
        }
    }
}

fn commit_jsonl(
    m: &Model,
    place: &str,
    batch: &[(String, CEnt, u32)],
    stamp_before: Option<&FileStamp>,
    stage: &std::path::Path,
    stage_rel: &str,
) -> Result<(), CmdError> {
    let io = |rel: &str, x: std::io::Error| CmdError::cannot_run("io-error", format!("{rel}: {x}"));
    if let Some(link) = layout::closed::symlink_along(&m.root, place) {
        return Err(CmdError::cannot_run("io-error", format!("`{link}` is a symbolic link: adm does not follow links in closed places")));
    }
    let path = m.root.join(place);
    if let Some(dir) = path.parent() {
        let dir_rel = std::path::Path::new(place).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        std::fs::create_dir_all(dir).map_err(|x| io(&dir_rel, x))?;
    }
    let existed = stamp_before.is_some_and(|s| s.exists);
    let stamp_now = file_stamp(&path).map_err(|x| io(place, x))?;
    if stamp_before.is_some_and(|before| *before != stamp_now) {
        return Err(CmdError::cannot_run("io-error", format!("{place}: file changed during import: retry adm import")));
    }
    let existing_perms = if existed { Some(std::fs::symlink_metadata(&path).map_err(|x| io(place, x))?.permissions()) } else { None };
    let mut bytes = if existed { std::fs::read(&path).map_err(|x| io(place, x))? } else { Vec::new() };
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        bytes.push(b'\n');
    }
    for (id, data, _) in batch {
        bytes.extend_from_slice(line(id, &data.to_json()).as_bytes());
        bytes.push(b'\n');
    }
    let tmp = stage.join("0");
    std::fs::write(&tmp, &bytes).map_err(|x| io(&format!("{stage_rel}/0"), x))?;
    if let Some(perms) = existing_perms {
        std::fs::set_permissions(&tmp, perms).map_err(|x| io(&format!("{stage_rel}/0"), x))?;
    }
    // Re-check right before commit so concurrent appends by external tools are not overwritten.
    let stamp_commit = file_stamp(&path).map_err(|x| io(place, x))?;
    if stamp_before.is_some_and(|before| *before != stamp_commit) {
        return Err(CmdError::cannot_run("io-error", format!("{place}: file changed during import: retry adm import")));
    }
    if existed {
        std::fs::rename(&tmp, &path).map_err(|x| io(place, x))?;
    } else {
        place_new_file(&tmp, &path).map_err(|x| {
            if x.kind() == std::io::ErrorKind::AlreadyExists {
                CmdError::cannot_run("io-error", format!("{place}: file changed during import: retry adm import"))
            } else {
                io(place, x)
            }
        })?;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(label: &str) -> std::path::PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let ns = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let dir =
            std::env::temp_dir().join(format!("adm-transfer-{label}-{}-{ns}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).expect("scratch");
        dir
    }

    #[test]
    fn commit_cards_rolls_back_on_partial_failure() {
        let root = scratch("rollback");
        std::fs::create_dir_all(root.join("adm_instances/E")).expect("dir");
        let stage = root.join(".adm/import-test-1");
        create_stage_dir(&stage).expect("stage");
        let f0 = stage.join("0");
        let f1 = stage.join("1");
        std::fs::write(&f0, "t: a\n").expect("w0");
        std::fs::write(&f1, "t: b\n").expect("w1");
        // Pre-create second target so placement fails mid-loop without overwriting it.
        std::fs::write(root.join("adm_instances/E/b.yaml"), "t: existing\n").expect("existing");
        let planned = vec![(f0, "adm_instances/E/a.yaml".into()), (f1, "adm_instances/E/b.yaml".into())];
        let err = commit_cards(&root, &stage, planned).expect_err("must fail on existing b.yaml");
        assert_eq!(err.code, "io-error");
        assert!(!root.join("adm_instances/E/a.yaml").exists(), "a.yaml must be rolled back");
        assert_eq!(std::fs::read_to_string(root.join("adm_instances/E/b.yaml")).expect("b"), "t: existing\n");
        assert!(!stage.exists(), "stage folder must be cleaned up");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn commit_jsonl_refuses_to_overwrite_concurrent_append() {
        let root = scratch("jsonl-race");
        std::fs::create_dir_all(root.join(".adm")).expect("adm");
        std::fs::create_dir_all(root.join("adm_instances")).expect("inst");
        std::fs::write(
            root.join(".adm/model.adm"),
            "model m (모델) {\n  summary s\n}\n\nentity Log (로그) {\n  summary s\n  identity i\n  repository jsonl\n  t (글) text\n}\n",
        )
        .expect("model");
        let path = root.join("adm_instances/Log.jsonl");
        std::fs::write(&path, "{\"id\":\"a\",\"t\":\"first\"}\n").expect("initial");
        let stamp_before = file_stamp(&path).expect("stamp");
        // Simulate another process appending a line before commit runs.
        std::fs::write(&path, "{\"id\":\"a\",\"t\":\"first\"}\n{\"id\":\"ext\",\"t\":\"appended\"}\n").expect("append");
        let m = Model::load(&root, &Default::default()).expect("load");
        let stage = root.join(".adm/import-test-race");
        create_stage_dir(&stage).expect("stage");
        let err = commit_jsonl(&m, "adm_instances/Log.jsonl", &[], Some(&stamp_before), &stage, ".adm/import-test-race")
            .expect_err("must detect concurrent change");
        assert!(err.message.contains("file changed during import"), "unexpected error: {}", err.message);
        let content = std::fs::read_to_string(&path).expect("read");
        assert!(content.contains("\"ext\""), "externally appended line must not be lost");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn commit_jsonl_refuses_to_overwrite_concurrent_creation() {
        let root = scratch("jsonl-create-race");
        std::fs::create_dir_all(root.join(".adm")).expect("adm");
        std::fs::create_dir_all(root.join("adm_instances")).expect("inst");
        std::fs::write(
            root.join(".adm/model.adm"),
            "model m (모델) {\n  summary s\n}\n\nentity Log (로그) {\n  summary s\n  identity i\n  repository jsonl\n  t (글) text\n}\n",
        )
        .expect("model");
        let path = root.join("adm_instances/Log.jsonl");
        let stamp_before = file_stamp(&path).expect("stamp absent");
        assert!(!stamp_before.exists);
        // Simulate another process creating the jsonl file before commit runs.
        std::fs::write(&path, "{\"id\":\"ext\",\"t\":\"created\"}\n").expect("create");
        let m = Model::load(&root, &Default::default()).expect("load");
        let stage = root.join(".adm/import-test-create-race");
        create_stage_dir(&stage).expect("stage");
        let err = commit_jsonl(&m, "adm_instances/Log.jsonl", &[], Some(&stamp_before), &stage, ".adm/import-test-create-race")
            .expect_err("must detect concurrent creation");
        assert!(err.message.contains("file changed during import"), "unexpected error: {}", err.message);
        let content = std::fs::read_to_string(&path).expect("read");
        assert!(content.contains("\"ext\""), "concurrently created file must not be overwritten");
        let _ = std::fs::remove_dir_all(&root);
    }
}
