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

/// Inline code for `text`: opened and closed with more backticks than any run inside it, with a space
/// inside when the text starts or ends with a backtick (`spec/04` 0.1, CommonMark).
pub fn code(text: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let ticks = "`".repeat(longest + 1);
    let pad = if text.starts_with('`') || text.ends_with('`') { " " } else { "" };
    format!("{ticks}{pad}{text}{pad}{ticks}")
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
        let shown = match (&i.location, &i.command) {
            (Some(l), _) => l.text(),
            (None, Some(c)) => format!("op get: {c}"),
            (None, None) => "op get (performed by the agent)".into(),
        };
        let _ = writeln!(s, "→ {shown}");
    }
    let shown = if r.guard { r.diagnostics.len().min(GUARD) } else { r.diagnostics.len() };
    for d in &r.diagnostics[..shown] {
        let _ = writeln!(s, "{}", d.line_text());
    }
    if shown < r.diagnostics.len() {
        let _ = writeln!(s, "→ truncated: showing 1-{shown} of {} problems · next: --all", r.diagnostics.len());
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {}", n.text());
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
        let _ = writeln!(s, "→ {}", n.text());
    }
    for (label, list) in [("outgoing", &i.outgoing), ("incoming", &i.incoming)] {
        let _ = writeln!(s, "{label}");
        if list.is_empty() {
            let _ = writeln!(s, "→ none");
        }
        for l in list {
            let field = if l.inside.is_empty() { l.field.clone() } else { format!("{} › {}", l.inside, field_in(&l.inside, &l.field)) };
            use crate::command::check::RefStatus;
            let place = match (l.status, &l.location) {
                (RefStatus::Found, Some(loc)) => loc.text(),
                (RefStatus::External, _) => "external store: adm read runs its op get".into(),
                _ => "not found".into(),
            };
            if label == "outgoing" {
                let _ = writeln!(s, "- {field} → {} · {place}", l.address);
            } else {
                let _ = writeln!(s, "- {} › {field} · {place}", l.address);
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
        (None, _, None) if r.medium == "external" => meta.push("op get".into()),
        (Some(f), Some(l), _) => meta.push(format!("{f}:{l}")),
        (Some(f), None, _) => meta.push(f.clone()),
        _ => {}
    }
    if let Some(m) = &r.modified_local {
        meta.push(format!("modified {m}"));
    }
    meta.push(format!("depth {} of {}", r.depth.shown, r.depth.max));
    let _ = writeln!(s, "→ {}", meta.join(" · "));
    if r.problems > 0 && r.medium != "external" {
        let _ = writeln!(s, "→ {} in this instance · adm check {}", plural(r.problems, "problem", "problems"), r.address);
    }
    for t in &r.truncated {
        let shown =
            if t.shown_to >= t.shown_from { format!("{} {}-{}", t.kind, t.shown_from, t.shown_to) } else { format!("no {}", t.kind) };
        let at = if t.inside.is_empty() { String::new() } else { format!(" in {}", t.inside) };
        let next = match (t.next_offset, t.next_by_place) {
            (None, _) => String::new(),
            (Some(o), false) => format!(" · next: --offset {o}"),
            (Some(o), true) => {
                let place = if t.inside.is_empty() { t.kind.clone() } else { format!("{}/{}", t.inside, t.kind) };
                format!(" · next: adm read {} {place} --offset {o}", r.address)
            }
        };
        let _ = writeln!(s, "→ truncated: showing {shown} of {}{at}{next}", t.total);
    }
    if r.problems > 0 && r.medium == "external" {
        let _ = writeln!(s, "→ op get output does not fit the declaration: {} problems · adm check {}", r.problems, r.address);
    }
    let Some(view) = &r.view else {
        // External output with no fields declared: shown as is.
        let text = serde_json::to_string_pretty(&r.data).unwrap_or_default();
        let fence = fence_for(&text);
        let _ = writeln!(s, "{fence}jsonc\n{text}\n{fence}");
        return s;
    };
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
        let _ = writeln!(s, "{fence}\n→ truncated: output over 32 KiB · next: --depth 0, --limit or --all");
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
        let _ = writeln!(s, "{}{inside} · {}", h.address, h.location.text());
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
        if let Some(shown) = &h.shown {
            for sh in shown {
                let covered =
                    h.evidence.iter().any(|e| e.inside.is_empty() && e.field == sh.path && (e.text != "(absent)" || sh.value.is_null()));
                if covered {
                    continue;
                }
                let _ = writeln!(s, "  {}: {}", sh.path, format_shown(&sh.value));
            }
        }
    }
    s
}

