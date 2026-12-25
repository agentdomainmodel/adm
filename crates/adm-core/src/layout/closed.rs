//! Layer 2: closed places hold only what the declarations say (`spec/02` 1.3, `spec/03` 4.1).

use super::{is_instance_name, jsonl_attachment_base};
use crate::diag::{Diagnostic, codes};
use crate::model::Model;
use std::collections::BTreeSet;

/// OS and git files that never count (`spec/02` 1.3).
pub fn is_meta(name: &str) -> bool {
    name == ".DS_Store" || name == ".gitkeep" || name.starts_with("._")
}

/// Why an entry can never be part of a closed place, whatever the place (`spec/02` 1.3, `D118`).
fn refusal(name: &std::ffi::OsStr, link: bool) -> Option<&'static str> {
    if link {
        Some("a symbolic link: adm does not follow links in closed places")
    } else if name.to_str().is_none() {
        Some("a name that is not UTF-8")
    } else if name.to_string_lossy().starts_with('.') {
        Some("a hidden name (only OS and git meta files are ignored)")
    } else {
        None
    }
}

struct Entry {
    name: String,
    dir: bool,
    /// Why the entry can never be part of a closed place, whatever the place: a hidden name, a symbolic
    /// link (adm does not follow them), a name that is not UTF-8 (`spec/02` 1.3, `D118`).
    refused: Option<&'static str>,
}

