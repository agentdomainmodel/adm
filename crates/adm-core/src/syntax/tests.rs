use super::*;

fn ok(src: &str) -> File {
    match parse(src, ".adm/model.adm") {
        Ok(p) => p.file,
        Err(d) => panic!("unexpected error: {}", d.line_text()),
    }
}

fn err(src: &str) -> String {
    match parse(src, ".adm/model.adm") {
        Ok(_) => panic!("expected an error"),
        Err(d) => d.line_text(),
    }
}

const HEAD: &str = "model m (M) {\n  summary s\n}\n";

fn entity(body: &str) -> EntityBlock {
    let f = ok(&format!("{HEAD}entity E (이) {{\n{body}\n}}\n"));
    match f.items.into_iter().next() {
        Some(TopItem::Entity(e)) => e,
        _ => panic!("no entity"),
    }
}

#[test]
fn text_slot_vs_field_head() {
    let e = entity("  summary (요약) text\n  identity (주)한빛상사와 맺은 납품 계약 하나");
    assert_eq!(e.fields.len(), 1);
    assert_eq!(e.fields[0].key.value, "summary");
    assert_eq!(e.identity[0].value, "(주)한빛상사와 맺은 납품 계약 하나");
}

#[test]
fn description_paren_text_in_field_block() {
    let e = entity("  code (코드) text {\n    description (선택) 예약 시 받은 할인 코드\n  }");
    assert_eq!(e.fields[0].descriptions[0].value, "(선택) 예약 시 받은 할인 코드");
}

#[test]
fn choice_with_options_and_sub_fields() {
    let e = entity("  pay (결제) choice required {\n    card (카드) {\n      last4 (끝 네 자리) text\n    }\n    onsite (현장)\n  }");
    let f = &e.fields[0];
    assert_eq!(f.required, 1);
    assert_eq!(f.options.len(), 2);
    assert_eq!(f.options[0].fields[0].key.value, "last4");
}

#[test]
fn ref_with_alternatives_and_upstream() {
    let e = entity("  to (대상) ref A|B | home.Email many");
    match &e.fields[0].ty {
        TypeExpr::Ref(t) => assert_eq!(t.iter().map(|w| w.value.as_str()).collect::<Vec<_>>(), ["A", "B", "home.Email"]),
        _ => panic!(),
    }
    assert_eq!(e.fields[0].many, 1);
}

#[test]
fn title_with_nested_parens() {
    let e = entity("  amount (금액 (KRW)) number");
    assert_eq!(e.fields[0].title.value, "금액 (KRW)");
}

#[test]
fn multiline_text_strips_closing_indent() {
    let e = entity("  identity \"\"\"\n    first\n\n      second # not a comment\n    \"\"\"");
    assert_eq!(e.identity[0].value, "first\n\n  second # not a comment");
}

#[test]
fn multiline_summary_is_an_error() {
    assert!(err("model m (M) {\n  summary \"\"\"\n  x\n  \"\"\"\n}\n").contains("one line"));
}

#[test]
fn activity_blocks_for_op_method_and_service() {
    let f = ok(&format!(
        "{HEAD}entity E (이) {{\n  repository external {{\n    id 메일 id\n    op get (메일 읽기) {{\n      run python3 .adm/get.py\n      description 메일 하나\n    }}\n    op search (검색) {{\n      skill .adm/skills/search\n    }}\n  }}\n  method sync (동기화) {{\n    run .adm/scripts/sync.sh\n    description 동기화한다\n  }}\n}}\nservice batch (일괄) {{\n  run .adm/scripts/batch.sh\n}}\n"
    ));
    let TopItem::Entity(e) = &f.items[0] else { panic!() };
    let op = &e.repositories[0].ops[0];
    assert_eq!(op.runs[0].value, "python3 .adm/get.py");
    assert_eq!(op.descriptions.len(), 1);
    assert_eq!(e.repositories[0].ops[1].skills[0].value, ".adm/skills/search");
    assert_eq!(e.methods[0].runs[0].value, ".adm/scripts/sync.sh");
    let TopItem::Service(s) = &f.items[1] else { panic!() };
    assert_eq!(s.runs[0].value, ".adm/scripts/batch.sh");
}

#[test]
fn header_skill_and_run_are_syntax_errors() {
    assert!(err(&format!("{HEAD}service s (스) skill .adm/skills/s\n")).contains("syntax-error"));
    assert!(err(&format!("{HEAD}entity E (이) {{\n  method m (메) skill .adm/skills/m\n}}\n")).contains("syntax-error"));
    assert!(
        err(&format!("{HEAD}entity E (이) {{\n  repository external {{\n    op get (읽기) run ls\n  }}\n}}\n")).contains("syntax-error")
    );
}