const SHOWN_MAX_CHARS: usize = 120;

fn shown_scalar(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.replace("\r\n", " ").replace(['\n', '\r'], " "),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Null => "(absent)".into(),
        other => other.to_string(),
    }
}

fn format_shown(v: &serde_json::Value) -> String {
    let raw = match v {
        serde_json::Value::Null => return "(absent)".into(),
        serde_json::Value::Array(items) => items.iter().map(shown_scalar).collect::<Vec<_>>().join(", "),
        other => shown_scalar(other),
    };
    if raw.chars().count() > SHOWN_MAX_CHARS {
        let mut cut: String = raw.chars().take(SHOWN_MAX_CHARS).collect();
        cut.push('…');
        cut
    } else {
        raw
    }
}

fn notes(s: &mut String, r: &crate::command::search::SearchReport) {
    if r.not_indexed > 0 {
        let _ = writeln!(s, "→ {} not indexed (parse errors) · run adm check", r.not_indexed);
    }
    if r.skipped > 0 {
        let _ = writeln!(s, "→ {} instances skipped (date offset mismatch)", r.skipped);
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {}", n.text());
    }
}

fn anchor_text(a: crate::command::Anchor) -> &'static str {
    match a {
        crate::command::Anchor::AdmRoot => "ADM_ROOT",
        crate::command::Anchor::Cwd => "found from cwd",
        crate::command::Anchor::Explicit => "explicit",
    }
}

fn adm_block(s: &mut String, source: &str) {
    let fence = fence_for(source);
    let _ = writeln!(s, "{fence}adm\n{source}\n{fence}");
}

/// `adm init` text: what happened to `<root>/.adm/model.adm`.
pub fn init(r: &crate::command::init::InitReport) -> String {
    use crate::command::init::InitStatus;
    let mut s = String::new();
    match r.status {
        InitStatus::Created => {
            let _ = writeln!(s, "→ initialized {} · created {} (empty: nothing declared yet)", r.root_shown, r.declared_in);
            let _ = writeln!(s, "\nNext: run adm guide modeling with your agent to design the first model.");
        }
        InitStatus::Undeclared => {
            let _ = writeln!(s, "→ {} already has {} (empty: nothing declared yet)", r.root_shown, r.declared_in);
            let _ = writeln!(s, "\nNext: run adm guide modeling with your agent to design the first model.");
        }
        InitStatus::Declared => {
            let _ = writeln!(s, "→ {} already has {} (model declared; left untouched)", r.root_shown, r.declared_in);
        }
    }
    s
}

