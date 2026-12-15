//! Layer 2: closed places hold only what the declarations say (`spec/02` 1.3, `spec/03` 4.1).

use super::{is_instance_name, jsonl_attachment_base};
use crate::diag::{Diagnostic, codes};
use crate::model::Model;
use std::collections::BTreeSet;

/// OS and git files that never count (`spec/02` 1.3).
pub fn is_meta(name: &str) -> bool {
    name == ".DS_Store" || name == ".gitkeep" || name.starts_with("._")
}

struct Entry {
    name: String,
    dir: bool,
}

fn list(m: &Model, rel: &str) -> Option<Vec<Entry>> {
    let rd = std::fs::read_dir(m.root.join(rel)).ok()?;
    let mut out: Vec<Entry> = rd
        .flatten()
        .filter_map(|d| {
            let name = d.file_name().to_str()?.to_string();
            let dir = d.path().is_dir();
            (!is_meta(&name)).then_some(Entry { name, dir })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Some(out)
}

/// Check `adm_instances/`, `yaml`·`markdown` places and `jsonl` attachment folders.
/// `jsonl_ids(entity)` gives the ids found in that Entity's `jsonl` file.
pub fn check(m: &Model, jsonl_ids: &dyn Fn(&str) -> BTreeSet<String>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let file = |rel: &str| format!("{}{rel}", m.prefix);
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
    if let Some(entries) = list(m, "adm_instances") {
        for en in entries {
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
                let ext = if r.medium == "yaml" { "yaml" } else { "md" };
                let Some(entries) = list(m, place) else { continue };
                let bodies: BTreeSet<String> = entries
                    .iter()
                    .filter(|en| !en.dir)
                    .filter_map(|en| en.name.strip_suffix(&format!(".{ext}")).map(str::to_string))
                    .collect();
                for en in &entries {
                    let rel = format!("{place}/{}", en.name);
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
                let base = jsonl_attachment_base(place);
                let Some(entries) = list(m, &base) else { continue };
                let ids = jsonl_ids(&e.name);
                for en in &entries {
                    let rel = format!("{base}/{}", en.name);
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
    crate::diag::sort(&mut out);
    out
}
