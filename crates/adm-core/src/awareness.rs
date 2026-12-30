//! `.admaware`: pure awareness list outside the model declaration (`v0.2`).
//!
//! Each non-empty, non-`#` line names one target in another model:
//! `<model-path> <Entity | Entity/id>` (paths with spaces may be quoted).
//! Everything reported from `.admaware` is a `warning` (never fails `adm check` or `adm brief`).

use crate::command::brief::{head, place_text, shown};
use crate::command::{Location, plural};
use crate::diag::{self, Diagnostic, codes};
use crate::index::Index;
use crate::layout::{self, Address};
use crate::model::{LoadError, LoadOptions, Model};
use schemars::JsonSchema;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The awareness file at the root of a model (outside `.adm/`).
pub const AWARENESS_FILE: &str = ".admaware";

/// Whether an awareness entry points at a whole root Entity or one root instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AwarenessTargetKind {
    Entity,
    Instance,
}

/// One parsed target token in `.admaware`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TargetSpec {
    Entity(String),
    Instance(Address),
}

impl TargetSpec {
    pub fn parse(token: &str) -> Option<Self> {
        if token.contains('/') {
            Address::parse(token).map(TargetSpec::Instance)
        } else if crate::syntax::is_name(token) {
            Some(TargetSpec::Entity(token.to_string()))
        } else {
            None
        }
    }

    pub fn as_string(&self) -> String {
        match self {
            TargetSpec::Entity(name) => name.clone(),
            TargetSpec::Instance(addr) => addr.to_string(),
        }
    }
}

/// One target listed under a source model in `adm brief`'s `## Awareness` section.
/// Never carries the source model's `policies` or `methods`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AwarenessTarget {
    pub kind: AwarenessTargetKind,
    /// Target as listed: `<Entity>` or `<Entity>/<id>`.
    pub target: String,
    /// Owning root Entity name, when the target resolves to a known root Entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    /// Owning root Entity title, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_title: Option<String>,
    /// Declaration head line as written (`entity Contact (연락처)`), for Entity targets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Summary of the owning Entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Storage medium (`yaml`, `markdown`, `jsonl`, `external`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    /// Instance place as shown in text (for Entity targets with a file medium).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Instance count (for Entity targets with a file medium, when source declarations hold).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// File location (for Instance targets with a file medium).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Why this target could not be read (non-fatal warning in `brief`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// One source model grouped in `adm brief`'s `## Awareness` section.
/// Never carries the source model's model-wide `policies`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AwarenessModel {
    /// Resolved absolute root path of the source model.
    pub root: String,
    /// First path as written in `.admaware`.
    pub configured_path: String,
    /// Display root path (`~` shortened), for text output only.
    #[serde(skip)]
    pub root_shown: String,
    /// Source `model` head line as written (`model home (Home)`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Number of declaration errors in the source model (`0` when clean or unreadable).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub declaration_errors: usize,
    /// Why the source model itself could not be read or has declaration errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
    /// Listed targets in this source model.
    pub targets: Vec<AwarenessTarget>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Result of reading and evaluating `<own_root>/.admaware` for both `brief` and `check`.
#[derive(Debug, Clone, Default)]
pub struct EvaluatedAwareness {
    /// All `.admaware` diagnostics (always `Severity::Warning`).
    pub diagnostics: Vec<Diagnostic>,
    /// Grouped source models for `brief` `## Awareness`.
    pub models: Vec<AwarenessModel>,
    /// Present when `.admaware` itself exists but cannot be read or decoded as UTF-8.
    pub file_error: Option<String>,
    /// Diagnostics not already rendered inline in `models` or `file_error` (syntax lines, duplicates, self-refs).
    pub hidden_warnings: usize,
}

#[derive(Debug, Clone)]
struct ParsedLine {
    raw_path: String,
    raw_target: String,
    target_col: u32,
}

