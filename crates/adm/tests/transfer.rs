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

/// Custom-path symlink `jsonl` (and symlink `yaml` folder) must fail `check`, block `import`
/// without replacing the symlink, and block `export`.
#[cfg(unix)]
#[test]
fn custom_path_symlink_jsonl_is_refused_and_never_replaced() {
    use adm_core::command::{check, search};
    use std::os::unix::fs::symlink;

    let s = common::Scratch::new("symlink-jsonl");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("adm");
    std::fs::create_dir_all(root.join("data")).expect("data");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Log (로그) {\n  summary s\n  identity i\n  repository jsonl {\n    path data/logs.jsonl\n  }\n  t (글) text\n}\n\nentity Card (카드) {\n  summary s\n  identity i\n  repository yaml {\n    path data/cards\n  }\n  t (글) text\n}\n",
    )
    .expect("model");
    let outside_jsonl = s.path().join("outside.jsonl");
    std::fs::write(&outside_jsonl, "{\"id\":\"a\",\"t\":\"orig\"}\n").expect("outside");
    let link_jsonl = root.join("data/logs.jsonl");
    symlink(&outside_jsonl, &link_jsonl).expect("symlink jsonl");

    let outside_dir = s.path().join("outside-cards");
    std::fs::create_dir_all(&outside_dir).expect("outside dir");
    std::fs::write(outside_dir.join("c.yaml"), "t: orig\n").expect("outside card");
    let link_dir = root.join("data/cards");
    symlink(&outside_dir, &link_dir).expect("symlink dir");

    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let c = check::run(&ctx, &Default::default()).expect("check");
    let lines: Vec<String> = c.diagnostics.iter().map(|d| d.line_text()).collect();
    assert!(lines.iter().any(|l| l.contains("data/logs.jsonl") && l.contains("undeclared-entry")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("data/cards") && l.contains("undeclared-entry")), "{lines:?}");

    let sr = search::run(&ctx, &search::SearchArgs { entities: vec!["Log".into()], count: true, ..Default::default() }).expect("search");
    assert_eq!(sr.total, 0);

    let imp = transfer::import(&ctx, "Log", "{\"id\":\"b\",\"t\":\"new\"}\n", "-", false).expect("import");
    assert!(imp.failed(), "import must refuse symlinked jsonl");
    assert!(std::fs::symlink_metadata(&link_jsonl).expect("meta").file_type().is_symlink(), "symlink must remain intact");
    assert_eq!(std::fs::read_to_string(&outside_jsonl).expect("outside"), "{\"id\":\"a\",\"t\":\"orig\"}\n");

    let imp_card = transfer::import(&ctx, "Card", "{\"id\":\"b\",\"t\":\"new\"}\n", "-", false).expect("import card");
    assert!(imp_card.failed(), "import must refuse symlinked yaml folder");
    assert!(!outside_dir.join("b.yaml").exists());

    let exp = transfer::export(&ctx, "Log").expect_err("export must be blocked for symlinked jsonl");
    assert_eq!(exp.code, "export-blocked");
    let exp_card = transfer::export(&ctx, "Card").expect_err("export must be blocked for symlinked yaml folder");
    assert_eq!(exp_card.code, "export-blocked");

    // `adm read` must not follow symlinked jsonl or yaml places.
    let rd_log = adm_core::command::read::run(
        &ctx,
        &adm_core::command::read::ReadArgs {
            address: "Log/a".into(),
            inside: None,
            depth: adm_core::command::read::Depth::N(1),
            offset: 0,
            limit: None,
            all: false,
        },
    );
    assert!(rd_log.is_err(), "read must not follow symlinked jsonl");
    let rd_card = adm_core::command::read::run(
        &ctx,
        &adm_core::command::read::ReadArgs {
            address: "Card/c".into(),
            inside: None,
            depth: adm_core::command::read::Depth::N(1),
            offset: 0,
            limit: None,
            all: false,
        },
    );
    assert!(rd_card.is_err(), "read must not follow symlinked yaml folder");
}

