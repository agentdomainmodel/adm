//! Regression tests for v0.2 slice 7:
//! - instance schema ECMA-262 regex (no `\-` escape) and fieldless external Entity schema
//! - `ref` field `where` value validation (address shape & target Entity)
//! - `adm read` next-page `inside` paths (odd segments like `Day/day-1/Stop`, built-in & external)
//! - `jsonc` rendering when a string value contains ` // →`
//! - linear-time column tracking for long single-line declarations

use adm_core::command::read::{Depth, ReadArgs};
use adm_core::command::{Anchor, Context, check, ir, read, search};
use adm_core::model::{LoadOptions, Model};
use adm_core::render;
use std::path::Path;
use tempfile::tempdir;

fn ctx_for(root: &Path) -> Context {
    Context::new(root.to_path_buf(), Anchor::Explicit, None)
}

fn write(root: &Path, rel: &str, body: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).expect("mkdir");
    }
    std::fs::write(p, body).expect("write");
}

#[test]
fn instance_schema_avoids_escaped_hyphen_and_allows_fieldless_external() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 스키마 테스트
}

entity My-Target (하이픈 대상) {
  summary 대상
  identity 대상
  repository yaml
}

entity Holder (참조자) {
  summary 참조자
  identity 참조자
  repository yaml
  link (링크) ref My-Target
}

entity RawExt (필드 없는 외부) {
  summary 외부
  identity 외부
  repository external {
    id 외부 ID
    op get (읽기) {
      description 읽기
    }
  }
}
"#,
    );
    let ctx = ctx_for(root);

    // `ref` regex must not escape `-` (`\-` is a SyntaxError in JS `u` mode).
    let holder_schema = ir::instance_schema(&ctx, "Holder").expect("Holder schema");
    let pat = holder_schema["properties"]["link"]["pattern"].as_str().expect("pattern");
    assert_eq!(pat, "^(My-Target)/.+$");
    assert!(!pat.contains(r"\-"), "ECMA-262 u-mode rejects \\-: {pat}");

    // Fieldless external Entity schema must accept any JSON object (`op get` passes through).
    let ext_schema = ir::instance_schema(&ctx, "RawExt").expect("RawExt schema");
    let validator = jsonschema::validator_for(&ext_schema).expect("valid schema");
    assert!(validator.is_valid(&serde_json::json!({"arbitrary": 1, "nested": {"ok": true}})), "schema: {ext_schema}");
    assert!(!validator.is_valid(&serde_json::json!(["not", "an", "object"])));
}

#[test]
fn ref_where_validates_address_shape_and_target_entity() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary ref where 검사
}

entity A (에이) {
  summary A
  identity A
  repository yaml
}

entity B (비) {
  summary B
  identity B
  repository yaml
}

entity Link (링크) {
  summary 링크
  identity 링크
  repository yaml
  target (대상) ref A
  spec BadShape (형식 오류) {
    criteria 형식 오류
    where {
      target = not-an-address
    }
  }
  spec WrongEntity (다른 엔티티) {
    criteria 다른 엔티티
    where {
      target = B/one
    }
  }
  spec Good (정상) {
    criteria 정상
    where {
      target = A/one
    }
  }
}
"#,
    );
    let m = Model::load(root, &LoadOptions::default()).expect("load");
    let where_errs: Vec<&str> = m.diagnostics.iter().filter(|d| d.code == "where-invalid").map(|d| d.message.as_str()).collect();
    assert_eq!(where_errs.len(), 2, "diagnostics: {:?}", m.diagnostics);
    assert!(where_errs.iter().any(|msg| msg.contains("not an address")), "{where_errs:?}");
    assert!(where_errs.iter().any(|msg| msg.contains("targets A, not `B`")), "{where_errs:?}");

    // Also validate live `adm search --where` on a valid model.
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary ref where 검사
}

entity A (에이) {
  summary A
  identity A
  repository yaml
}

entity B (비) {
  summary B
  identity B
  repository yaml
}

entity Link (링크) {
  summary 링크
  identity 링크
  repository yaml
  target (대상) ref A
}
"#,
    );
    write(root, "adm_instances/A/one.yaml", "");
    write(root, "adm_instances/Link/l1.yaml", "target: A/one\n");
    let ctx = ctx_for(root);
    let err1 =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Link".into()], wheres: vec!["target = one".into()], ..Default::default() })
            .expect_err("bad shape");
    assert_eq!(err1.code, "invalid-argument");
    let err2 = search::run(
        &ctx,
        &search::SearchArgs { entities: vec!["Link".into()], wheres: vec!["target = B/one".into()], ..Default::default() },
    )
    .expect_err("wrong target");
    assert_eq!(err2.code, "invalid-argument");
    let ok = search::run(
        &ctx,
        &search::SearchArgs { entities: vec!["Link".into()], wheres: vec!["target = A/one".into()], ..Default::default() },
    )
    .expect("valid ref where");
    assert_eq!(ok.total, 1);
}