/// Parse one line of `.admaware`. Returns `Ok(None)` for blank or `#` comment lines.
fn parse_line(line: &str) -> Result<Option<ParsedLine>, (u32, String)> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let len = chars.len();
    let mut i = 0usize;
    let skip_ws = |idx: &mut usize| {
        while *idx < len && matches!(chars[*idx].1, ' ' | '\t') {
            *idx += 1;
        }
    };
    skip_ws(&mut i);
    if i >= len || chars[i].1 == '#' {
        return Ok(None);
    }
    let path_start_col = (i + 1) as u32;
    let raw_path = if matches!(chars[i].1, '"' | '\'') {
        let quote = chars[i].1;
        i += 1;
        let mut buf = String::new();
        let mut closed = false;
        while i < len {
            let c = chars[i].1;
            if quote == '"' && c == '\\' && i + 1 < len && matches!(chars[i + 1].1, '"' | '\\') {
                buf.push(chars[i + 1].1);
                i += 2;
                continue;
            }
            if c == quote {
                i += 1;
                closed = true;
                break;
            }
            buf.push(c);
            i += 1;
        }
        if !closed {
            return Err((path_start_col, "unclosed quote in model path".into()));
        }
        if buf.is_empty() {
            return Err((path_start_col, "model path cannot be empty".into()));
        }
        if i < len && !matches!(chars[i].1, ' ' | '\t') {
            return Err(((i + 1) as u32, "expected space after quoted model path".into()));
        }
        buf
    } else {
        let start_byte = chars[i].0;
        while i < len && !matches!(chars[i].1, ' ' | '\t') {
            i += 1;
        }
        let end_byte = if i < len { chars[i].0 } else { line.len() };
        line[start_byte..end_byte].to_string()
    };

    skip_ws(&mut i);
    if i >= len {
        return Err(((i + 1) as u32, "missing target: expected `<model-path> <Entity | Entity/id>`".into()));
    }

    let target_col = (i + 1) as u32;
    let target_start_byte = chars[i].0;
    while i < len && !matches!(chars[i].1, ' ' | '\t') {
        i += 1;
    }
    let target_end_byte = if i < len { chars[i].0 } else { line.len() };
    let raw_target = line[target_start_byte..target_end_byte].to_string();

    skip_ws(&mut i);
    if i < len {
        return Err(((i + 1) as u32, "unexpected extra text: expected `<model-path> <Entity | Entity/id>`".into()));
    }

    Ok(Some(ParsedLine { raw_path, raw_target, target_col }))
}

struct TargetEntry {
    line: u32,
    spec: TargetSpec,
}

struct ModelGroup {
    first_line: u32,
    first_raw_path: String,
    resolved_root: PathBuf,
    targets: Vec<TargetEntry>,
}

fn missing_entity_reason(model: &Model, name: &str) -> String {
    if model.services().any(|s| s.name == name) {
        format!("`{name}` is a Service, not a root Entity")
    } else if !model.roots_containing(name).is_empty() {
        format!("`{name}` is a child Entity, not a root Entity")
    } else {
        format!("no root Entity `{name}`")
    }
}

