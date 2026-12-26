//! Parser-based `adm impact` coverage (v0.2 slice 6):
//! structural AST scanning, text candidate AST scanning, external entities,
//! unreadable instances, and single-line rendering of multiline values.

use adm_core::command::{Anchor, Context, Note, impact};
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
fn ast_structural_and_candidate_mentions_handle_edge_cases() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary (중요) Trip 관련 모델
}

entity Trip (여행) {
  summary 여행 하나
  identity 여행 하나
  repository yaml
  note (메모) text {
    description (임시) Trip 설명
  }
  use (사용) text
  status (상태) choice {
    open (열림)
    closed (닫힘)
  }
  entity Day (일차) {
    summary 하루
    identity 하루
    entity Stop (정류장) {
      summary 정류장
      identity 정류장
      place (장소) text
    }
  }
  spec NoteParen (괄호 메모) {
    criteria (필수) Trip 괄호 조건
    where {
      note = foo (bar)
      use = active
      Day.Stop exists
    }
  }
}

entity Booking (예약) {
  summary 예약 하나
  identity 예약 하나
  repository markdown {
    body summary
  }
  summary (요약) text
  two  (둘)  ref  Trip
  upstream (상류) ref Trip
  plain (문자열) text
  status (상태) choice {
    open (열림)
  }
  spec ByTrip (특정 여행) {
    criteria 특정 여행 예약
    where {
      two = Trip/jeju
      plain = Trip/jeju
      status = open
    }
  }
}
"#,
    );

    let ctx = ctx_for(root);

    // 1. Two spaces around (title)/ref, field named `upstream`, and `where` literal `Trip/jeju` on ref field.
    let imp_trip = impact::run(&ctx, "Trip", false).expect("impact Trip");
    let decls: Vec<&str> = imp_trip.declarations.iter().map(|m| m.text.as_str()).collect();
    assert!(decls.iter().any(|d| d.contains("two  (둘)  ref  Trip")), "missing double-spaced ref: {decls:?}");
    assert!(decls.iter().any(|d| d.contains("upstream (상류) ref Trip")), "missing upstream-named ref field: {decls:?}");
    assert!(decls.contains(&"two = Trip/jeju"), "missing ref where literal: {decls:?}");
    assert!(!decls.contains(&"plain = Trip/jeju"), "non-ref text where should not be structural: {decls:?}");

    // Prose starting with `(` must not be skipped in text candidates; field declaration `summary (요약) text` must not be mistaken for prose.
    let cands: Vec<&str> = imp_trip.candidates.iter().map(|m| m.text.as_str()).collect();
    assert!(cands.iter().any(|c| c.contains("(중요) Trip 관련 모델")), "missing `(`-leading summary: {cands:?}");
    assert!(cands.iter().any(|c| c.contains("(임시) Trip 설명")), "missing `(`-leading description: {cands:?}");
    assert!(cands.iter().any(|c| c.contains("(필수) Trip 괄호 조건")), "missing `(`-leading criteria: {cands:?}");

    // 2. `where` value containing ` (` is not dropped.
    let imp_note = impact::run(&ctx, "Trip.note", false).expect("impact Trip.note");
    assert!(imp_note.declarations.iter().any(|m| m.text == "note = foo (bar)"), "decls: {:?}", imp_note.declarations);

    // 3. Field named `use` is found structurally.
    let imp_use = impact::run(&ctx, "Trip.use", false).expect("impact Trip.use");
    assert!(imp_use.declarations.iter().any(|m| m.text == "use = active"), "decls: {:?}", imp_use.declarations);

    // 4. Full dotted child entity path `Day.Stop exists` is found for `Trip.Day.Stop`.
    let imp_stop = impact::run(&ctx, "Trip.Day.Stop", false).expect("impact Trip.Day.Stop");
    assert!(imp_stop.declarations.iter().any(|m| m.text == "Day.Stop exists"), "decls: {:?}", imp_stop.declarations);

    // 5. Instance address in `where` value is found structurally for `Trip/jeju` (ref only, not text).
    let imp_inst = impact::run(&ctx, "Trip/jeju", false).expect("impact Trip/jeju");
    let inst_decls: Vec<&str> = imp_inst.declarations.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(inst_decls, vec!["two = Trip/jeju"]);

    // 6. Entity-scoped matching: `Trip.status` / `Trip.status.open` must NOT match `Booking`'s `status = open`.
    let imp_trip_status = impact::run(&ctx, "Trip.status", false).expect("impact Trip.status");
    assert!(imp_trip_status.declarations.is_empty(), "cross-entity false positive: {:?}", imp_trip_status.declarations);
    let imp_trip_open = impact::run(&ctx, "Trip.status.open", false).expect("impact Trip.status.open");
    assert!(imp_trip_open.declarations.is_empty(), "cross-entity option false positive: {:?}", imp_trip_open.declarations);

    // 7. `Booking.summary` matches `body summary` structurally, and field line `summary (요약) text` is not treated as prose candidate.
    let imp_booking_summary = impact::run(&ctx, "Booking.summary", false).expect("impact Booking.summary");
    assert!(imp_booking_summary.declarations.iter().any(|m| m.text == "body summary"), "decls: {:?}", imp_booking_summary.declarations);
    assert!(
        !imp_booking_summary.candidates.iter().any(|m| m.text.contains("summary (요약) text")),
        "field declaration leaked into prose candidates: {:?}",
        imp_booking_summary.candidates
    );
}

