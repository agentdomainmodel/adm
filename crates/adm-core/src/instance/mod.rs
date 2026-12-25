//! Instances of the built-in file media, read into canonical form (`spec/02` 3·4).

use crate::diag::{Diagnostic, codes};
use crate::layout;
use crate::media::{json, markdown, yaml};
use crate::model::{Model, ir};
use crate::value::canon::{CEnt, Interp, InvalidSlot};
use crate::value::raw::{At, Raw};
use std::collections::BTreeMap;
use std::path::Path;

/// One root instance read from a file.
#[derive(Debug, Clone)]
pub struct Instance {
    pub entity: String,
    pub id: String,
    /// Path relative to the model root.
    pub rel: String,
    /// Path as shown, relative to the model root.
    pub file: String,
    /// `jsonl`: line number, byte offset and length of the line.
    pub line: Option<u32>,
    pub offset: Option<(u64, u64)>,
    /// Modification time in milliseconds (`yaml`·`markdown` only, `spec/02` 4.2).
    pub mtime_ms: Option<i64>,
    pub data: CEnt,
    /// Declared slots whose written values were invalid and dropped from `data`.
    pub invalid_slots: Vec<InvalidSlot>,
    /// The file or line had format problems.
    pub broken: bool,
    /// The file could not be parsed at all: it is not indexed for search (`spec/03` 2.3).
    pub unparsed: bool,
}

impl Instance {
    /// `file` or `file:line`.
    pub fn location(&self) -> String {
        match self.line {
            Some(l) => format!("{}:{l}", self.file),
            None => self.file.clone(),
        }
    }
}

/// What reading a file gave: instances and their format problems.
#[derive(Debug, Default)]
pub struct Read {
    pub instances: Vec<Instance>,
    pub diags: Vec<Diagnostic>,
    /// `jsonl` lines that gave no instance (not UTF-8, not parsed, no usable id): each one is
    /// "not indexed", never "nothing" (`D117`, `spec/03` 2.3).
    pub unread_lines: Vec<u32>,
}

/// Modification time in milliseconds since 1970, negative before it.
pub fn mtime_ms(meta: &std::fs::Metadata) -> Option<i64> {
    meta.modified().ok().map(|t| crate::index::unix_ns(t).div_euclid(1_000_000))
}

fn parse_error(file: &str, at: At, code: &str, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::error(code, file, at.line, Some(at.col), msg)
}

/// Extension of instance files of a medium.
pub fn extension(medium: &str) -> &'static str {
    match medium {
        "markdown" => "md",
        _ => "yaml",
    }
}

/// Read one `yaml` or `markdown` instance file (`<place>/<id>.<ext>`).
pub fn read_card(m: &Model, e: &ir::Entity, rel: &str) -> Read {
    let file = rel.to_string();
    let path = m.root.join(rel);
    let id = Path::new(rel).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut out = Read::default();
    let meta = std::fs::metadata(&path).ok();
    let unread = |at: At, msg: String, out: &mut Read| {
        // The file is there but cannot be read: an unparsed instance, not a missing one (`D117`).
        out.diags.push(parse_error(&file, at, codes::PARSE_ERROR, msg));
        out.instances.push(Instance {
            entity: e.name.clone(),
            id: id.clone(),
            rel: rel.to_string(),
            file: file.clone(),
            line: None,
            offset: None,
            mtime_ms: meta.as_ref().and_then(mtime_ms),
            data: CEnt::default(),
            invalid_slots: vec![],
            broken: true,
            unparsed: true,
        });
    };
    let src = match std::fs::read(&path).map(crate::media::decode) {
        Ok(Ok(s)) => s,
        Ok(Err((at, msg))) => {
            unread(at, msg, &mut out);
            return out;
        }
        Err(err) => {
            unread(At { line: 1, col: 1 }, format!("cannot read the file: {err}"), &mut out);
            return out;
        }
    };
    if !layout::is_instance_name(&id) {
        out.diags.push(parse_error(
            &file,
            At { line: 1, col: 1 },
            codes::ID_INVALID,
            format!("`{id}` is not a valid instance name: use lowercase letters, digits and `-` between them"),
        ));
    }
    let before = out.diags.len();
    let (data, invalid_slots, unparsed) = card_from_text_with_invalid(e, &src, &file, &mut out.diags);
    let broken = out.diags.len() > before || !layout::is_instance_name(&id);
    out.instances.push(Instance {
        entity: e.name.clone(),
        id,
        rel: rel.to_string(),
        file,
        line: None,
        offset: None,
        mtime_ms: meta.as_ref().and_then(mtime_ms),
        data,
        invalid_slots,
        broken,
        unparsed,
    });
    out
}

