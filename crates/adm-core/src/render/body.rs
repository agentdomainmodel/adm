//! Instance bodies in the shape each medium writes: YAML, markdown, jsonc.

use crate::command::read::{View, ViewChild};
use crate::value::canon::CVal;
use crate::value::scalar;

/// Characters a YAML literal or plain scalar cannot carry as they are: line breaks other than `\n`,
/// control characters, the byte order mark and the Unicode line separators.
fn needs_escape(c: char) -> bool {
    (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{feff}' | '\u{2028}' | '\u{2029}' | '\u{85}')
}

/// Whether a text can be written as a plain YAML scalar and read back as the same text.
fn plain_ok(s: &str) -> bool {
    if s.is_empty() || s != s.trim() || s.contains('\n') || s.chars().any(needs_escape) {
        return false;
    }
    if matches!(s, "null" | "Null" | "NULL" | "~") {
        return false;
    }
    let first = s.chars().next().unwrap_or(' ');
    if "-?:,[]{}#&*!|>'\"%@`".contains(first) {
        // `-` alone or followed by a space starts a list; `-1` is fine.
        if !(first == '-' && s.len() > 1 && !s[1..].starts_with(' ')) {
            return false;
        }
    }
    !(s.contains(": ") || s.contains(" #") || s.ends_with(':') || s.contains('\t'))
}

/// A YAML scalar for a text value: plain when it reads back the same, otherwise double-quoted with escapes.
pub fn yaml_text(s: &str) -> String {
    if plain_ok(s) { s.to_string() } else { quoted(s) }
}

/// A double-quoted YAML scalar: every text fits, escapes included.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if needs_escape(c) => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Whether a multi-line text can be a literal block (`|`) and read back the same.
fn block_ok(s: &str) -> bool {
    !s.chars().any(needs_escape) && !s.trim_end_matches('\n').is_empty()
}

fn scalar_yaml(v: &CVal) -> String {
    match v {
        CVal::Text(s) | CVal::Date(s) | CVal::Ref(s) => yaml_text(s),
        CVal::Number(n) => scalar::number_json(*n).to_string(),
        CVal::Choice { option, .. } => option.clone(),
        _ => String::new(),
    }
}

fn block(out: &mut String, key_prefix: &str, text: &str, indent: usize) {
    let pad = " ".repeat(indent + 2);
    let trailing = text.len() - text.trim_end_matches('\n').len();
    let chomp = match trailing {
        0 => "-",
        1 => "",
        _ => "+",
    };
    // The indentation is stated when the first content line could not show it (`\n  indented`).
    let first = text.split('\n').find(|l| !l.is_empty()).unwrap_or("");
    let ind = if first.starts_with(' ') || text.starts_with('\n') { "2" } else { "" };
    out.push_str(&format!("{key_prefix}|{ind}{chomp}\n"));
    for l in text.trim_end_matches('\n').split('\n') {
        if l.is_empty() {
            out.push('\n');
        } else {
            out.push_str(&format!("{pad}{l}\n"));
        }
    }
    for _ in 1..trailing {
        out.push('\n');
    }
}

fn yaml_value(out: &mut String, key: &str, v: &CVal, indent: usize) {
    let pad = " ".repeat(indent);
    match v {
        CVal::Text(s) if s.contains('\n') && block_ok(s) => block(out, &format!("{pad}{key}: "), s, indent),
        CVal::Group(fields) => {
            out.push_str(&format!("{pad}{key}:\n"));
            for f in fields {
                yaml_value(out, &f.key, &f.val, indent + 2);
            }
        }
        CVal::Choice { option, fields } if !fields.is_empty() => {
            out.push_str(&format!("{pad}{key}:\n{pad}  {option}:\n"));
            for f in fields {
                yaml_value(out, &f.key, &f.val, indent + 4);
            }
        }
        CVal::List(items) => {
            out.push_str(&format!("{pad}{key}:\n"));
            for it in items {
                list_item(out, &it.val, indent + 2);
            }
        }
        other => out.push_str(&format!("{pad}{key}: {}\n", scalar_yaml(other))),
    }
}

fn list_item(out: &mut String, v: &CVal, indent: usize) {
    let pad = " ".repeat(indent);
    let mut sub = String::new();
    match v {
        CVal::Text(s) if s.contains('\n') && block_ok(s) => {
            block(out, &format!("{pad}- "), s, indent);
            return;
        }
        CVal::Group(fields) => {
            for f in fields {
                yaml_value(&mut sub, &f.key, &f.val, indent + 2);
            }
        }
        CVal::Choice { option, fields } if !fields.is_empty() => {
            sub.push_str(&format!("{pad}  {option}:\n"));
            for f in fields {
                yaml_value(&mut sub, &f.key, &f.val, indent + 4);
            }
        }
        other => {
            out.push_str(&format!("{pad}- {}\n", scalar_yaml(other)));
            return;
        }
    }
    // `- ` takes the place of the first line's indentation.
    let first_pad = " ".repeat(indent + 2);
    out.push_str(&format!("{pad}- {}", sub.strip_prefix(&first_pad).unwrap_or(&sub)));
}

/// Fields and child Entities of a view as YAML lines.
pub fn yaml(view: &View, indent: usize, skip: &[String]) -> String {
    let mut out = String::new();
    let pad = " ".repeat(indent);
    for (k, v) in &view.fields {
        if skip.contains(k) {
            continue;
        }
        yaml_value(&mut out, k, v, indent);
    }
    for k in &view.kinds {
        out.push_str(&format!("{pad}{}:\n", k.name));
        for (id, c) in &k.items {
            match c {
                ViewChild::Open(v) if v.fields.is_empty() && v.kinds.is_empty() => out.push_str(&format!("{pad}  {id}:\n")),
                ViewChild::Open(v) => {
                    out.push_str(&format!("{pad}  {id}:\n"));
                    out.push_str(&yaml(v, indent + 4, &[]));
                }
                ViewChild::Collapsed(info) => out.push_str(&format!("{pad}  {id}: …   # → {}\n", info.summary())),
            }
        }
    }
    out
}

/// A markdown instance: frontmatter and `## <key>` sections in `body` order.
pub fn markdown(view: &View, body: &[String]) -> String {
    let front = yaml(view, 0, body);
    let mut out = String::new();
    if !front.is_empty() {
        out.push_str(&format!("---\n{front}---\n"));
    }
    let mut first = true;
    for key in body {
        if let Some((_, CVal::Text(t))) = view.fields.iter().find(|(k, _)| k == key) {
            if !first {
                out.push('\n');
            }
            first = false;
            out.push_str(&format!("## {key}\n{}\n", t.trim_end_matches('\n')));
        }
    }
    out
}

fn json_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

fn jsonc_value(v: &CVal, indent: usize) -> String {
    let pad = " ".repeat(indent);
    match v {
        CVal::Text(s) | CVal::Date(s) | CVal::Ref(s) => json_str(s),
        CVal::Number(n) => scalar::number_json(*n).to_string(),
        CVal::Choice { option, fields } if fields.is_empty() => json_str(option),
        CVal::Choice { option, fields } => {
            let inner: Vec<String> =
                fields.iter().map(|f| format!("{pad}    {}: {}", json_str(&f.key), jsonc_value(&f.val, indent + 4))).collect();
            format!("{{\n{pad}  {}: {{\n{}\n{pad}  }}\n{pad}}}", json_str(option), inner.join(",\n"))
        }
        CVal::Group(fields) => {
            let inner: Vec<String> =
                fields.iter().map(|f| format!("{pad}  {}: {}", json_str(&f.key), jsonc_value(&f.val, indent + 2))).collect();
            format!("{{\n{}\n{pad}}}", inner.join(",\n"))
        }
        CVal::List(items) => {
            let inner: Vec<String> = items.iter().map(|i| format!("{pad}  {}", jsonc_value(&i.val, indent + 2))).collect();
            format!("[\n{}\n{pad}]", inner.join(",\n"))
        }
    }
}

/// A view as readable JSON with `// →` comments for folded children.
pub fn jsonc(view: &View, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut lines: Vec<(String, Option<String>)> = Vec::new();
    for (k, v) in &view.fields {
        lines.push((format!("{pad}  {}: {}", json_str(k), jsonc_value(v, indent + 2)), None));
    }
    for k in &view.kinds {
        let mut items: Vec<(String, Option<String>)> = Vec::new();
        for (id, c) in &k.items {
            match c {
                ViewChild::Open(v) => items.push((format!("{pad}    {}: {}", json_str(id), jsonc(v, indent + 4)), None)),
                ViewChild::Collapsed(info) => {
                    items.push((format!("{pad}    {}: …", json_str(id)), Some(info.summary())));
                }
            }
        }
        if items.is_empty() {
            lines.push((format!("{pad}  {}: {{}}", json_str(&k.name)), None));
        } else {
            lines.push((format!("{pad}  {}: {{\n{}\n{pad}  }}", json_str(&k.name), join_items(&items)), None));
        }
    }
    if lines.is_empty() {
        return "{}".into();
    }
    format!("{{\n{}\n{pad}}}", join_items(&lines))
}

/// Join with commas, keeping a collapsed child's `// →` comment after its comma without touching string values.
fn join_items(items: &[(String, Option<String>)]) -> String {
    let n = items.len();
    items
        .iter()
        .enumerate()
        .map(|(i, (body, comment))| {
            let comma = if i + 1 == n { "" } else { "," };
            match comment {
                Some(c) => format!("{body}{comma} // → {c}"),
                None => format!("{body}{comma}"),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_or_quoted() {
        for p in ["오사카 가족 여행", "001234", "yes", "2026-05-03", "-1", "a:b", "100%"] {
            assert_eq!(yaml_text(p), p);
        }
        for q in ["null", "~", "- item", "a: b", "x #y", " lead", "\"q\"", ": x", "#tag", ""] {
            assert!(yaml_text(q).starts_with('"'), "{q}");
        }
    }
}