#[test]
fn read_next_page_nested_kind_works_for_builtin_and_external() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 페이징 테스트
}

entity Trip (여행) {
  summary 여행
  identity 여행
  repository yaml
  name (이름) text required
  entity Day (일차) {
    summary 하루
    identity 하루
    entity Stop (정류장) {
      summary 정류장
      identity 정류장
      place (장소) text required
    }
  }
}

entity ExtTrip (외부 여행) {
  summary 외부 여행
  identity 외부 여행
  repository external {
    id 아이디
    op get (읽기) {
      run sh .adm/scripts/get-ext.sh
    }
  }
  name (이름) text required
  entity Day (일차) {
    summary 하루
    identity 하루
    entity Stop (정류장) {
      summary 정류장
      identity 정류장
      place (장소) text required
    }
  }
}
"#,
    );
    // Build 55 stops under Day/day-1 so CHILD_GUARD (50) triggers `next_by_place`.
    let mut stops_yaml = String::new();
    let mut stops_json = Vec::new();
    for i in 1..=55 {
        stops_yaml.push_str(&format!("        s-{i:02}:\n          place: stop {i}\n"));
        stops_json.push(format!("\"s-{i:02}\":{{\"place\":\"stop {i}\"}}"));
    }
    write(root, "adm_instances/Trip/t1.yaml", &format!("name: 제주\nDay:\n  day-1:\n    Stop:\n{stops_yaml}"));
    let ext_payload = format!("{{\"name\":\"외부\",\"Day\":{{\"day-1\":{{\"Stop\":{{{}}}}}}}}}", stops_json.join(","));
    write(root, ".adm/scripts/get-ext.sh", &format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", ext_payload));

    let ctx = ctx_for(root);
    let chk = check::run(&ctx, &check::CheckArgs::default()).expect("check");
    assert_eq!(chk.errors, 0, "diags: {:?}", chk.diagnostics);

    // Built-in: depth 2 triggers truncation with `next: adm read Trip/t1 Day/day-1/Stop --offset 50`.
    let r1 = read::run(&ctx, &ReadArgs { address: "Trip/t1".into(), inside: None, depth: Depth::N(2), offset: 0, limit: None, all: false })
        .expect("read t1");
    let rendered = render::read(&r1);
    assert!(rendered.contains("next: adm read Trip/t1 Day/day-1/Stop --offset 50"), "rendered:\n{rendered}");

    // Follow that exact next-page command!
    let r2 = read::run(
        &ctx,
        &ReadArgs {
            address: "Trip/t1".into(),
            inside: Some("Day/day-1/Stop".into()),
            depth: Depth::N(1),
            offset: 50,
            limit: None,
            all: false,
        },
    )
    .expect("read next page Day/day-1/Stop");
    let stop_map = r2.data["Stop"].as_object().expect("Stop object");
    assert_eq!(stop_map.len(), 5, "should show stops 51-55: {stop_map:?}");
    assert!(stop_map.contains_key("s-51") && stop_map.contains_key("s-55"));

    // External: 1-segment kind (`Day`) and 3-segment kind (`Day/day-1/Stop`) both work.
    let er1 = read::run(
        &ctx,
        &ReadArgs { address: "ExtTrip/e1".into(), inside: Some("Day".into()), depth: Depth::N(1), offset: 0, limit: None, all: false },
    )
    .expect("external read Day");
    assert!(er1.data["Day"]["day-1"].is_object());

    let er2 = read::run(
        &ctx,
        &ReadArgs {
            address: "ExtTrip/e1".into(),
            inside: Some("Day/day-1/Stop".into()),
            depth: Depth::N(1),
            offset: 50,
            limit: None,
            all: false,
        },
    )
    .expect("external read Day/day-1/Stop");
    let ext_stops = er2.data["Stop"].as_object().expect("ext Stop object");
    assert_eq!(ext_stops.len(), 5, "external stops 51-55: {ext_stops:?}");
}

#[test]
fn jsonc_rendering_does_not_corrupt_arrow_comment_inside_string_value() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary jsonc 테스트
}

entity Log (기록) {
  summary 기록
  identity 기록
  repository jsonl
  first (첫째) text required
  second (둘째) text required
}
"#,
    );
    write(root, "adm_instances/Log.jsonl", "{\"id\":\"l1\",\"first\":\"keep // → intact\",\"second\":\"after\"}\n");
    let ctx = ctx_for(root);
    let r = read::run(&ctx, &ReadArgs { address: "Log/l1".into(), inside: None, depth: Depth::N(1), offset: 0, limit: None, all: false })
        .expect("read Log/l1");
    let rendered = render::read(&r);
    assert!(rendered.contains("\"first\": \"keep // → intact\","), "string value was corrupted:\n{rendered}");
    assert!(rendered.contains("\"second\": \"after\""), "rendered:\n{rendered}");
}

