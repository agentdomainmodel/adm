//! Reports → text (markdown). JSON is the reports' `serde` form (`spec/04` 0·4).

pub mod body;

use crate::command::check::{CheckReport, GUARD};
use crate::command::plural;
use std::fmt::Write;

/// A code fence longer than any backtick run inside `text` (at least three).
pub fn fence_for(text: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    "`".repeat((longest + 1).max(3))
}

/// The field path seen from a place inside the instance: `Day.stay` inside `Day/day-1` is `stay`.
pub fn field_in(inside: &str, field: &str) -> String {
    let parts: Vec<&str> = inside.split('/').collect();
    let mut kinds = Vec::new();
    let mut i = 0;
    while i < parts.len() {
        match parts[i].split_once('[') {
            Some((name, _)) => {
                kinds.push(name);
                i += 1;
            }
            None => {
                kinds.push(parts[i]);
                i += 2;
            }
        }
    }
    let whole = kinds.join(".");
    if field == whole {
        return String::new(); // the element itself (`payments[0]`)
    }
    field.strip_prefix(&format!("{whole}.")).unwrap_or(field).to_string()
}

/// `12` or `12-18`.
pub fn lines(start: u32, end: u32) -> String {
    if start == end { start.to_string() } else { format!("{start}-{end}") }
}

/// `adm check` text: one line per problem, then the count (`spec/04` 2.5).
pub fn check(r: &CheckReport) -> String {
    let mut s = String::new();
    if let Some(i) = &r.instance {
        let _ = writeln!(s, "# {} · {} ({})", i.address, i.entity, i.title);
        let _ = writeln!(s, "→ {}", i.location);
    }
    let shown = if r.guard { r.diagnostics.len().min(GUARD) } else { r.diagnostics.len() };
    for d in &r.diagnostics[..shown] {
        let _ = writeln!(s, "{}", d.line_text());
    }
    if shown < r.diagnostics.len() {
        let _ = writeln!(s, "→ truncated: showing 1-{shown} of {} problems · next: --all", r.diagnostics.len());
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {n}");
    }
    let _ = writeln!(s, "→ {}, {}", plural(r.errors, "error", "errors"), plural(r.warnings, "warning", "warnings"));
    let Some(i) = &r.instance else { return s };
    let _ = writeln!(s, "\n## Invariants");
    if i.invariants.is_empty() {
        let _ = writeln!(s, "→ no invariants declared");
    }
    for inv in &i.invariants {
        let _ = writeln!(s, "{}:{}\n```adm\n{}\n```", inv.span.file, lines(inv.span.start_line, inv.span.end_line), inv.source);
    }
    let _ = writeln!(s, "\n## References");
    for n in &i.notes {
        let _ = writeln!(s, "→ {n}");
    }
    for (label, list) in [("outgoing", &i.outgoing), ("incoming", &i.incoming)] {
        let _ = writeln!(s, "{label}");
        if list.is_empty() {
            let _ = writeln!(s, "→ none");
        }
        for l in list {
            let field = if l.inside.is_empty() { l.field.clone() } else { format!("{} › {}", l.inside, field_in(&l.inside, &l.field)) };
            if label == "outgoing" {
                let _ = writeln!(s, "- {field} → {} · {}", l.address, l.location);
            } else {
                let _ = writeln!(s, "- {} › {field} · {}", l.address, l.location);
            }
        }
    }
    s
}

/// `adm read` text: header, then the body in the medium's shape (`spec/04` 2.2).
pub fn read(r: &crate::command::read::ReadReport) -> String {
    let mut s = String::new();
    let inside = r.inside.as_ref().map(|p| format!(" › {p}")).unwrap_or_default();
    let _ = writeln!(s, "# {}{inside} · {} ({})", r.address, r.entity, r.title);
    let mut meta = Vec::new();
    match (&r.source.file, r.source.line, &r.source.command) {
        (_, _, Some(cmd)) => meta.push(format!("op get: {cmd}")),
        (Some(f), Some(l), _) => meta.push(format!("{f}:{l}")),
        (Some(f), None, _) => meta.push(f.clone()),
        _ => {}
    }
    if let Some(m) = &r.modified_local {
        meta.push(format!("modified {m}"));
    }
    meta.push(format!("depth {} of {}", r.depth.shown, r.depth.max));
    let _ = writeln!(s, "→ {}", meta.join(" · "));
    for t in &r.truncated {
        let _ = writeln!(s, "→ {t}");
    }
    let Some(view) = &r.view else { return s };
    let (lang, text) = match r.medium.as_str() {
        "yaml" => ("yaml", body::yaml(view, 0, &[])),
        "markdown" if r.inside.is_none() => ("markdown", body::markdown(view, &r.body)),
        "markdown" => ("yaml", body::yaml(view, 0, &[])),
        _ => ("jsonc", body::jsonc(view, 0) + "\n"),
    };
    let fence = fence_for(&text);
    let _ = write!(s, "{fence}{lang}\n{text}{fence}\n");
    if r.guard && s.len() > crate::command::read::OUTPUT_GUARD {
        let mut cut = crate::command::read::OUTPUT_GUARD;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        let end = s[..cut].rfind('\n').map_or(0, |p| p + 1);
        s.truncate(end);
        let _ = writeln!(s, "```\n→ truncated: output over 32 KiB · next: --depth 0, --limit or --all");
    }
    s
}

/// `adm search` text: a header with counts, notes, then one line per result with its evidence (`spec/04` 2.4).
pub fn search(r: &crate::command::search::SearchReport) -> String {
    let mut s = String::new();
    let matches = plural(r.total, "match", "matches");
    if let Some(n) = r.count {
        let _ = writeln!(s, "→ {}", plural(n, "match", "matches"));
    } else if let Some(values) = &r.values {
        let _ = writeln!(s, "→ values of {} in {matches}", r.values_path.as_deref().unwrap_or_default());
        notes(&mut s, r);
        for v in values {
            let _ = writeln!(s, "- {} · {}", v.value, v.count);
        }
        return s;
    } else {
        let shown = r.results.len();
        if shown == 0 || (r.offset == 0 && shown == r.total) {
            let _ = writeln!(s, "→ {matches}");
        } else {
            let from = r.offset + 1;
            let to = r.offset + shown;
            let next = if to < r.total { format!(" · next: --offset {to}") } else { String::new() };
            let _ = writeln!(s, "→ {matches} · showing {from}-{to}{next}");
        }
    }
    notes(&mut s, r);
    for h in &r.results {
        let inside = if h.inside.is_empty() { String::new() } else { format!(" › {}", h.inside) };
        let _ = writeln!(s, "{}{inside} · {}", h.address, h.location);
        for e in &h.evidence {
            let field = match (e.inside.is_empty(), field_in(&e.inside, &e.field)) {
                (true, _) => e.field.clone(),
                (false, f) if f.is_empty() => e.inside.clone(),
                (false, f) => format!("{} › {f}", e.inside),
            };
            if e.text.is_empty() {
                let _ = writeln!(s, "  {field}");
            } else {
                let _ = writeln!(s, "  {field}: {}", e.text);
            }
        }
    }
    s
}

fn notes(s: &mut String, r: &crate::command::search::SearchReport) {
    if r.not_indexed > 0 {
        let _ = writeln!(s, "→ {} not indexed (parse errors) · run adm check", plural(r.not_indexed, "file", "files"));
    }
    if r.skipped > 0 {
        let _ = writeln!(s, "→ {} instances skipped (date offset mismatch)", r.skipped);
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {n}");
    }
}