/// Read the text of a `yaml` or `markdown` instance through its declaration. Returns the canonical form
/// and whether the text could not be parsed at all.
pub fn card_from_text(e: &ir::Entity, src: &str, file: &str, diags: &mut Vec<Diagnostic>) -> (CEnt, bool) {
    let (data, _, unparsed) = card_from_text_with_invalid(e, src, file, diags);
    (data, unparsed)
}

/// Like [`card_from_text`], also returning declared slots whose written values were invalid and omitted.
pub fn card_from_text_with_invalid(e: &ir::Entity, src: &str, file: &str, diags: &mut Vec<Diagnostic>) -> (CEnt, Vec<InvalidSlot>, bool) {
    let medium = e.repository.as_ref().map(|r| r.medium.as_str()).unwrap_or("yaml");
    let mut pre_invalid = Vec::new();
    let raw = if medium == "markdown" { markdown_raw(e, src, file, diags, &mut pre_invalid) } else { yaml_raw(src, 0, file, diags) };
    match raw {
        Some(raw) => {
            let mut it = Interp::new(file);
            let data = it.entity(e, &raw, At { line: 1, col: 1 });
            diags.extend(it.diags);
            for slot in pre_invalid {
                if !it.invalid_slots.contains(&slot) {
                    it.invalid_slots.push(slot);
                }
            }
            (data, it.invalid_slots, false)
        }
        None => (CEnt::default(), vec![], true),
    }
}

fn yaml_raw(src: &str, line_offset: u32, file: &str, diags: &mut Vec<Diagnostic>) -> Option<Raw> {
    match yaml::parse(src, line_offset) {
        Ok(node) => Some(Raw::from(node)),
        Err(e) => {
            let code = if e.duplicate_key { codes::DUPLICATE_KEY } else { codes::PARSE_ERROR };
            diags.push(parse_error(file, e.at, code, format!("YAML: {}", e.message)));
            None
        }
    }
}

/// Frontmatter plus `##` body sections as one raw map (`spec/02` 3.2, 4.1).
fn markdown_raw(e: &ir::Entity, src: &str, file: &str, diags: &mut Vec<Diagnostic>, invalid: &mut Vec<InvalidSlot>) -> Option<Raw> {
    let split = match markdown::split(src) {
        Ok(s) => s,
        Err((line, msg)) => {
            diags.push(parse_error(file, At { line, col: 1 }, codes::PARSE_ERROR, msg));
            return None;
        }
    };
    let mut entries = match split.frontmatter {
        Some(fm) => match yaml_raw(fm, split.frontmatter_line, file, diags)? {
            Raw::Map { entries, .. } => entries,
            Raw::Null(_) => vec![],
            other => {
                diags.push(parse_error(file, other.at(), codes::TYPE_MISMATCH, "the frontmatter is a map of fields"));
                return None;
            }
        },
        None => vec![],
    };
    let body: Vec<String> = e.repository.as_ref().map(|r| r.body.clone()).unwrap_or_default();
    for (k, at, _) in &entries {
        if body.contains(k) {
            diags.push(parse_error(
                file,
                *at,
                codes::MARKDOWN_STRUCTURE,
                format!("`{k}` is a body field: write it as a `## {k}` section, not in the frontmatter"),
            ));
            invalid.push(InvalidSlot { child_path: String::new(), field_path: k.clone() });
        }
    }
    entries.retain(|(k, _, _)| !body.contains(k));
    let (sections, errors) = markdown::sections(split.body, split.body_line);
    for err in errors {
        diags.push(parse_error(file, At { line: err.line, col: 1 }, codes::MARKDOWN_STRUCTURE, err.message));
    }
    let mut seen: Vec<String> = Vec::new();
    for s in sections {
        let at = At { line: s.line, col: 1 };
        if !body.contains(&s.key) {
            let declared = if body.is_empty() { "none".to_string() } else { body.join(", ") };
            diags.push(parse_error(
                file,
                at,
                codes::MARKDOWN_STRUCTURE,
                format!("`## {}` is not a body section of {} (body: {declared})", s.key, e.name),
            ));
            if e.fields.iter().any(|f| f.key == s.key) {
                invalid.push(InvalidSlot { child_path: String::new(), field_path: s.key.clone() });
            }
            continue;
        }
        if seen.contains(&s.key) {
            diags.push(parse_error(file, at, codes::MARKDOWN_STRUCTURE, format!("`## {}` appears twice", s.key)));
            invalid.push(InvalidSlot { child_path: String::new(), field_path: s.key.clone() });
            continue;
        }
        seen.push(s.key.clone());
        let text_at = At { line: s.line + 1, col: 1 };
        entries.push((s.key, at, Raw::Str { text: s.text, plain: false, at: text_at }));
    }
    Some(Raw::Map { entries, at: At { line: 1, col: 1 } })
}