/// The entries of a closed place. A place that is not there has none; one that cannot be read is a
/// diagnostic, not an empty place (`D117`).
fn list(m: &Model, rel: &str, problems: &mut Vec<Diagnostic>) -> Option<Vec<Entry>> {
    let cannot =
        |what: &str, e: std::io::Error| Diagnostic::error(codes::PARSE_ERROR, what, 1, None, format!("cannot read the folder: {e}"));
    let rd = match std::fs::read_dir(m.root.join(rel)) {
        Ok(rd) => rd,
        Err(e) if crate::layout::absent(&e) => return None,
        Err(e) => {
            problems.push(cannot(rel, e));
            return None;
        }
    };
    let mut entries = Vec::new();
    for d in rd {
        match d {
            Ok(d) => entries.push(d),
            Err(e) => problems.push(cannot(rel, e)),
        }
    }
    let mut out: Vec<Entry> = entries
        .into_iter()
        .filter_map(|d| {
            let raw = d.file_name();
            let name = raw.to_string_lossy().into_owned();
            if is_meta(&name) {
                return None;
            }
            let ft = d.file_type().or_else(|_| std::fs::symlink_metadata(d.path()).map(|md| md.file_type()));
            let ft = match ft {
                Ok(t) => Some(t),
                Err(e) => {
                    problems.push(cannot(&format!("{rel}/{name}"), e));
                    return None;
                }
            };
            let link = ft.is_some_and(|t| t.is_symlink());
            let dir = ft.is_some_and(|t| t.is_dir());
            let refused = refusal(&raw, link);
            Some(Entry { name, dir, refused })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Some(out)
}

/// First symlink component along `rel` inside `root`, if any (`spec/02` 1.3, `D118`).
pub fn symlink_along(root: &std::path::Path, rel: &str) -> Option<String> {
    let mut cur = std::path::PathBuf::new();
    let mut cur_rel = String::new();
    for part in rel.split('/').filter(|p| !p.is_empty()) {
        cur.push(part);
        if !cur_rel.is_empty() {
            cur_rel.push('/');
        }
        cur_rel.push_str(part);
        if std::fs::symlink_metadata(root.join(&cur)).is_ok_and(|md| md.file_type().is_symlink()) {
            return Some(cur_rel);
        }
    }
    None
}

/// Leftover `.adm/import-*` staging folders from interrupted `adm import` runs, sorted.
pub fn stale_imports(root: &std::path::Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(root.join(".adm")) else { return vec![] };
    let mut out: Vec<String> = rd
        .flatten()
        .filter_map(|d| {
            let name = d.file_name().to_str()?.to_string();
            if !name.starts_with("import-") {
                return None;
            }
            let ft = d.file_type().or_else(|_| std::fs::symlink_metadata(d.path()).map(|md| md.file_type())).ok()?;
            ft.is_dir().then(|| format!(".adm/{name}"))
        })
        .collect();
    out.sort();
    out
}

/// Check `adm_instances/`, `yaml`·`markdown` places and `jsonl` attachment folders.
/// `jsonl_ids(entity)` gives the ids found in that Entity's `jsonl` file.
pub fn check(m: &Model, jsonl_ids: &dyn Fn(&str) -> BTreeSet<String>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let file = |rel: &str| rel.to_string();
    let undeclared = |rel: &str, msg: String| Diagnostic::error(codes::UNDECLARED_ENTRY, file(rel), 1, None, msg);
    // What adm_instances/ may hold directly.
    let mut allowed_files = BTreeSet::new();
    let mut allowed_dirs = BTreeSet::new();
    for e in m.root_entities() {
        let Some(r) = &e.repository else { continue };
        let Some(place) = &r.resolved_path else { continue };
        if let Some(name) = place.strip_prefix("adm_instances/").filter(|n| !n.contains('/')) {
            if r.medium == "jsonl" {
                allowed_files.insert(name.to_string());
                allowed_dirs.insert(jsonl_attachment_base(name));
            } else {
                allowed_dirs.insert(name.to_string());
            }
        }
    }
    let mut reported_links: BTreeSet<String> = BTreeSet::new();
    let refuse = |rel: &str, en: &Entry, out: &mut Vec<Diagnostic>, links: &mut BTreeSet<String>| -> bool {
        let Some(why) = en.refused else { return false };
        if why.starts_with("a symbolic link") {
            links.insert(rel.to_string());
        }
        out.push(undeclared(rel, format!("`{}` is {why}", en.name)));
        true
    };
    let check_link = |rel: &str, out: &mut Vec<Diagnostic>, links: &mut BTreeSet<String>| -> bool {
        let Some(link) = symlink_along(&m.root, rel) else { return false };
        if links.insert(link.clone()) {
            out.push(undeclared(&link, format!("`{link}` is a symbolic link: adm does not follow links in closed places")));
        }
        true
    };
    if !check_link("adm_instances", &mut out, &mut reported_links)
        && let Some(entries) = list(m, "adm_instances", &mut out)
    {
        for en in entries {
            if refuse(&format!("adm_instances/{}", en.name), &en, &mut out, &mut reported_links) {
                continue;
            }
            let ok = if en.dir { allowed_dirs.contains(&en.name) } else { allowed_files.contains(&en.name) };
            if !ok {
                let what = if en.dir { "folder" } else { "file" };
                out.push(undeclared(
                    &format!("adm_instances/{}", en.name),
                    format!("adm_instances/ holds only declared Entity places: this {what} is not one (move it outside adm_instances/)"),
                ));
            }
        }
    }
    for e in m.root_entities() {
        let Some(r) = &e.repository else { continue };
        let Some(place) = &r.resolved_path else { continue };
        match r.medium.as_str() {
            "yaml" | "markdown" => {
                if check_link(place, &mut out, &mut reported_links) {
                    continue;
                }
                let ext = if r.medium == "yaml" { "yaml" } else { "md" };
                let Some(entries) = list(m, place, &mut out) else { continue };
                let bodies: BTreeSet<String> = entries
                    .iter()
                    .filter(|en| !en.dir && en.refused.is_none())
                    .filter_map(|en| en.name.strip_suffix(&format!(".{ext}")).map(str::to_string))
                    .collect();
                for en in &entries {
                    let rel = format!("{place}/{}", en.name);
                    if refuse(&rel, en, &mut out, &mut reported_links) {
                        continue;
                    }
                    if en.dir {
                        if !is_instance_name(&en.name) {
                            out.push(undeclared(&rel, format!("`{}/` is not an attachment folder `<id>/` of {}", en.name, e.name)));
                        } else if !bodies.contains(&en.name) {
                            out.push(Diagnostic::warning(
                                codes::ORPHAN_ATTACHMENT,
                                file(&rel),
                                1,
                                None,
                                format!("attachment folder `{}/` has no instance {}/{}", en.name, e.name, en.name),
                            ));
                        }
                    } else if en.name.strip_suffix(&format!(".{ext}")).is_none() {
                        let hint = if r.medium == "yaml" && en.name.ends_with(".yml") { ": name it .yaml" } else { "" };
                        out.push(undeclared(&rel, format!("a {} place holds only `<id>.{ext}` files and `<id>/` folders{hint}", r.medium)));
                    }
                }
            }
            "jsonl" => {
                check_link(place, &mut out, &mut reported_links);
                let base = jsonl_attachment_base(place);
                if check_link(&base, &mut out, &mut reported_links) {
                    continue;
                }
                let Some(entries) = list(m, &base, &mut out) else { continue };
                let ids = jsonl_ids(&e.name);
                for en in &entries {
                    let rel = format!("{base}/{}", en.name);
                    if refuse(&rel, en, &mut out, &mut reported_links) {
                        continue;
                    }
                    if !en.dir || !is_instance_name(&en.name) {
                        out.push(undeclared(&rel, format!("{base}/ holds only `<id>/` attachment folders of {}", e.name)));
                    } else if !ids.contains(&en.name) {
                        out.push(Diagnostic::warning(
                            codes::ORPHAN_ATTACHMENT,
                            file(&rel),
                            1,
                            None,
                            format!("attachment folder `{}/` has no instance {}/{}", en.name, e.name, en.name),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    for rel in stale_imports(&m.root) {
        out.push(Diagnostic::warning(
            codes::STALE_IMPORT,
            rel.clone(),
            1,
            None,
            format!("`{rel}/` remains from an interrupted import: inspect it and remove it before importing again"),
        ));
    }
    crate::diag::sort(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name that is not UTF-8 is refused (APFS cannot hold one, so the integration test may skip).
    #[cfg(unix)]
    #[test]
    fn refusals() {
        use std::os::unix::ffi::OsStrExt;
        let bad = std::ffi::OsStr::from_bytes(b"bad-\xff.yaml");
        assert_eq!(refusal(bad, false), Some("a name that is not UTF-8"));
        assert!(refusal(std::ffi::OsStr::new(".secret.yaml"), false).is_some());
        assert!(refusal(std::ffi::OsStr::new("a.yaml"), true).is_some());
        assert_eq!(refusal(std::ffi::OsStr::new("a.yaml"), false), None);
        assert!(is_meta(".gitkeep") && is_meta("._x") && !is_meta(".yaml"));
    }
}