#[test]
fn long_single_line_declaration_parses_linearly_with_exact_column() {
    let pad = "a".repeat(20_000);
    let src = format!(
        "model m (모델) {{\n  summary {pad}\n}}\n\nentity E (대상) {{\n  summary 요약\n  identity 정체\n  repository yaml\n  f (필드) text\n}}\n"
    );
    let t = std::time::Instant::now();
    let parsed = adm_core::syntax::parse(&src, ".adm/model.adm").expect("parse");
    assert!(t.elapsed() < std::time::Duration::from_secs(1), "took {:?}", t.elapsed());
    assert_eq!(parsed.file.model.summary[0].pos.col, 11);

    // Multi-word long line (`body` with 2,000 field names, previously O(N^2) in Cur::col()).
    let names: Vec<String> = (0..2000).map(|i| format!("f{i}")).collect();
    let body_line = format!("    body {}\n", names.join(" "));
    let src2 = format!(
        "model m (모델) {{\n  summary 요약\n}}\n\nentity E (대상) {{\n  summary 요약\n  identity 정체\n  repository markdown {{\n{body_line}  }}\n}}\n"
    );
    let t2 = std::time::Instant::now();
    let parsed2 = adm_core::syntax::parse(&src2, ".adm/model.adm").expect("parse body");
    assert!(t2.elapsed() < std::time::Duration::from_secs(1), "long body took {:?}", t2.elapsed());
    let adm_core::syntax::ast::TopItem::Entity(e) = &parsed2.file.items[0] else { panic!("entity") };
    let words = &e.repositories[0].bodies[0];
    assert_eq!(words.len(), 2000);
    assert_eq!(words[0].pos.col, 10);
    assert_eq!(words[1].pos.col, 13);
}

#[test]
fn jsonl_incremental_reindex_and_yaml_bulk_reindex_keep_fts_and_values_consistent() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 색인 갱신 테스트
}

entity Log (기록) {
  summary 기록
  identity 기록
  repository jsonl
  text (내용) text required
}
"#,
    );
    let mut lines = String::new();
    for i in 0..1000 {
        lines.push_str(&format!("{{\"id\":\"l-{i}\",\"text\":\"entry alpha{i}\"}}\n"));
    }
    write(root, "adm_instances/Log.jsonl", &lines);
    let ctx = ctx_for(root);
    let r1 =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Log".into()], pattern: Some("alpha999".into()), ..Default::default() })
            .expect("search initial");
    assert_eq!(r1.total, 1);

    // Append one line and modify one existing line, then verify incremental reindex is fast and accurate.
    let mut updated = lines.replace("entry alpha0", "entry replaced0");
    updated.push_str("{\"id\":\"l-1000\",\"text\":\"entry appended1000\"}\n");
    write(root, "adm_instances/Log.jsonl", &updated);

    let t = std::time::Instant::now();
    let r2 =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Log".into()], pattern: Some("appended1000".into()), ..Default::default() })
            .expect("search appended");
    assert_eq!(r2.total, 1);
    assert!(t.elapsed() < std::time::Duration::from_secs(2), "1000-line jsonl incremental reindex took {:?}", t.elapsed());

    // Old text for l-0 must no longer match FTS; new text must match.
    let r_old =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Log".into()], pattern: Some("alpha0".into()), ..Default::default() })
            .expect("search old");
    assert_eq!(r_old.total, 0);
    let r_new =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Log".into()], pattern: Some("replaced0".into()), ..Default::default() })
            .expect("search replaced");
    assert_eq!(r_new.total, 1);
}

#[test]
fn yaml_bulk_edit_triggers_rebuild_and_keeps_search_consistent() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 대량 yaml 갱신 테스트
}

entity Note (노트) {
  summary 노트
  identity 노트
  repository yaml
  text (내용) text required
}
"#,
    );
    for i in 0..1050 {
        write(root, &format!("adm_instances/Note/n-{i}.yaml"), &format!("text: before{i}\n"));
    }
    let ctx = ctx_for(root);
    let r1 =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Note".into()], pattern: Some("before1049".into()), ..Default::default() })
            .expect("initial");
    assert_eq!(r1.total, 1);

    // Bulk-modify >1000 files so the bulk-rebuild threshold in `index/mod.rs` fires.
    for i in 0..1050 {
        write(root, &format!("adm_instances/Note/n-{i}.yaml"), &format!("text: after{i}\n"));
    }
    let r_old =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Note".into()], pattern: Some("before1049".into()), ..Default::default() })
            .expect("old");
    assert_eq!(r_old.total, 0);
    let r_new =
        search::run(&ctx, &search::SearchArgs { entities: vec!["Note".into()], pattern: Some("after1049".into()), ..Default::default() })
            .expect("new");
    assert_eq!(r_new.total, 1);
}