/// `adm brief` text: identity, map, model policies (`spec/04` 1.2).
pub fn brief(r: &crate::command::brief::BriefReport) -> String {
    let mut s = String::new();
    if let (Some(h), Some(sum)) = (&r.model_source, &r.summary) {
        let _ = writeln!(s, "# {h}\n{sum}");
    }
    let _ = writeln!(s, "→ root {} ({}) · declared in {}", r.root_shown, anchor_text(r.anchor), r.declared_in);
    if !r.model_declared {
        let _ = writeln!(s, "→ no model declared yet · design the first one with the user: adm guide modeling");
        return s;
    }
    if let Some(d) = &r.syntax_error {
        let _ = writeln!(s, "→ syntax error {} {} · fix the declaration first", d.location(), d.message);
        return s;
    }
    if r.declaration_errors > 0 {
        let _ = writeln!(s, "→ {} · run adm check", plural(r.declaration_errors, "declaration error", "declaration errors"));
    }
    if r.deprecation_warnings > 0 {
        let _ = writeln!(
            s,
            "→ {} · run adm check and adm guide upgrade",
            plural(r.deprecation_warnings, "deprecation warning", "deprecation warnings")
        );
    }
    if r.instance_data_skipped {
        let _ = writeln!(s, "→ instance data skipped: declaration errors");
    }
    let _ = writeln!(s, "\n## Map");
    for m in &r.map {
        let mut top = format!("- {}", code(&m.source));
        if let Some(sum) = &m.summary {
            top.push_str(&format!(" {sum}"));
        }
        let _ = writeln!(s, "{top}");
        let mut parts: Vec<String> = Vec::new();
        if let Some(svc) = &m.service {
            use crate::command::brief::ServiceBrief;
            let one_line = |d: &str| {
                let mut ls = d.lines();
                let first = ls.next().unwrap_or_default().trim_end();
                if ls.next().is_some() { format!("{first}… · adm model {}", m.name) } else { first.to_string() }
            };
            match svc {
                ServiceBrief::Skill { skill_md, description } => {
                    parts.push(format!("skill {skill_md}"));
                    if let Some(d) = description {
                        parts.push(one_line(d));
                    }
                }
                ServiceBrief::Run { description } => {
                    parts.push(format!("run · adm run {}", m.name));
                    if let Some(d) = description {
                        parts.push(one_line(d));
                    }
                }
                ServiceBrief::Prose { description } => {
                    if let Some(d) = description {
                        parts.push(one_line(d));
                    }
                }
            }
        }
        if let Some(md) = &m.medium {
            parts.push(md.clone());
        }
        if let Some(p) = &m.place {
            parts.push(p.clone());
        }
        if let Some(c) = m.count {
            parts.push(plural(c, "instance", "instances"));
        }
        if !parts.is_empty() {
            let _ = writeln!(s, "  → {}", parts.join(" · "));
        }
        for (label, list) in [("policies", &m.policies), ("methods", &m.methods)] {
            if !list.is_empty() {
                let titles: Vec<&str> = list.iter().map(|t| t.title.as_str()).collect();
                let _ = writeln!(s, "  → {label}: {}", titles.join(" · "));
            }
        }
    }
    if !r.policies.is_empty() {
        let _ = writeln!(s, "\n## Model Policies");
        for p in &r.policies {
            let _ = writeln!(s, "{}:{}", p.span.file, lines(p.span.start_line, p.span.end_line));
            adm_block(&mut s, &p.source);
        }
    }
    render_awareness(&mut s, r);
    s
}