#[test]
fn external_entity_and_parts_report_external_note_without_zero_count_lie() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 외부 연동 테스트
}

entity Local (로컬) {
  summary 로컬 항목
  identity 로컬 항목
  repository yaml
  ext (외부) ref Remote
}

entity Target (대상) {
  summary 외부에서 참조되는 로컬 항목
  identity 대상 항목
  repository yaml
}

entity Remote (외부) {
  summary 외부 항목
  identity 외부 항목
  repository external {
    id 외부 ID
    op get (읽기) {
      description 외부 도구로 읽는다.
    }
  }
  target (대상) ref Target
  status (상태) choice {
    open (열림)
    closed (닫힘)
  }
  entity Child (자식) {
    summary 자식
    identity 자식
    label (이름) text
  }
}
"#,
    );
    write(root, "adm_instances/Local/a.yaml", "ext: Remote/1\n");

    let ctx = ctx_for(root);

    // External root Entity: reports ExternalNotSearched, omits fake `instances of Remote`, still shows local refs to Remote.
    let imp_ext = impact::run(&ctx, "Remote", false).expect("impact Remote");
    assert!(imp_ext.notes.contains(&Note::ExternalNotSearched { entity: "Remote".into() }), "notes: {:?}", imp_ext.notes);
    let lists = imp_ext.instances.as_ref().expect("references list still present");
    assert_eq!(lists.len(), 1);
    assert!(matches!(lists[0].list, impact::ListKind::References { ref target } if target == "Remote"));
    assert_eq!(lists[0].total, 1);

    // External field / option / child entity: no fake `0 instances with/choosing`, reports ExternalNotSearched.
    for target in ["Remote.status", "Remote.status.open", "Remote.Child", "Remote.Child.label"] {
        let imp = impact::run(&ctx, target, false).expect(target);
        assert!(imp.notes.contains(&Note::ExternalNotSearched { entity: "Remote".into() }), "{target} notes: {:?}", imp.notes);
        assert!(imp.instances.is_none(), "{target} must not emit fake 0-count instance list: {:?}", imp.instances);
    }

    // Local entity referenced by external entity: notes ExternalIncomingNotIndexed.
    let imp_target = impact::run(&ctx, "Target", false).expect("impact Target");
    assert!(imp_target.notes.contains(&Note::ExternalIncomingNotIndexed { entity: "Remote".into() }), "notes: {:?}", imp_target.notes);
}

#[test]
fn unparsed_instances_surface_unreadable_places_note_for_all_impact_targets() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 파싱 실패 테스트
}

entity Item (항목) {
  summary 항목
  identity 항목
  repository yaml
  status (상태) choice {
    open (열림)
  }
  entity Sub (하위) {
    summary 하위
    identity 하위
    name (이름) text
  }
}
"#,
    );
    write(root, "adm_instances/Item/broken.yaml", "status: [unclosed\n");

    let ctx = ctx_for(root);
    for target in ["Item", "Item.status", "Item.status.open", "Item.Sub"] {
        let imp = impact::run(&ctx, target, false).expect(target);
        assert!(imp.notes.contains(&Note::UnreadablePlaces { count: 1 }), "{target} notes: {:?}", imp.notes);
    }
}

#[test]
fn multiline_body_value_renders_as_single_list_line_without_breaking_structure() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 멀티라인 출력 테스트
}

entity Note (메모) {
  summary 메모
  identity 메모
  repository markdown {
    body content
  }
  title (제목) text required
  content (본문) text
}
"#,
    );
    let long_tail = "가".repeat(130);
    write(root, "adm_instances/Note/n1.md", &format!("---\ntitle: 테스트\n---\n## content\n첫째 줄\n둘째 줄\n{long_tail}\n"));

    let ctx = ctx_for(root);
    let imp = impact::run(&ctx, "Note.content", false).expect("impact Note.content");

    // JSON keeps the full original value.
    let val = imp.instances.as_ref().expect("instances")[0].addresses[0].value.as_deref().expect("value");
    assert!(val.contains('\n'), "JSON value should keep raw text: {val:?}");

    // Text rendering folds line breaks onto one list line and truncates long values with `…`.
    let text = render::impact(&imp);
    let item_lines: Vec<&str> = text.lines().filter(|l| l.starts_with("- Note/n1")).collect();
    assert_eq!(item_lines.len(), 1, "rendered output:\n{text}");
    assert!(item_lines[0].contains("첫째 줄 둘째 줄"), "line: {}", item_lines[0]);
    assert!(item_lines[0].contains('…'), "long value should be truncated: {}", item_lines[0]);
    assert!(item_lines[0].ends_with("· adm_instances/Note/n1.md"), "line: {}", item_lines[0]);
}