/// Symlinked `adm_instances/`, symlinked ancestor dirs, symlinked `jsonl` attachment bases, and
/// symlinked single card files must all be caught by `check` / `export` without following links.
#[cfg(unix)]
#[test]
fn symlink_ancestors_adm_instances_and_card_files_are_refused() {
    use adm_core::command::check;
    use std::os::unix::fs::symlink;

    // 1. Symlinked `adm_instances/` itself.
    let s1 = common::Scratch::new("symlink-adm-instances");
    let r1 = s1.path().join("m");
    let outside = s1.path().join("outside");
    std::fs::create_dir_all(r1.join(".adm")).expect("adm");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::write(outside.join("stray.txt"), "x").expect("stray");
    std::fs::write(
        r1.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Note (메모) {\n  summary s\n  identity i\n  repository yaml {\n    path notes\n  }\n  t (글) text\n}\n",
    )
    .expect("model");
    symlink(&outside, r1.join("adm_instances")).expect("symlink adm_instances");
    let ck1 = check::run(&Context::new(r1, Anchor::Explicit, None), &Default::default()).expect("check");
    let lines1: Vec<String> = ck1.diagnostics.iter().map(|d| d.line_text()).collect();
    assert!(lines1.iter().any(|l| l.contains("adm_instances") && l.contains("undeclared-entry")), "{lines1:?}");
    assert!(!lines1.iter().any(|l| l.contains("stray.txt")), "must not traverse symlinked adm_instances: {lines1:?}");

    // 2. Symlinked ancestor directory, symlinked jsonl attachment base, and symlinked single card file.
    let s2 = common::Scratch::new("symlink-card-and-ancestor");
    let r2 = s2.path().join("m");
    let ext_dir = s2.path().join("ext");
    std::fs::create_dir_all(r2.join(".adm")).expect("adm");
    std::fs::create_dir_all(r2.join("adm_instances/Card")).expect("card");
    std::fs::create_dir_all(&ext_dir).expect("ext");
    std::fs::write(ext_dir.join("logs.jsonl"), "{\"id\":\"a\",\"t\":\"x\"}\n").expect("ext logs");
    std::fs::write(ext_dir.join("a.yaml"), "t: secret\n").expect("ext card");
    std::fs::write(
        r2.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Log (로그) {\n  summary s\n  identity i\n  repository jsonl {\n    path linked/logs.jsonl\n  }\n  t (글) text\n}\n\nentity Card (카드) {\n  summary s\n  identity i\n  repository yaml\n  t (글) text\n}\n",
    )
    .expect("model");
    symlink(&ext_dir, r2.join("linked")).expect("symlink ancestor");
    symlink(ext_dir.join("a.yaml"), r2.join("adm_instances/Card/a.yaml")).expect("symlink card");

    let ctx2 = Context::new(r2, Anchor::Explicit, None);
    let ck2 = check::run(&ctx2, &Default::default()).expect("check");
    let lines2: Vec<String> = ck2.diagnostics.iter().map(|d| d.line_text()).collect();
    assert!(lines2.iter().any(|l| l.contains("linked") && l.contains("undeclared-entry")), "{lines2:?}");
    assert!(lines2.iter().any(|l| l.contains("adm_instances/Card/a.yaml") && l.contains("undeclared-entry")), "{lines2:?}");

    let exp_card = transfer::export(&ctx2, "Card").expect_err("export must block symlinked single card file");
    assert_eq!(exp_card.code, "export-blocked");
    let exp_log = transfer::export(&ctx2, "Log").expect_err("export must block symlinked ancestor");
    assert_eq!(exp_log.code, "export-blocked");
}

/// Importing into a mode-0600 `jsonl` file must preserve its `0600` permissions.
#[cfg(unix)]
#[test]
fn import_preserves_jsonl_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let s = common::Scratch::new("jsonl-perms");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("adm");
    std::fs::create_dir_all(root.join("adm_instances")).expect("inst");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Secret (비밀) {\n  summary s\n  identity i\n  repository jsonl\n  t (글) text\n}\n",
    )
    .expect("model");
    let jsonl = root.join("adm_instances/Secret.jsonl");
    std::fs::write(&jsonl, "{\"id\":\"a\",\"t\":\"one\"}\n").expect("write");
    std::fs::set_permissions(&jsonl, std::fs::Permissions::from_mode(0o600)).expect("chmod");

    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let r = transfer::import(&ctx, "Secret", "{\"id\":\"b\",\"t\":\"two\"}\n", "-", false).expect("import");
    assert!(!r.failed(), "{:?}", r.diagnostics);
    assert_eq!(r.imported, 1);

    let mode = std::fs::metadata(&jsonl).expect("meta").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "jsonl permissions must stay 0600, got {mode:o}");
}

