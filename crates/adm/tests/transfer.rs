//! Media transitions keep every instance (`spec/02` 6): export → change the medium → import, through all three
//! media and back, on a copy of the real self-dev fixture. The canonical export must come back byte for byte.

mod common;

use adm_core::command::{Anchor, Context, transfer};
use std::path::Path;

/// Replace the `repository` declaration of one Entity.
fn set_medium(root: &Path, entity: &str, repo: &str) {
    let path = root.join(".adm/model.adm");
    let src = std::fs::read_to_string(&path).expect("model");
    let start = src.find(&format!("entity {entity} (")).expect("entity");
    let rel = src[start..].find("  repository ").expect("repository") + start;
    let line_end = src[rel..].find('\n').expect("eol") + rel;
    let end = if src[rel..line_end].ends_with('{') { src[rel..].find("\n  }\n").expect("block end") + rel + 4 } else { line_end };
    let out = format!("{}  repository {repo}{}", &src[..rel], &src[end..]);
    std::fs::write(path, out).expect("write");
}

fn remove_instances(root: &Path, entity: &str) {
    let _ = std::fs::remove_file(root.join(format!("adm_instances/{entity}.jsonl")));
    let _ = std::fs::remove_dir_all(root.join(format!("adm_instances/{entity}")));
}

#[test]
fn every_medium_round_trips() {
    let (_scratch, real) = common::fixture("real");
    let root = real.join("self-dev");
    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let plans: &[(&str, &[&str])] = &[
        ("DocSet", &["jsonl", "markdown {\n    body house_style\n  }", "yaml"]),
        ("FrictionCase", &["jsonl", "yaml", "markdown {\n    body symptom diagnosis resolution\n  }"]),
        ("Observation", &["yaml", "markdown {\n    body claim\n  }", "jsonl"]),
    ];
    for (entity, route) in plans {
        let (first, n) = transfer::export(&ctx, entity).expect("export");
        assert!(n > 0, "{entity} has instances");
        for medium in route.iter() {
            let (data, _) = transfer::export(&ctx, entity).expect("export");
            remove_instances(&root, entity);
            set_medium(&root, entity, medium);
            let r = transfer::import(&ctx, entity, &data, "-", false).expect("import");
            assert!(!r.failed(), "{entity} → {medium}: {:?}", r.diagnostics);
            assert_eq!(r.imported, n);
            let c = adm_core::command::check::run(&ctx, &Default::default()).expect("check");
            assert_eq!(c.errors, 0, "{entity} → {medium}: {:?}", c.diagnostics);
        }
        let (last, _) = transfer::export(&ctx, entity).expect("export");
        assert_eq!(first, last, "{entity}: canonical data changed on the way");
    }
}

/// `yaml` and `jsonl` hold every canonical value (texts are canonical: no trailing line break, `D111`) (`spec/02` 6.1, `D119`): texts with carriage returns, a
/// leading blank line before an indented line, a byte order mark, control characters and big numbers.
#[test]
fn yaml_holds_every_text() {
    let s = common::Scratch::new("yaml-texts");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Note (메모) {\n  summary s\n  identity i\n  repository yaml\n  t (글) text\n  l (목록) text many\n}\n",
    )
    .expect("model");
    let texts = [
        "a\rb",
        "a\r\nb",
        "\n  들여쓴 줄",
        "\u{feff}BOM으로 시작",
        "  앞 공백\n둘째 줄",
        "끝 공백  ",
        "탭\t사이",
        "제어\u{1}문자",
        "줄\u{2028}구분",
        "\"따옴표\" 'single'",
        "# 글 속의 #",
        "- 목록처럼",
        "null",
        "여러 줄\n\n\n넷째 줄",
    ];
    let mut input = String::new();
    for (i, t) in texts.iter().enumerate() {
        let v = serde_json::json!({ "id": format!("n-{i}"), "t": t, "l": [t, "x"] });
        input.push_str(&v.to_string());
        input.push('\n');
    }
    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let r = transfer::import(&ctx, "Note", &input, "-", false).expect("import");
    assert!(!r.failed(), "{:?}", r.diagnostics.iter().map(|d| d.line_text()).collect::<Vec<_>>());
    let (out, n) = transfer::export(&ctx, "Note").expect("export");
    assert_eq!(n, texts.len());
    let mut expected: Vec<&str> = input.lines().collect();
    expected.sort_by_key(|l| serde_json::from_str::<serde_json::Value>(l).expect("json")["id"].as_str().map(str::to_string));
    assert_eq!(out.lines().collect::<Vec<_>>(), expected);
}