/// Read a whole `jsonl` file: one instance per line (`spec/02` 3.3).
pub fn read_jsonl(m: &Model, e: &ir::Entity, rel: &str) -> Read {
    let file = rel.to_string();
    let mut out = Read::default();
    if let Some(link) = crate::layout::closed::symlink_along(&m.root, rel) {
        out.diags.push(Diagnostic::error(
            codes::UNDECLARED_ENTRY,
            link.clone(),
            1,
            None,
            format!("`{link}` is a symbolic link: adm does not follow links in closed places"),
        ));
        out.unread_lines.push(1);
        return out;
    }
    let src = match std::fs::read(m.root.join(rel)) {
        Ok(b) => b,
        Err(err) if crate::layout::absent(&err) => return out, // no file: no instances
        Err(err) => {
            out.diags.push(parse_error(&file, At { line: 1, col: 1 }, codes::PARSE_ERROR, format!("cannot read the file: {err}")));
            out.unread_lines.push(1);
            return out;
        }
    };
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut offset = 0u64;
    for (i, raw_line) in src.split_inclusive(|b| *b == b'\n').enumerate() {
        let line_no = i as u32 + 1;
        let len = raw_line.len() as u64;
        let start = offset;
        offset += len;
        // A leading byte order mark is read past (`spec/02` 3) and excluded from the stored span.
        let bom = if i == 0 && raw_line.starts_with("\u{feff}".as_bytes()) { 3u64 } else { 0u64 };
        let raw_line = &raw_line[bom as usize..];
        let line_start = start + bom;
        let line_len = len - bom;
        let line = match std::str::from_utf8(raw_line) {
            Ok(l) => l.trim_end_matches(['\n', '\r']),
            Err(err) => {
                let ok = std::str::from_utf8(&raw_line[..err.valid_up_to()]).unwrap_or_default();
                let at = At { line: line_no, col: ok.chars().count() as u32 + 1 };
                out.diags.push(parse_error(&file, at, codes::PARSE_ERROR, "the line is not UTF-8"));
                out.unread_lines.push(line_no);
                continue;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        match jsonl_line(e, line, line_no, &file, &mut out.diags, &mut seen) {
            Some(inst) => out.instances.push(Instance { rel: rel.to_string(), offset: Some((line_start, line_len)), ..inst }),
            None => out.unread_lines.push(line_no),
        }
    }
    out
}

/// Read one `jsonl` line into an instance (used for whole files and for O(1) reads).
pub fn jsonl_line(
    e: &ir::Entity,
    line: &str,
    line_no: u32,
    file: &str,
    diags: &mut Vec<Diagnostic>,
    seen: &mut BTreeMap<String, u32>,
) -> Option<Instance> {
    let start = diags.len();
    let raw = match json::parse(line, line_no) {
        Ok(r) => r,
        Err(err) => {
            let code = if err.duplicate_key { codes::DUPLICATE_KEY } else { codes::PARSE_ERROR };
            diags.push(parse_error(file, err.at, code, format!("JSON: {}", err.message)));
            return None;
        }
    };
    let Raw::Map { mut entries, at } = raw else {
        diags.push(parse_error(file, At { line: line_no, col: 1 }, codes::PARSE_ERROR, "a jsonl line holds one JSON object"));
        return None;
    };
    let id = match entries.iter().position(|(k, _, _)| k == "id") {
        None => {
            diags.push(parse_error(file, at, codes::ID_INVALID, "the line has no \"id\""));
            return None;
        }
        Some(pos) => {
            let (_, iat, v) = entries.remove(pos);
            match v {
                Raw::Str { text, .. } if layout::is_instance_name(&text) => text,
                Raw::Str { text, .. } => {
                    diags.push(parse_error(
                        file,
                        iat,
                        codes::ID_INVALID,
                        format!("`{text}` is not a valid instance name: use lowercase letters, digits and `-` between them"),
                    ));
                    text
                }
                other => {
                    diags.push(parse_error(file, other.at(), codes::ID_INVALID, "\"id\" is a JSON string"));
                    return None;
                }
            }
        }
    };
    if let Some(prev) = seen.get(&id) {
        diags.push(parse_error(file, at, codes::ID_DUPLICATE, format!("id `{id}` is already used on line {prev}")));
        return None;
    }
    seen.insert(id.clone(), line_no);
    let mut it = Interp::new(file);
    let data = it.entity(e, &Raw::Map { entries, at }, at);
    diags.extend(it.diags);
    Some(Instance {
        entity: e.name.clone(),
        id,
        rel: String::new(),
        file: file.to_string(),
        line: Some(line_no),
        offset: None,
        mtime_ms: None,
        data,
        invalid_slots: it.invalid_slots,
        broken: diags.len() > start,
        unparsed: false,
    })
}

/// Result of scanning a `yaml`·`markdown` instance folder: readable files and unreadable places.
#[derive(Debug, Default)]
pub struct CardScan {
    pub files: Vec<String>,
    /// `(path, reason)` pairs for folders, symlinked places, or symlinked/unreadable entries that could not be read.
    pub unreadable: Vec<(String, String)>,
}

/// Scan a `yaml`·`markdown` place, reporting both readable instance files and any unreadable/refused places (`D117`, `D118`).
pub fn scan_cards(m: &Model, place: &str, ext: &str) -> CardScan {
    let mut out = CardScan::default();
    if let Some(link) = crate::layout::closed::symlink_along(&m.root, place) {
        out.unreadable.push((link, "a symbolic link: adm does not follow links in closed places".into()));
        return out;
    }
    let rd = match std::fs::read_dir(m.root.join(place)) {
        Ok(rd) => rd,
        Err(e) if crate::layout::absent(&e) => return out,
        Err(e) => {
            out.unreadable.push((place.to_string(), format!("cannot read the folder: {e}")));
            return out;
        }
    };
    let suffix = format!(".{ext}");
    let is_card_name = |n: &str| n.strip_suffix(&suffix).is_some_and(|stem| !stem.is_empty() && !stem.starts_with('.'));
    for entry in rd {
        let d = match entry {
            Ok(d) => d,
            Err(e) => {
                out.unreadable.push((place.to_string(), format!("cannot read the folder: {e}")));
                continue;
            }
        };
        let raw_name = d.file_name();
        let name = raw_name.to_string_lossy();
        if crate::layout::closed::is_meta(&name) {
            continue;
        }
        let ft = match d.file_type().or_else(|_| std::fs::symlink_metadata(d.path()).map(|md| md.file_type())) {
            Ok(ft) => ft,
            Err(e) => {
                out.unreadable.push((format!("{place}/{name}"), format!("cannot read entry: {e}")));
                continue;
            }
        };
        if ft.is_symlink() {
            if is_card_name(&name) {
                out.unreadable.push((format!("{place}/{name}"), "a symbolic link: adm does not follow links in closed places".into()));
            }
            continue;
        }
        if ft.is_file()
            && let Some(s) = raw_name.to_str()
            && is_card_name(s)
        {
            out.files.push(format!("{place}/{s}"));
        }
    }
    out.files.sort();
    out.unreadable.sort();
    out.unreadable.dedup();
    out
}

/// Instance file names in a `yaml`·`markdown` place, sorted.
pub fn card_files(m: &Model, place: &str, ext: &str) -> Vec<String> {
    scan_cards(m, place, ext).files
}

/// Read every instance of a root Entity with a file medium.
pub fn read_entity(m: &Model, e: &ir::Entity) -> Read {
    let Some(r) = &e.repository else { return Read::default() };
    let Some(place) = &r.resolved_path else { return Read::default() };
    match r.medium.as_str() {
        "jsonl" => read_jsonl(m, e, place),
        medium => {
            let mut out = Read::default();
            for rel in card_files(m, place, extension(medium)) {
                let r = read_card(m, e, &rel);
                out.instances.extend(r.instances);
                out.diags.extend(r.diags);
            }
            out
        }
    }
}

/// Find one instance by id, with the format problems of its file or line.
pub fn find(m: &Model, e: &ir::Entity, id: &str) -> Option<Read> {
    let r = e.repository.as_ref()?;
    let place = r.resolved_path.as_ref()?;
    match r.medium.as_str() {
        "jsonl" => {
            let all = read_jsonl(m, e, place);
            let inst = all.instances.into_iter().find(|i| i.id == id)?;
            let line = inst.line;
            let diags = all.diags.into_iter().filter(|d| Some(d.line) == line).collect();
            Some(Read { instances: vec![inst], diags, unread_lines: vec![] })
        }
        medium => {
            let rel = format!("{place}/{id}.{}", extension(medium));
            if crate::layout::closed::symlink_along(&m.root, &rel).is_some() {
                return None;
            }
            // Not there is "not found"; there but unreadable is read, so the failure is reported (`D117`).
            match std::fs::metadata(m.root.join(&rel)) {
                Err(err) if crate::layout::absent(&err) => None,
                Ok(md) if !md.is_file() => None,
                _ => Some(read_card(m, e, &rel)),
            }
        }
    }
}

pub mod external;
pub mod resolve;

/// Re-read one indexed instance from its file: a whole card, or one `jsonl` line by byte offset
/// (O(1), `spec/03` 1.4).
pub fn read_row(m: &Model, e: &ir::Entity, row: &crate::index::Row) -> Read {
    match (row.offset, row.line) {
        (Some((off, len)), Some(line_no)) => {
            use std::io::{Read as _, Seek, SeekFrom};
            let file = row.path.clone();
            let mut buf = vec![0u8; len as usize];
            let mut out = Read::default();
            let read = std::fs::File::open(m.root.join(&row.path))
                .and_then(|mut f| f.seek(SeekFrom::Start(off)).and_then(|_| f.read_exact(&mut buf)));
            let text = match read.map(|_| String::from_utf8(buf)) {
                Ok(Ok(t)) => t,
                Ok(Err(_)) => {
                    out.diags.push(parse_error(&file, At { line: line_no, col: 1 }, codes::PARSE_ERROR, "the line is not UTF-8"));
                    out.unread_lines.push(line_no);
                    return out;
                }
                Err(err) => {
                    let msg = format!("cannot read the line: {err}");
                    out.diags.push(parse_error(&file, At { line: line_no, col: 1 }, codes::PARSE_ERROR, msg));
                    out.unread_lines.push(line_no);
                    return out;
                }
            };
            let mut seen = BTreeMap::new();
            let trimmed = text.trim_end_matches(['\n', '\r']);
            let line = if line_no == 1 { trimmed.strip_prefix('\u{feff}').unwrap_or(trimmed) } else { trimmed };
            match jsonl_line(e, line, line_no, &file, &mut out.diags, &mut seen) {
                Some(i) => out.instances.push(Instance { rel: row.path.clone(), offset: Some((off, len)), ..i }),
                None => out.unread_lines.push(line_no),
            }
            out
        }
        _ => read_card(m, e, &row.path),
    }
}