/// A UTF-8 BOM at the start of a `jsonl` file must not break `adm read`, single-instance `adm check`,
/// or `adm import`.
#[test]
fn bom_jsonl_first_instance_reads_checks_and_imports() {
    use adm_core::command::{check, read};

    let s = common::Scratch::new("bom-jsonl");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("adm");
    std::fs::create_dir_all(root.join("adm_instances")).expect("inst");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Log (로그) {\n  summary s\n  identity i\n  repository jsonl\n  t (글) text required\n}\n",
    )
    .expect("model");
    let mut bytes = Vec::from("\u{feff}".as_bytes());
    bytes.extend_from_slice(b"{\"id\":\"first\",\"t\":\"hello\"}\n{\"id\":\"second\",\"t\":\"world\"}\n");
    std::fs::write(root.join("adm_instances/Log.jsonl"), bytes).expect("write");

    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let rd = read::run(
        &ctx,
        &read::ReadArgs { address: "Log/first".into(), inside: None, depth: read::Depth::N(1), offset: 0, limit: None, all: false },
    )
    .expect("read Log/first");
    assert_eq!(rd.data["t"], "hello");
    assert_eq!(rd.problems, 0);

    let ck = check::run(&ctx, &check::CheckArgs { target: Some("Log/first".into()), ..Default::default() }).expect("single check");
    assert_eq!(ck.errors, 0, "{:?}", ck.diagnostics);

    let imp = transfer::import(&ctx, "Log", "\u{feff}{\"id\":\"third\",\"t\":\"bom-in\"}\n", "-", false).expect("import with bom");
    assert!(!imp.failed(), "{:?}", imp.diagnostics);
    assert_eq!(imp.imported, 1);
}

/// Sub-fields named `id` inside `group` and `choice` are allowed and round-trip cleanly across
/// `check`, `read`, `search`, `export`, and `import`.
#[test]
fn sub_field_id_in_group_and_choice_works_end_to_end() {
    use adm_core::command::{check, read, search};

    let s = common::Scratch::new("sub-id");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("adm");
    std::fs::create_dir_all(root.join("adm_instances/Order")).expect("inst");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Order (주문) {\n  summary s\n  identity i\n  repository yaml\n  meta (메타) group {\n    id (외부 ID) text\n  }\n  pay (결제) choice {\n    card (카드) {\n      id (승인 번호) text\n    }\n    cash (현금)\n  }\n}\n",
    )
    .expect("model");
    std::fs::write(root.join("adm_instances/Order/ord-1.yaml"), "meta:\n  id: ext-42\npay:\n  card:\n    id: tx-99\n").expect("inst");

    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let ck = check::run(&ctx, &Default::default()).expect("check");
    assert_eq!(ck.errors, 0, "{:?}", ck.diagnostics);

    let rd = read::run(
        &ctx,
        &read::ReadArgs { address: "Order/ord-1".into(), inside: None, depth: read::Depth::N(1), offset: 0, limit: None, all: false },
    )
    .expect("read");
    assert_eq!(rd.data["meta"]["id"], "ext-42");
    assert_eq!(rd.data["pay"]["card"]["id"], "tx-99");

    let sr = search::run(
        &ctx,
        &search::SearchArgs {
            entities: vec!["Order".into()],
            wheres: vec!["meta.id = ext-42".into(), "pay.card.id = tx-99".into()],
            show: vec!["meta.id".into(), "pay.card.id".into()],
            ..Default::default()
        },
    )
    .expect("search");
    assert_eq!(sr.total, 1);
    assert_eq!(sr.results[0].address, "Order/ord-1");
    assert_eq!(sr.results[0].shown.as_ref().map(Vec::len), Some(2));

    let (exported, n) = transfer::export(&ctx, "Order").expect("export");
    assert_eq!(n, 1);
    let obj: serde_json::Value = serde_json::from_str(exported.trim()).expect("json");
    assert_eq!(obj["id"], "ord-1");
    assert_eq!(obj["meta"]["id"], "ext-42");
    assert_eq!(obj["pay"]["card"]["id"], "tx-99");

    std::fs::remove_file(root.join("adm_instances/Order/ord-1.yaml")).expect("rm");
    let imp = transfer::import(&ctx, "Order", &exported, "-", false).expect("import");
    assert!(!imp.failed(), "{:?}", imp.diagnostics);
    assert_eq!(imp.imported, 1);
}