#[test]
fn id_where_brace_literal_multiline_choice_nested_and_decl_error_edges() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    write(
        root,
        ".adm/model.adm",
        r#"model m (모델) {
  summary 엣지 테스트
}

entity Bank (은행) {
  summary 은행
  identity 은행
  repository yaml
}

entity Order (주문) {
  summary 주문
  identity 주문
  repository markdown {
    body summary
  }
  summary (요약) text
  note (메모) text
  payment (결제) choice {
    card (카드) {
      issuer (발급사) ref Bank {
        description 카드 발급사
      }
      last4 (끝자리) text
    }
  }
  entity Line (항목) {
    summary 항목
    identity 항목
    summary (항목요약) text
  }
  invariant """
    첫 줄

    (괄호) Bank 확인
  """
  spec Edge (엣지) {
    criteria 엣지
    where {
      id = Bank/kb
      Line.id = Bank/kb
      note = foo {
      payment.card.issuer = Bank/kb
      payment.card.last4 = 1234
    }
  }
  method a (에이) {
    skill .adm/skills/shared
  }
  method b (비) {
    skill .adm/skills/shared/
  }
}
"#,
    );
    write(root, ".adm/skills/shared/SKILL.md", "---\nname: shared\ndescription: Bank 공유 스킬\n---\n");

    let ctx = ctx_for(root);

    // `id = Bank/kb` and `Line.id = Bank/kb` are NOT ref mentions for `Bank` or `Bank/kb`.
    let imp_bank = impact::run(&ctx, "Bank", false).expect("impact Bank");
    let bank_decls: Vec<&str> = imp_bank.declarations.iter().map(|m| m.text.as_str()).collect();
    assert!(bank_decls.contains(&"issuer (발급사) ref Bank"), "block brace stripped on field: {bank_decls:?}");
    assert!(bank_decls.contains(&"payment.card.issuer = Bank/kb"), "choice sub-field ref where: {bank_decls:?}");
    assert!(!bank_decls.contains(&"id = Bank/kb"), "id where falsely matched Bank: {bank_decls:?}");
    assert!(!bank_decls.contains(&"Line.id = Bank/kb"), "Line.id where falsely matched Bank: {bank_decls:?}");

    // Multiline invariant line number and deduplicated normalized skill path.
    let inv_hit = imp_bank.candidates.iter().find(|m| m.text.contains("(괄호) Bank 확인")).expect("multiline candidate");
    assert_eq!(inv_hit.line, 35, "exact multiline line number");
    let skill_hits: Vec<_> = imp_bank.candidates.iter().filter(|m| m.file == ".adm/skills/shared/SKILL.md").collect();
    assert_eq!(skill_hits.len(), 1, "normalized skill path should not duplicate: {skill_hits:?}");

    // `Line.id` still matches `Order.Line`.
    let imp_line = impact::run(&ctx, "Order.Line", false).expect("impact Order.Line");
    assert!(imp_line.declarations.iter().any(|m| m.text == "Line.id = Bank/kb"), "decls: {:?}", imp_line.declarations);

    // `note = foo {` preserves trailing `{`.
    let imp_note = impact::run(&ctx, "Order.note", false).expect("impact Order.note");
    assert_eq!(imp_note.declarations.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(), vec!["note = foo {"]);

    // `choice` option & sub-field declarations.
    let imp_card = impact::run(&ctx, "Order.payment.card", false).expect("impact Order.payment.card");
    let card_decls: Vec<&str> = imp_card.declarations.iter().map(|m| m.text.as_str()).collect();
    assert!(card_decls.contains(&"payment.card.issuer = Bank/kb"), "{card_decls:?}");
    assert!(card_decls.contains(&"payment.card.last4 = 1234"), "{card_decls:?}");

    // Nested `Order.Line.summary` does not match root `body summary`.
    let imp_line_summary = impact::run(&ctx, "Order.Line.summary", false).expect("impact Order.Line.summary");
    assert!(imp_line_summary.declarations.is_empty(), "nested summary matched root body: {:?}", imp_line_summary.declarations);

    // `Bank/kb` matches only the ref `where`, not `id`/`Line.id`.
    let imp_kb = impact::run(&ctx, "Bank/kb", false).expect("impact Bank/kb");
    assert_eq!(imp_kb.declarations.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(), vec!["payment.card.issuer = Bank/kb"]);
}