#[test]
fn where_conditions() {
    let e = entity(
        "  spec S (스) {\n    criteria c\n    where {\n      Day.date >= 2026-05-01\n      note = 두 낱말 값\n      plan absent\n    }\n  }",
    );
    let w = &e.specs[0].wheres[0];
    assert_eq!(w.conditions.len(), 3);
    assert_eq!(w.conditions[1].value.as_deref(), Some("두 낱말 값"));
    assert_eq!(w.conditions[2].op, CmpOp::Absent);
}

#[test]
fn where_operator_needs_spaces() {
    assert!(
        err(&format!("{HEAD}entity E (이) {{\n  spec S (스) {{\n    criteria c\n    where {{\n      a=b\n    }}\n  }}\n}}\n"))
            .contains("syntax-error")
    );
}

#[test]
fn unknown_keyword_is_a_syntax_error() {
    let msg = err(&format!("{HEAD}entity E (이) {{\n  colour red\n}}\n"));
    assert!(msg.starts_with("error .adm/model.adm:5:3 syntax-error"), "{msg}");
}

#[test]
fn unclosed_block() {
    assert!(err(&format!("{HEAD}entity E (이) {{\n  summary s\n")).contains("not closed"));
}

#[test]
fn medium_limits_repository_items() {
    assert!(err(&format!("{HEAD}entity E (이) {{\n  repository yaml {{\n    body notes\n  }}\n}}\n")).contains("repository yaml"));
}

#[test]
fn comments_anywhere_and_hash_in_text() {
    let e = entity("  # comment\n    # indented comment\n  summary 글 # 이것도 글");
    assert_eq!(e.summary[0].value, "글 # 이것도 글");
}

#[test]
fn leading_quote_warns() {
    let p = parse(&format!("{HEAD}entity E (이) {{\n  summary \"quoted\"\n}}\n"), "f").expect("parse");
    assert_eq!(p.warnings[0].code, "text-leading-quote");
}

#[test]
fn choice_block_rejects_a_field_line() {
    assert!(err(&format!("{HEAD}entity E (이) {{\n  s (상태) choice {{\n    a (가) text\n  }}\n}}\n")).contains("option block"));
}

#[test]
fn description_option_in_choice() {
    let e = entity("  kind (종류) choice {\n    description (설명)\n  }");
    assert_eq!(e.fields[0].options[0].key.value, "description");
}

#[test]
fn removed_v01_constructs_are_collected_without_stopping_parse() {
    let src = r#"model m (모델) {
  summary s
  upstream home ../home
}

policy Shared (공유) {
  summary s
  rule """
    } inside multiline text must not close the block
    """
  rationale r
}

use home.Contact
use home.Email {
  policy Local (로컬) {
    summary s
    rule r
    rationale r
  }
}

entity E (이) {
  summary s
  identity i
  repository yaml
  use Shared
  to (대상) ref home.Contact
}
"#;
    let f = ok(src);
    assert_eq!(f.removed.len(), 5);
    assert_eq!(f.removed[0].kind, RemovedKind::Upstream);
    assert_eq!(f.removed[1].kind, RemovedKind::SharedPolicy);
    assert_eq!(f.removed[2].kind, RemovedKind::TopUse);
    assert_eq!(f.removed[3].kind, RemovedKind::TopUse);
    assert_eq!(f.removed[4].kind, RemovedKind::EntityUse);
    assert_eq!(f.items.len(), 1);
}

#[test]
fn removed_skip_block_handles_tricky_prose_and_headers_and_field_keys() {
    let src = r#"model m (모델) {
  summary s
  upstream home ../dir-ending-with-{
}

policy Shared (공유) {
  summary 블록 머리는 한 칸 띄우고 {
  rule 여러 줄은 이렇게 시작한다 """
  rationale r
}

policy {
  summary bare-open
}

use home.Email{
  method m (메) {
    description 설명 끝 {
  }
}

entity E (이) {
  summary s
  identity i
  repository yaml
  use Shared{
  upstream (원격 저장소) text
  policy (정책 메모) text
  use (사용법) text
}
"#;
    let f = ok(src);
    assert_eq!(f.removed.len(), 5);
    assert_eq!(f.removed[0].kind, RemovedKind::Upstream);
    assert_eq!(f.removed[1].kind, RemovedKind::SharedPolicy);
    assert_eq!(f.removed[2].kind, RemovedKind::SharedPolicy);
    assert_eq!(f.removed[3].kind, RemovedKind::TopUse);
    assert_eq!(f.removed[4].kind, RemovedKind::EntityUse);
    let TopItem::Entity(e) = &f.items[0] else { panic!("expected entity") };
    let keys: Vec<&str> = e.fields.iter().map(|f| f.key.value.as_str()).collect();
    assert_eq!(keys, ["upstream", "policy", "use"]);
}