/// Read and evaluate `<own_root>/.admaware`.
pub fn evaluate(own_root: &Path, opts: &LoadOptions) -> EvaluatedAwareness {
    let mut out = EvaluatedAwareness::default();
    let file = own_root.join(AWARENESS_FILE);
    match std::fs::symlink_metadata(&file) {
        Ok(_) => {}
        Err(e) if layout::absent(&e) => return out,
        Err(e) => {
            let msg = format!("cannot read {AWARENESS_FILE}: {e}");
            out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_SYNTAX, AWARENESS_FILE, 1, None, msg.clone()));
            out.file_error = Some(msg);
            return out;
        }
    }
    match std::fs::metadata(&file) {
        Ok(md) if md.is_file() => {}
        Ok(_) => {
            let msg = format!("{AWARENESS_FILE} is not a file");
            out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_SYNTAX, AWARENESS_FILE, 1, None, msg.clone()));
            out.file_error = Some(msg);
            return out;
        }
        Err(e) => {
            let msg = format!("cannot read {AWARENESS_FILE}: {e}");
            out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_SYNTAX, AWARENESS_FILE, 1, None, msg.clone()));
            out.file_error = Some(msg);
            return out;
        }
    }
    let bytes = match std::fs::read(&file) {
        Ok(b) => b,
        Err(e) => {
            let msg = format!("cannot read {AWARENESS_FILE}: {e}");
            out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_SYNTAX, AWARENESS_FILE, 1, None, msg.clone()));
            out.file_error = Some(msg);
            return out;
        }
    };
    let text = match crate::media::decode(bytes) {
        Ok(t) => t,
        Err((at, msg)) => {
            out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_SYNTAX, AWARENESS_FILE, at.line, Some(at.col), msg.clone()));
            out.file_error = Some(format!("{AWARENESS_FILE}: {msg}"));
            return out;
        }
    };

    let own_canon = std::fs::canonicalize(own_root).unwrap_or_else(|_| own_root.to_path_buf());
    let mut groups: Vec<ModelGroup> = Vec::new();
    let mut group_idx: HashMap<PathBuf, usize> = HashMap::new();
    let mut seen_targets: HashMap<(PathBuf, TargetSpec), u32> = HashMap::new();

    for (idx, line) in text.split('\n').enumerate() {
        let line_no = (idx + 1) as u32;
        let parsed = match parse_line(line) {
            Ok(Some(p)) => p,
            Ok(None) => continue,
            Err((col, msg)) => {
                out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_SYNTAX, AWARENESS_FILE, line_no, Some(col), msg));
                out.hidden_warnings += 1;
                continue;
            }
        };
        let Some(spec) = TargetSpec::parse(&parsed.raw_target) else {
            out.diagnostics.push(Diagnostic::warning(
                codes::AWARENESS_SYNTAX,
                AWARENESS_FILE,
                line_no,
                Some(parsed.target_col),
                format!("`{}` is not a valid target `<Entity>` or `<Entity>/<id>`", parsed.raw_target),
            ));
            out.hidden_warnings += 1;
            continue;
        };
        let expanded = layout::expand_home(&parsed.raw_path, opts.home.as_deref());
        let abs = if expanded.is_absolute() { expanded } else { own_root.join(expanded) };
        let resolved = layout::clean(&abs);
        let canon_key = std::fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());

        if resolved == own_root || canon_key == own_canon {
            out.diagnostics.push(Diagnostic::warning(
                codes::AWARENESS_TARGET_INVALID,
                AWARENESS_FILE,
                line_no,
                None,
                "cannot list the current model itself in .admaware",
            ));
            out.hidden_warnings += 1;
            continue;
        }

        let target_key = (canon_key.clone(), spec.clone());
        if let Some(&first_line) = seen_targets.get(&target_key) {
            out.diagnostics.push(Diagnostic::warning(
                codes::AWARENESS_DUPLICATE,
                AWARENESS_FILE,
                line_no,
                None,
                format!(
                    "duplicate awareness target `{}` for {} (first listed on line {first_line})",
                    spec.as_string(),
                    shown(&resolved, opts.home.as_deref())
                ),
            ));
            out.hidden_warnings += 1;
            continue;
        }
        seen_targets.insert(target_key, line_no);

        let g_idx = *group_idx.entry(canon_key).or_insert_with(|| {
            let next = groups.len();
            groups.push(ModelGroup {
                first_line: line_no,
                first_raw_path: parsed.raw_path.clone(),
                resolved_root: resolved.clone(),
                targets: Vec::new(),
            });
            next
        });
        groups[g_idx].targets.push(TargetEntry { line: line_no, spec });
    }

    for group in groups {
        let root_str = group.resolved_root.to_string_lossy().into_owned();
        let root_shown = shown(&group.resolved_root, opts.home.as_deref());
        let source_model = match Model::load(&group.resolved_root, opts) {
            Ok(m) => m,
            Err(e) => {
                let reason = match e {
                    LoadError::NoModel(_) => format!("no model root at {root_shown}"),
                    LoadError::Undeclared(_) => format!("no model declared yet in {root_shown}"),
                    LoadError::Syntax(d) => format!("{root_shown}: syntax error in {}: {}", d.location(), d.message),
                    LoadError::Io { message, .. } => format!("cannot read {root_shown}: {message}"),
                };
                out.diagnostics.push(Diagnostic::warning(
                    codes::AWARENESS_MODEL_INVALID,
                    AWARENESS_FILE,
                    group.first_line,
                    None,
                    reason.clone(),
                ));
                out.models.push(AwarenessModel {
                    root: root_str,
                    configured_path: group.first_raw_path,
                    root_shown,
                    model_source: None,
                    name: None,
                    title: None,
                    summary: None,
                    declaration_errors: 0,
                    warning: Some(reason),
                    targets: vec![],
                });
                continue;
            }
        };

        let decl_errors = source_model.error_count();
        let model_warning = if decl_errors > 0 {
            let msg = format!("{root_shown} has {}", plural(decl_errors, "declaration error", "declaration errors"));
            out.diagnostics.push(Diagnostic::warning(codes::AWARENESS_MODEL_INVALID, AWARENESS_FILE, group.first_line, None, msg));
            Some(format!("source model has {}", plural(decl_errors, "declaration error", "declaration errors")))
        } else {
            None
        };

        let needs_index = decl_errors == 0
            && group.targets.iter().any(|t| {
                let name = match &t.spec {
                    TargetSpec::Entity(e) => e.as_str(),
                    TargetSpec::Instance(a) => a.entity.as_str(),
                };
                source_model.entity(name).is_some_and(|e| e.repository.as_ref().is_some_and(|r| r.medium != "external"))
            });
        let (index, index_err) = if needs_index {
            match Index::open(&source_model) {
                Ok(ix) => (Some(ix), None),
                Err(e) => {
                    let msg = format!("instance data cannot be read: {e}");
                    out.diagnostics.push(Diagnostic::warning(
                        codes::AWARENESS_MODEL_INVALID,
                        AWARENESS_FILE,
                        group.first_line,
                        None,
                        format!("{root_shown}: {msg}"),
                    ));
                    (None, Some(msg))
                }
            }
        } else {
            (None, None)
        };

        let mut targets = Vec::with_capacity(group.targets.len());
        for entry in group.targets {
            match entry.spec {
                TargetSpec::Entity(name) => {
                    let Some(entity) = source_model.entity(&name) else {
                        let reason = missing_entity_reason(&source_model, &name);
                        out.diagnostics.push(Diagnostic::warning(
                            codes::AWARENESS_TARGET_INVALID,
                            AWARENESS_FILE,
                            entry.line,
                            None,
                            format!("{root_shown}: {reason}"),
                        ));
                        targets.push(AwarenessTarget {
                            kind: AwarenessTargetKind::Entity,
                            target: name,
                            entity: None,
                            entity_title: None,
                            source: None,
                            summary: None,
                            medium: None,
                            place: None,
                            count: None,
                            location: None,
                            warning: Some(reason),
                        });
                        continue;
                    };
                    let medium = entity.repository.as_ref().map(|r| r.medium.clone());
                    let is_file = medium.as_deref().is_some_and(|m| m != "external");
                    let (count, target_warning) = if is_file {
                        match index.as_ref().map(|ix| ix.count(&entity.name)) {
                            Some(Ok(c)) => (Some(c), None),
                            Some(Err(e)) => {
                                let reason = format!("instance data cannot be read: {e}");
                                out.diagnostics.push(Diagnostic::warning(
                                    codes::AWARENESS_TARGET_INVALID,
                                    AWARENESS_FILE,
                                    entry.line,
                                    None,
                                    format!("{root_shown}: {reason}"),
                                ));
                                (None, Some(reason))
                            }
                            None => (None, None),
                        }
                    } else {
                        (None, None)
                    };
                    targets.push(AwarenessTarget {
                        kind: AwarenessTargetKind::Entity,
                        target: entity.name.clone(),
                        entity: Some(entity.name.clone()),
                        entity_title: Some(entity.title.clone()),
                        source: Some(head(&source_model, entity.span.start_line)),
                        summary: Some(entity.summary.clone()),
                        medium,
                        place: if is_file { place_text(entity) } else { None },
                        count,
                        location: None,
                        warning: target_warning,
                    });
                }
                TargetSpec::Instance(addr) => {
                    let Some(entity) = source_model.entity(&addr.entity) else {
                        let reason = missing_entity_reason(&source_model, &addr.entity);
                        out.diagnostics.push(Diagnostic::warning(
                            codes::AWARENESS_TARGET_INVALID,
                            AWARENESS_FILE,
                            entry.line,
                            None,
                            format!("{root_shown}: {reason}"),
                        ));
                        targets.push(AwarenessTarget {
                            kind: AwarenessTargetKind::Instance,
                            target: addr.to_string(),
                            entity: None,
                            entity_title: None,
                            source: None,
                            summary: None,
                            medium: None,
                            place: None,
                            count: None,
                            location: None,
                            warning: Some(reason),
                        });
                        continue;
                    };
                    let medium = entity.repository.as_ref().map(|r| r.medium.clone());
                    let is_external = medium.as_deref() == Some("external");
                    if decl_errors > 0 {
                        targets.push(AwarenessTarget {
                            kind: AwarenessTargetKind::Instance,
                            target: addr.to_string(),
                            entity: Some(entity.name.clone()),
                            entity_title: Some(entity.title.clone()),
                            source: None,
                            summary: Some(entity.summary.clone()),
                            medium,
                            place: None,
                            count: None,
                            location: None,
                            warning: Some("source model has declaration errors".into()),
                        });
                        continue;
                    }
                    if is_external {
                        targets.push(AwarenessTarget {
                            kind: AwarenessTargetKind::Instance,
                            target: addr.to_string(),
                            entity: Some(entity.name.clone()),
                            entity_title: Some(entity.title.clone()),
                            source: None,
                            summary: Some(entity.summary.clone()),
                            medium,
                            place: None,
                            count: None,
                            location: None,
                            warning: None,
                        });
                        continue;
                    }
                    if let Some(err) = &index_err {
                        targets.push(AwarenessTarget {
                            kind: AwarenessTargetKind::Instance,
                            target: addr.to_string(),
                            entity: Some(entity.name.clone()),
                            entity_title: Some(entity.title.clone()),
                            source: None,
                            summary: Some(entity.summary.clone()),
                            medium,
                            place: None,
                            count: None,
                            location: None,
                            warning: Some(err.clone()),
                        });
                        continue;
                    }
                    let found = index.as_ref().map(|ix| ix.get(&addr.entity, &addr.id)).transpose();
                    match found {
                        Ok(Some(Some(row))) => {
                            targets.push(AwarenessTarget {
                                kind: AwarenessTargetKind::Instance,
                                target: addr.to_string(),
                                entity: Some(entity.name.clone()),
                                entity_title: Some(entity.title.clone()),
                                source: None,
                                summary: Some(entity.summary.clone()),
                                medium,
                                place: None,
                                count: None,
                                location: Some(row.place()),
                                warning: None,
                            });
                        }
                        Ok(_) => {
                            let reason = format!("instance `{addr}` not found");
                            out.diagnostics.push(Diagnostic::warning(
                                codes::AWARENESS_TARGET_INVALID,
                                AWARENESS_FILE,
                                entry.line,
                                None,
                                format!("{root_shown}: {reason}"),
                            ));
                            targets.push(AwarenessTarget {
                                kind: AwarenessTargetKind::Instance,
                                target: addr.to_string(),
                                entity: Some(entity.name.clone()),
                                entity_title: Some(entity.title.clone()),
                                source: None,
                                summary: Some(entity.summary.clone()),
                                medium,
                                place: None,
                                count: None,
                                location: None,
                                warning: Some(reason),
                            });
                        }
                        Err(e) => {
                            let reason = format!("instance data cannot be read: {e}");
                            out.diagnostics.push(Diagnostic::warning(
                                codes::AWARENESS_TARGET_INVALID,
                                AWARENESS_FILE,
                                entry.line,
                                None,
                                format!("{root_shown}: {reason}"),
                            ));
                            targets.push(AwarenessTarget {
                                kind: AwarenessTargetKind::Instance,
                                target: addr.to_string(),
                                entity: Some(entity.name.clone()),
                                entity_title: Some(entity.title.clone()),
                                source: None,
                                summary: Some(entity.summary.clone()),
                                medium,
                                place: None,
                                count: None,
                                location: None,
                                warning: Some(reason),
                            });
                        }
                    }
                }
            }
        }

        out.models.push(AwarenessModel {
            root: root_str,
            configured_path: group.first_raw_path,
            root_shown,
            model_source: Some(head(&source_model, source_model.ir.model.span.start_line)),
            name: Some(source_model.ir.model.name.clone()),
            title: Some(source_model.ir.model.title.clone()),
            summary: Some(source_model.ir.model.summary.clone()),
            declaration_errors: decl_errors,
            warning: model_warning.or(index_err),
            targets,
        });
    }

    diag::sort(&mut out.diagnostics);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lines_handles_comments_quotes_and_errors() {
        assert!(parse_line("").expect("empty").is_none());
        assert!(parse_line("   \t  ").expect("ws").is_none());
        assert!(parse_line("  # comment").expect("comment").is_none());

        let p = parse_line("../home Contact").expect("ok").expect("entry");
        assert_eq!(p.raw_path, "../home");
        assert_eq!(p.raw_target, "Contact");

        let p = parse_line("\"../my home\" Contact/kim").expect("ok").expect("entry");
        assert_eq!(p.raw_path, "../my home");
        assert_eq!(p.raw_target, "Contact/kim");

        let p = parse_line("'../my home' Issue/org/repo#42").expect("ok").expect("entry");
        assert_eq!(p.raw_path, "../my home");
        assert_eq!(p.raw_target, "Issue/org/repo#42");

        let p = parse_line("\"../a\\\"b\" Contact").expect("ok").expect("entry");
        assert_eq!(p.raw_path, "../a\"b");

        assert!(parse_line("../home").is_err());
        assert!(parse_line("../home Contact extra").is_err());
        assert!(parse_line("\"../unclosed Contact").is_err());
        assert!(parse_line("\"\" Contact").is_err());
        assert!(parse_line("\"../a\"b Contact").is_err());
    }

    #[test]
    fn target_spec_parses_entity_and_instance() {
        assert_eq!(TargetSpec::parse("Contact"), Some(TargetSpec::Entity("Contact".into())));
        assert_eq!(TargetSpec::parse("Contact/kim"), Some(TargetSpec::Instance(Address { entity: "Contact".into(), id: "kim".into() })));
        assert_eq!(TargetSpec::parse("home.Contact"), None);
        assert_eq!(TargetSpec::parse("Contact/"), None);
        assert_eq!(TargetSpec::parse("@bad"), None);
    }

    #[test]
    fn evaluate_expands_home_and_handles_unreadable_admaware() {
        let dir = std::env::temp_dir().join(format!("adm-aware-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let fake_home = dir.join("home_dir");
        let app = fake_home.join("app");
        let shared = fake_home.join("shared");
        std::fs::create_dir_all(app.join(".adm")).expect("app dir");
        std::fs::create_dir_all(shared.join(".adm")).expect("shared dir");
        std::fs::write(
            shared.join(".adm/model.adm"),
            "model shared (공유) {\n  summary 공유 모델.\n}\n\nentity Item (항목) {\n  summary 항목.\n  identity 한 건.\n  repository yaml\n  name (이름) text\n}\n",
        )
        .expect("write model");
        std::fs::write(app.join(AWARENESS_FILE), "~/shared Item\n").expect("write admaware");

        let opts = LoadOptions { home: Some(fake_home.clone()), path: None, cache_dir: None };
        let ev = evaluate(&app, &opts);
        assert!(ev.diagnostics.is_empty(), "{:?}", ev.diagnostics);
        assert_eq!(ev.models.len(), 1);
        assert_eq!(ev.models[0].root_shown, "~/shared");
        assert_eq!(ev.models[0].targets.len(), 1);
        assert_eq!(ev.models[0].targets[0].count, Some(0));

        // `.admaware` as a directory produces an `awareness-syntax` warning and `file_error`.
        std::fs::remove_file(app.join(AWARENESS_FILE)).expect("rm file");
        std::fs::create_dir(app.join(AWARENESS_FILE)).expect("mkdir");
        let ev_dir = evaluate(&app, &opts);
        assert_eq!(ev_dir.diagnostics.len(), 1);
        assert_eq!(ev_dir.diagnostics[0].code, codes::AWARENESS_SYNTAX);
        assert!(ev_dir.file_error.is_some());

        // Non-UTF-8 `.admaware` produces an `awareness-syntax` warning and `file_error`.
        std::fs::remove_dir(app.join(AWARENESS_FILE)).expect("rmdir");
        std::fs::write(app.join(AWARENESS_FILE), [0xff, 0xfe]).expect("write bin");
        let ev_bin = evaluate(&app, &opts);
        assert_eq!(ev_bin.diagnostics.len(), 1);
        assert_eq!(ev_bin.diagnostics[0].code, codes::AWARENESS_SYNTAX);
        assert!(ev_bin.file_error.is_some());

        // Dangling symlink `.admaware` produces an `awareness-syntax` warning rather than silent absence.
        #[cfg(unix)]
        {
            std::fs::remove_file(app.join(AWARENESS_FILE)).expect("rm bin");
            std::os::unix::fs::symlink(dir.join("nowhere"), app.join(AWARENESS_FILE)).expect("symlink");
            let ev_link = evaluate(&app, &opts);
            assert_eq!(ev_link.diagnostics.len(), 1);
            assert_eq!(ev_link.diagnostics[0].code, codes::AWARENESS_SYNTAX);
            assert!(ev_link.file_error.is_some());
            std::fs::remove_file(app.join(AWARENESS_FILE)).expect("rm link");
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn evaluate_covers_bom_crlf_dedup_aliases_self_ref_and_source_errors() {
        let dir = std::env::temp_dir().join(format!("adm-aware-edges-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let app = dir.join("app");
        let shared = dir.join("shared");
        let empty = dir.join("empty");
        let bad_syntax = dir.join("bad_syntax");
        let bad_decl = dir.join("bad_decl");
        for d in [&app, &shared, &empty, &bad_syntax, &bad_decl] {
            std::fs::create_dir_all(d.join(".adm")).expect("mkdir");
        }
        std::fs::write(
            shared.join(".adm/model.adm"),
            "model shared (공유) {\n  summary 공유.\n}\n\nentity Item (항목) {\n  summary 항목.\n  identity 한 건.\n  repository yaml\n  name (이름) text\n}\n",
        )
        .expect("shared");
        std::fs::write(empty.join(".adm/model.adm"), "").expect("empty");
        std::fs::write(bad_syntax.join(".adm/model.adm"), "model broken {\n").expect("syntax");
        std::fs::write(
            bad_decl.join(".adm/model.adm"),
            "model bad (오류) {\n  summary 오류.\n}\n\nentity Ext (외부) {\n  summary 외부.\n  identity 한 건.\n  repository external {\n    id 키.\n    op get (조회) {\n      description 조회.\n    }\n  }\n  broken (깨진 참조) ref Ghost\n}\n",
        )
        .expect("bad_decl");

        // UTF-8 BOM + CRLF + equivalent paths (`../shared` vs `./../shared`) + self-ref via `../app`
        // + undeclared model + syntax-error model + external instance in declaration-error model.
        let body =
            "\u{feff}../shared Item\r\n./../shared Item\r\n../app Item\r\n../empty Item\r\n../bad_syntax Item\r\n../bad_decl Ext/1\r\n";
        std::fs::write(app.join(AWARENESS_FILE), body).expect("write");

        let opts = LoadOptions::default();
        let ev = evaluate(&app, &opts);
        // Only `shared` (deduped), `empty`, `bad_syntax`, `bad_decl` appear; self-ref `../app` is omitted.
        assert_eq!(ev.models.len(), 4);
        assert_eq!(ev.models[0].targets.len(), 1);
        assert!(ev.models[1].warning.as_deref().is_some_and(|w| w.contains("no model declared yet")));
        assert!(ev.models[2].warning.as_deref().is_some_and(|w| w.contains("bad_syntax") && w.contains("syntax error")));
        assert_eq!(ev.models[3].targets[0].warning.as_deref(), Some("source model has declaration errors"));

        let codes: Vec<&str> = ev.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&codes::AWARENESS_DUPLICATE), "{codes:?}");
        assert!(codes.contains(&codes::AWARENESS_TARGET_INVALID), "{codes:?}");
        assert_eq!(codes.iter().filter(|&&c| c == codes::AWARENESS_MODEL_INVALID).count(), 3, "{codes:?}");
        assert!(ev.diagnostics.iter().all(|d| !d.is_error()));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
