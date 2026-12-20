//! Instance templates: how a file of an Entity is written, in the declaration's words (`spec/04` 2.1).

use crate::model::ir;

/// One template line before alignment: text and its trailing comment.
struct L {
    text: String,
    comment: String,
}

fn mods(f: &ir::Field, extra: &[&str]) -> String {
    let mut m: Vec<&str> = Vec::new();
    if f.required {
        m.push("required");
    }
    if f.many {
        m.push("many");
    }
    m.extend(extra);
    m.join(", ")
}

/// `<text>`, `Trip/<id> | home.Email/<id>`, `planning | done`.
fn placeholder(f: &ir::Field) -> String {
    match f.kind.as_str() {
        "ref" => f.targets.iter().map(|t| format!("{t}/<id>")).collect::<Vec<_>>().join(" | "),
        "choice" => f.options.iter().map(|o| o.key.as_str()).collect::<Vec<_>>().join(" | "),
        k => format!("<{k}>"),
    }
}

fn yaml_fields(out: &mut Vec<L>, fields: &[ir::Field], indent: usize) {
    let pad = " ".repeat(indent);
    for f in fields {
        // The first option with sub-fields, when the field is a choice that has one.
        let structured = f.options.iter().find(|o| !o.fields.is_empty()).filter(|_| f.kind == "choice");
        match f.kind.as_str() {
            "group" => {
                out.push(L { text: format!("{pad}{}:", f.key), comment: mods(f, &[]) });
                if f.many {
                    let mut sub = Vec::new();
                    yaml_fields(&mut sub, &f.fields, indent + 4);
                    dash(out, sub, indent + 2);
                } else {
                    yaml_fields(out, &f.fields, indent + 2);
                }
            }
            "choice" if structured.is_some() => {
                let Some(opt) = structured else { continue };
                let others: Vec<&str> = f.options.iter().filter(|o| o.key != opt.key).map(|o| o.key.as_str()).collect();
                let or = if others.is_empty() { String::new() } else { format!("or: {}", others.join(" | ")) };
                let comment = [mods(f, &[]), or].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                out.push(L { text: format!("{pad}{}:", f.key), comment });
                let mut sub = vec![L {
                    text: format!("{}{}:", " ".repeat(indent + 2 + if f.many { 2 } else { 0 }), opt.key),
                    comment: String::new(),
                }];
                yaml_fields(&mut sub, &opt.fields, indent + 4 + if f.many { 2 } else { 0 });
                if f.many {
                    dash(out, sub, indent + 2);
                } else {
                    out.extend(sub);
                }
            }
            _ if f.many => {
                out.push(L { text: format!("{pad}{}:", f.key), comment: mods(f, &[]) });
                out.push(L { text: format!("{pad}  - {}", placeholder(f)), comment: String::new() });
            }
            // A `|-` block takes the text as written: `: `, ` #`, quotes and backticks need no escaping.
            "text" => {
                out.push(L { text: format!("{pad}{}: |-", f.key), comment: mods(f, &[]) });
                out.push(L { text: format!("{pad}  <text>"), comment: String::new() });
            }
            _ => out.push(L { text: format!("{pad}{}: {}", f.key, placeholder(f)), comment: mods(f, &[]) }),
        }
    }
}

/// Turn the first line of an element into a list item (`- `).
fn dash(out: &mut Vec<L>, mut sub: Vec<L>, indent: usize) {
    if let Some(first) = sub.first_mut() {
        let pad = " ".repeat(indent + 2);
        if let Some(rest) = first.text.strip_prefix(&pad) {
            first.text = format!("{}- {rest}", " ".repeat(indent));
        }
    }
    out.extend(sub);
}

fn yaml_entity(out: &mut Vec<L>, e: &ir::Entity, indent: usize, skip: &[String]) {
    let fields: Vec<ir::Field> = e.fields.iter().filter(|f| !skip.contains(&f.key)).cloned().collect();
    yaml_fields(out, &fields, indent);
    let pad = " ".repeat(indent);
    for c in &e.entities {
        out.push(L { text: format!("{pad}{}:", c.name), comment: String::new() });
        out.push(L { text: format!("{pad}  <id>:"), comment: String::new() });
        yaml_entity(out, c, indent + 4, &[]);
    }
}