fn shell_arg(s: &str) -> String {
    let needs_quote = s.is_empty()
        || s.chars().any(|c| {
            c.is_whitespace()
                || matches!(
                    c,
                    '"' | '\'' | '\\' | '$' | '`' | ';' | '&' | '|' | '(' | ')' | '<' | '>' | '*' | '?' | '[' | ']' | '!' | '#' | '{' | '}'
                )
        });
    if needs_quote {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('"');
        for c in s.chars() {
            if matches!(c, '\\' | '"' | '$' | '`') {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
        out
    } else {
        s.to_string()
    }
}

fn render_awareness(s: &mut String, r: &crate::command::brief::BriefReport) {
    use crate::command::brief::AwarenessTargetKind;
    let _ = writeln!(s, "\n## Awareness");
    if let Some(err) = &r.awareness_error {
        let _ = writeln!(s, "→ cannot be read: {err} · run adm check");
    } else if r.awareness.is_empty() {
        let _ = writeln!(s, "→ none · list other models' targets in .admaware");
    } else {
        for m in &r.awareness {
            if let Some(h) = &m.model_source {
                let _ = writeln!(s, "### {} · {}", code(h), m.root_shown);
            } else {
                let _ = writeln!(s, "### {}", m.root_shown);
            }
            if let Some(sum) = &m.summary {
                let _ = writeln!(s, "{sum}");
            }
            if let Some(w) = &m.warning {
                let _ = writeln!(s, "→ cannot be read: {w} · run adm check");
            }
            let root_arg = shell_arg(&m.root_shown);
            for t in &m.targets {
                match t.kind {
                    AwarenessTargetKind::Entity => {
                        if let Some(src) = &t.source {
                            let mut top = format!("- {}", code(src));
                            if let Some(sum) = &t.summary {
                                top.push_str(&format!(" {sum}"));
                            }
                            let _ = writeln!(s, "{top}");
                        } else {
                            let _ = writeln!(s, "- {}", code(&t.target));
                        }
                        if let Some(w) = &t.warning {
                            let _ = writeln!(s, "  → cannot be read: {w} · run adm check");
                        } else {
                            let mut parts: Vec<String> = Vec::new();
                            if let Some(md) = &t.medium {
                                parts.push(md.clone());
                            }
                            if let Some(p) = &t.place {
                                parts.push(p.clone());
                            }
                            if let Some(c) = t.count {
                                parts.push(plural(c, "instance", "instances"));
                            }
                            parts.push(format!("adm --root {root_arg} model {}", t.target));
                            let _ = writeln!(s, "  → {}", parts.join(" · "));
                        }
                    }
                    AwarenessTargetKind::Instance => {
                        let mut top = format!("- {}", code(&t.target));
                        if let (Some(ent), Some(title)) = (&t.entity, &t.entity_title) {
                            top.push_str(&format!(" · {ent} ({title})"));
                            if t.warning.is_none()
                                && let Some(sum) = &t.summary
                            {
                                top.push_str(&format!(" · {sum}"));
                            }
                        }
                        let _ = writeln!(s, "{top}");
                        if let Some(w) = &t.warning {
                            let _ = writeln!(s, "  → cannot be read: {w} · run adm check");
                        } else {
                            let mut parts: Vec<String> = Vec::new();
                            if let Some(md) = &t.medium {
                                parts.push(md.clone());
                            }
                            if let Some(loc) = &t.location {
                                parts.push(loc.text());
                            }
                            parts.push(format!("adm --root {root_arg} read {}", shell_arg(&t.target)));
                            let _ = writeln!(s, "  → {}", parts.join(" · "));
                        }
                    }
                }
            }
        }
    }
    if r.hidden_awareness_warnings > 0 {
        let label = if r.awareness_warnings > r.hidden_awareness_warnings {
            plural(r.hidden_awareness_warnings, "additional warning", "additional warnings")
        } else {
            plural(r.hidden_awareness_warnings, "warning", "warnings")
        };
        let _ = writeln!(s, "→ {label} in .admaware · run adm check");
    }
}

/// `adm model` text (`spec/04` 2.1).
pub fn model(r: &crate::command::modelview::ModelReport) -> String {
    use crate::command::modelview::{MethodView, ModelKind as K, OpCall, PolicyReach};
    let mut s = String::new();
    let name = r.name.clone().unwrap_or_default();
    let title = r.title.clone().unwrap_or_default();
    let head = match r.kind {
        K::Entity => Some(format!("{name} ({title}) · Aggregate root")),
        K::Service => Some(format!("{name} ({title}) · Service")),
        K::Policy => Some(format!("{name} ({title}) · Policy")),
        K::Redirect | K::None => None,
    };
    if let Some(h) = head {
        let _ = writeln!(s, "# {h}");
    }
    if let Some(sp) = &r.span {
        let _ = writeln!(s, "→ declared at {}:{}", sp.file, lines(sp.start_line, sp.end_line));
    }
    if let Some(sum) = &r.summary {
        let _ = writeln!(s, "{sum}");
    }
    if r.kind == K::None {
        let _ = writeln!(s, "→ for the model map, run adm brief");
    }
    if r.kind == K::Redirect {
        let to: Vec<String> = r.inside.iter().map(|e| format!("inside Aggregate {e}: adm model {e}")).collect();
        let _ = writeln!(s, "→ {name} is {}", to.join("; "));
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {}", n.text());
    }
    if r.kind == K::Policy || r.kind == K::Service {
        for d in &r.declaration {
            adm_block(&mut s, &d.source);
        }
        if let Some(sk) = &r.skill {
            let _ = writeln!(s, "→ SKILL.md: {}", sk.skill_md);
            if let Some(d) = &sk.description {
                let _ = writeln!(s, "  {d}");
            }
        }
        if r.run.is_some() {
            let _ = writeln!(s, "→ adm run {name} [args…] · runs in the model root");
        }
        if let Some(PolicyReach::ModelWide) = &r.reach {
            let _ = writeln!(s, "→ model-wide Policy (declared in model block)");
        }
        return s;
    }
    if r.kind != K::Entity {
        return s;
    }
    for d in &r.declaration {
        let _ = writeln!(s, "\n## Declaration");
        adm_block(&mut s, &d.source);
    }
    let _ = writeln!(s, "\n## References (other Aggregates)");
    let _ = writeln!(s, "outgoing");
    let out = r.outgoing.as_deref().unwrap_or_default();
    if out.is_empty() {
        let _ = writeln!(s, "→ none");
    }
    for o in out {
        match (&o.title, &o.summary) {
            (Some(t), Some(sum)) => {
                let _ = writeln!(s, "- {} → {} ({t}): {sum}", o.field, o.target);
            }
            _ => {
                let _ = writeln!(s, "- {} → {}", o.field, o.target);
            }
        }
    }
    let _ = writeln!(s, "incoming");
    let inc = r.incoming.as_deref().unwrap_or_default();
    if inc.is_empty() {
        let _ = writeln!(s, "→ none");
    }
    for i in inc {
        let _ = writeln!(s, "- {}.{} ({})", i.entity, i.field, i.title);
    }
    if !r.methods.is_empty() {
        let _ = writeln!(s, "\n## Methods");
        for m in &r.methods {
            match m {
                MethodView::Skill { name: mn, skill_md, description } => {
                    let _ = writeln!(s, "- {mn} → {skill_md}");
                    if let Some(d) = description {
                        let _ = writeln!(s, "  {d}");
                    }
                }
                MethodView::Run { name: mn } => {
                    let _ = writeln!(s, "- {mn} → adm run {name}.{mn} [args…] · runs in the model root");
                }
            }
        }
    }
    if let Some(repo) = &r.repository {
        let _ = writeln!(s, "\n## Repository");
        let mut line = vec![repo.medium.clone()];
        if let Some(p) = &repo.place {
            line.push(match &repo.written_path {
                Some(w) => format!("path {w} → {p}"),
                None => format!("path omitted → {p}"),
            });
        }
        if let Some(c) = repo.count {
            line.push(plural(c, "instance", "instances"));
        }
        let _ = writeln!(s, "{}", line.join(" · "));
        if repo.medium == "external" {
            let _ = writeln!(s, "→ not read by adm: write through the store's own tools");
        }
        if repo.get_output_as_is {
            let _ = writeln!(s, "→ no fields declared: op get output is shown as is");
        }
        for o in &repo.ops {
            let call = match o.call {
                OpCall::Read => format!("adm read {name}/<id>"),
                OpCall::ReadShowsHow => format!("adm read {name}/<id> (shows how the agent gets it)"),
                OpCall::ReadSkill => format!("adm read {name}/<id> (skill: {})", o.skill_md.as_deref().unwrap_or_default()),
                OpCall::Run => format!("adm run {name}.{} [args…]", o.name),
                OpCall::Skill => o.skill_md.clone().unwrap_or_default(),
                OpCall::Agent => "performed by the agent".into(),
            };
            if matches!(o.call, OpCall::Read | OpCall::Run) {
                let _ = writeln!(s, "- {} → {call} · runs in the model root", o.name);
            } else {
                let _ = writeln!(s, "- {} → {call}", o.name);
            }
            if let Some(d) = &o.description {
                let _ = writeln!(s, "  {d}");
            }
        }
    }
    if let Some(t) = &r.template {
        let _ = writeln!(s, "\n## Instance Template");
        if let Some(f) = &t.jsonl_file {
            let _ = writeln!(s, "→ one line per instance in {f}");
        }
        let fence = fence_for(&t.text);
        let _ = write!(s, "{fence}{}\n{}{fence}\n", t.language, t.text);
    }
    s
}

/// `adm impact` text (`spec/04` 3.1).
pub fn impact(r: &crate::command::impact::ImpactReport) -> String {
    let mut s = String::new();
    let title = if r.title.is_empty() { String::new() } else { format!(" ({})", r.title) };
    let _ = writeln!(s, "# impact of {}{title} · {}", r.target, r.kind.text());
    for n in &r.notes {
        let _ = writeln!(s, "→ {}", n.text());
    }
    let _ = writeln!(s, "\n## Declarations");
    if r.declarations.is_empty() {
        let _ = writeln!(s, "→ none");
    }
    for m in &r.declarations {
        let _ = writeln!(s, "- {}:{} {}", m.file, m.line, code(&m.text));
    }
    if let Some(lists) = &r.instances {
        let _ = writeln!(s, "\n## Instances");
        for l in lists {
            let shown = if r.guard { l.addresses.len().min(crate::command::impact::GUARD) } else { l.addresses.len() };
            let _ = writeln!(s, "→ {} {}", l.total, l.list.text(l.total));
            for a in &l.addresses[..shown] {
                let detail = a.detail();
                let detail = if detail.is_empty() { String::new() } else { format!(" › {detail}") };
                let _ = writeln!(s, "- {}{detail} · {}", a.address, a.location.text());
            }
            if shown < l.addresses.len() {
                let _ = writeln!(s, "→ truncated: showing 1-{shown} of {} · next: --all", l.addresses.len());
            }
        }
    }
    let _ = writeln!(s, "\n## Text mentions (candidates)");
    if r.candidates.is_empty() {
        let _ = writeln!(s, "→ none");
    }
    for m in &r.candidates {
        let _ = writeln!(s, "- {}:{} {}", m.file, m.line, m.text);
    }
    s
}

/// `adm import` text: problems as `<input>:<line> <code> <message>`, then the outcome (`spec/04` 3.2).
pub fn import(r: &crate::command::transfer::ImportReport) -> String {
    let mut s = String::new();
    for d in &r.diagnostics {
        let _ = writeln!(s, "{}:{} {} {}", d.file, d.line, d.code, d.message);
    }
    let errors = r.diagnostics.iter().filter(|d| d.is_error()).count();
    if errors > 0 {
        let _ = writeln!(s, "→ {}: nothing imported", plural(errors, "error", "errors"));
    } else if r.dry_run {
        let _ = writeln!(s, "→ {} checked: ready to import (dry run)", plural(r.checked, "instance", "instances"));
    } else {
        let place = r
            .files
            .first()
            .map(|f| if r.files.len() == 1 { f.clone() } else { f.rsplit_once('/').map_or(f.clone(), |(d, _)| format!("{d}/")) });
        let _ = writeln!(s, "→ imported {} into {}", plural(r.imported, "instance", "instances"), place.unwrap_or_default());
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {}", n.text());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{Anchor, brief::BriefReport};

    #[test]
    fn brief_renders_deprecation_signpost_only_when_present() {
        let mut r = BriefReport {
            root: "/tmp/model".into(),
            anchor: Anchor::Explicit,
            root_shown: "/tmp/model".into(),
            declared_in: ".adm/model.adm".into(),
            model_source: Some("model m (모델)".into()),
            summary: Some("요약".into()),
            model_declared: true,
            syntax_error: None,
            declaration_errors: 0,
            deprecation_warnings: 0,
            instance_data_skipped: false,
            map: vec![],
            policies: vec![],
            awareness_warnings: 0,
            awareness_error: None,
            awareness: vec![],
            hidden_awareness_warnings: 0,
        };
        assert!(!brief(&r).contains("adm guide upgrade"));
        assert!(!serde_json::to_string(&r).expect("json").contains("deprecation_warnings"));
        r.deprecation_warnings = 2;
        let text = brief(&r);
        assert!(text.contains("→ 2 deprecation warnings · run adm check and adm guide upgrade"), "{text}");
        assert!(serde_json::to_string(&r).expect("json").contains("\"deprecation_warnings\":2"));
    }

    #[test]
    fn shell_arg_quotes_spaces_and_shell_metacharacters() {
        assert_eq!(shell_arg("~/home"), "~/home");
        assert_eq!(shell_arg("~/my team"), "\"~/my team\"");
        assert_eq!(shell_arg("Issue/org/repo#42"), "\"Issue/org/repo#42\"");
        assert_eq!(shell_arg("a$b`c\"d\\e"), "\"a\\$b\\`c\\\"d\\\\e\"");
        assert_eq!(shell_arg("Page/a?x=1&y=2"), "\"Page/a?x=1&y=2\"");
    }

    #[test]
    fn pattern_escaped_or_note_text_is_exact() {
        assert_eq!(
            crate::command::Note::PatternEscapedOr.text(),
            "pattern contains `\\|` (matches literal `|`): for OR, use `|` without backslash"
        );
    }
}