fn align(lines: Vec<L>, marker: &str) -> String {
    let width = lines.iter().filter(|l| !l.comment.is_empty()).map(|l| l.text.chars().count()).max().unwrap_or(0) + 2;
    let mut s = String::new();
    for l in lines {
        if l.comment.is_empty() {
            s.push_str(&l.text);
        } else {
            let n = l.text.chars().count();
            s.push_str(&format!("{}{}{marker} {}", l.text, " ".repeat(width.saturating_sub(n)), l.comment));
        }
        s.push('\n');
    }
    s
}

fn jsonc_fields(out: &mut Vec<L>, fields: &[ir::Field], indent: usize) {
    let pad = " ".repeat(indent);
    for f in fields {
        let key = format!("{pad}\"{}\": ", f.key);
        // The first option with sub-fields, when the field is a choice that has one.
        let structured = f.options.iter().find(|o| !o.fields.is_empty()).filter(|_| f.kind == "choice");
        let (open, close) = if f.many { ("[", "]") } else { ("", "") };
        match f.kind.as_str() {
            "group" => {
                out.push(L { text: format!("{key}{open}{{"), comment: mods(f, &[]) });
                jsonc_fields(out, &f.fields, indent + 2);
                out.push(L { text: format!("{pad}}}{close},"), comment: String::new() });
            }
            "choice" if structured.is_some() => {
                let Some(opt) = structured else { continue };
                let others: Vec<&str> = f.options.iter().filter(|o| o.key != opt.key).map(|o| o.key.as_str()).collect();
                let or = if others.is_empty() {
                    String::new()
                } else {
                    format!("or: {}", others.iter().map(|o| format!("\"{o}\"")).collect::<Vec<_>>().join(" | "))
                };
                let comment = [mods(f, &[]), or].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                out.push(L { text: format!("{key}{open}{{ \"{}\": {{", opt.key), comment });
                jsonc_fields(out, &opt.fields, indent + 2);
                out.push(L { text: format!("{pad}}} }}{close},"), comment: String::new() });
            }
            _ => {
                let p = placeholder(f);
                let v = if f.kind == "number" { p } else { format!("\"{}\"", p.replace(" | ", "\" | \"")) };
                out.push(L { text: format!("{key}{open}{v}{close},"), comment: mods(f, &[]) });
            }
        }
    }
}

fn jsonc_entity(out: &mut Vec<L>, e: &ir::Entity, indent: usize) {
    jsonc_fields(out, &e.fields, indent);
    let pad = " ".repeat(indent);
    for c in &e.entities {
        out.push(L { text: format!("{pad}\"{}\": {{", c.name), comment: String::new() });
        out.push(L { text: format!("{pad}  \"<id>\": {{"), comment: String::new() });
        jsonc_entity(out, c, indent + 4);
        out.push(L { text: format!("{pad}  }}"), comment: String::new() });
        out.push(L { text: format!("{pad}}},"), comment: String::new() });
    }
}

/// The template of a root Entity with a file medium: `(language, text, jsonl file)`.
pub fn template(e: &ir::Entity) -> Option<(String, String, Option<String>)> {
    let r = e.repository.as_ref()?;
    match r.medium.as_str() {
        "yaml" => {
            let mut lines = Vec::new();
            yaml_entity(&mut lines, e, 0, &[]);
            Some(("yaml".into(), align(lines, "#"), None))
        }
        "markdown" => {
            let mut lines = Vec::new();
            yaml_entity(&mut lines, e, 0, &r.body);
            let mut text = String::new();
            if !lines.is_empty() {
                text.push_str("---\n");
                text.push_str(&align(lines, "#"));
                text.push_str("---\n");
            }
            let sections: Vec<String> = r.body.iter().map(|k| format!("## {k}\n<text>\n")).collect();
            text.push_str(&sections.join("\n"));
            Some(("markdown".into(), text, None))
        }
        "jsonl" => {
            let mut lines = vec![L { text: "  \"id\": \"<id>\",".into(), comment: "required: the instance name".into() }];
            jsonc_entity(&mut lines, e, 2);
            // No comma before a closing bracket: the expanded JSON stays valid when joined into one line.
            for i in 0..lines.len() {
                let closes = lines.get(i + 1).is_none_or(|n| n.text.trim_start().starts_with(['}', ']']));
                if closes && lines[i].text.ends_with(',') {
                    lines[i].text.pop();
                }
            }
            let text = format!("{{\n{}}}\n", align(lines, "//"));
            let place = r.resolved_path.clone().unwrap_or_default();
            Some(("jsonc".into(), text, Some(place)))
        }
        _ => None,
    }
}
