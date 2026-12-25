use super::*;
use crate::model::{LoadOptions, Model};
use crate::value::raw::{At, Raw};

const MODEL: &str = "model t (T) {
  summary s
}

entity Trip (여행) {
  summary s
  identity i
  repository yaml
  status (상태) choice {
    planning (계획)
    done (끝)
  }
  budget (예산) number
  tags (꼬리표) text many
  dates (날짜들) date many
  contact (연락처) group {
    email (이메일) text
    phone (전화) text
  }
  meta (메타) group {
    label (라벨) text
    inner (안쪽) group {
      note (메모) text
    }
    kind (종류) choice {
      a (에이) {
        detail (세부) text
      }
      b (비)
    }
  }
  payment (결제수단) choice {
    card (카드) {
      last4 (끝네자리) text
      bank (은행) group {
        code (코드) text
      }
    }
    cash (현금)
  }
  travelers (동행) group many {
    name (이름) text
    age (나이) number
  }
  payments (결제) choice many {
    card (카드) {
      amount (금액) number
    }
    cash (현금)
  }
  entity Day (일차) {
    summary s
    identity i
    date (날짜) date
    plan (계획) text
    entity Stop (경유지) {
      summary s
      identity i
      place (장소) text
    }
  }
}
";

fn setup() -> (Model, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "adm-query-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("t").replace("::", "-")
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(".adm")).expect("dir");
    std::fs::write(dir.join(".adm/model.adm"), MODEL).expect("write");
    (Model::load(&dir, &LoadOptions::default()).expect("model"), dir)
}

fn inst(m: &Model, yaml: &str) -> CEnt {
    let raw = Raw::from(crate::media::yaml::parse(yaml, 0).expect("yaml"));
    let mut it = crate::value::canon::Interp::new("t");
    let e = it.entity(m.entity("Trip").expect("Trip"), &raw, At::default());
    assert!(it.diags.is_empty(), "{:?}", it.diags);
    e
}

fn matches_id(m: &Model, id: &str, e: &CEnt, conds: &[&str]) -> bool {
    let conds: Vec<Cond> = conds.iter().map(|c| Cond::parse(c).expect("cond")).collect();
    judge(m.entity("Trip").expect("Trip"), id, e, &conds).matched
}

fn matches(m: &Model, e: &CEnt, conds: &[&str]) -> bool {
    matches_id(m, "trip-1", e, conds)
}

const TRIP: &str = "status: planning
budget: 2000000
tags: [가족, 봄]
travelers:
  - name: 김하나
    age: 30
  - name: 박둘
    age: 7
payments:
  - card:
      amount: 50000
  - cash
Day:
  day-1:
    date: 2026-05-03T10:00
    plan: 도착
  day-2:
    date: 2026-05-09
";

#[test]
fn scalars_and_choice() {
    let (m, dir) = setup();
    let e = inst(&m, TRIP);
    assert!(matches(&m, &e, &["status = planning", "budget >= 2000000", "budget < 3000000"]));
    assert!(!matches(&m, &e, &["status = done"]));
    assert!(matches(&m, &e, &["status != done"]));
    let empty = inst(&m, "tags: []\n");
    assert!(matches(&m, &empty, &["status != done"]), "`!=` holds on an empty field");
    assert!(matches(&m, &empty, &["status absent", "tags absent", "Day absent"]));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn same_element_for_structured_paths() {
    let (m, dir) = setup();
    let e = inst(&m, TRIP);
    assert!(matches(&m, &e, &["Day.date >= 2026-05-01", "Day.date <= 2026-05-03"]), "date-only compares the written date");
    assert!(!matches(&m, &e, &["Day.date >= 2026-05-04", "Day.plan exists"]), "the same day must satisfy both");
    assert!(matches(&m, &e, &["Day.plan absent"]), "day-2 has no plan");
    assert!(matches(&m, &e, &["travelers.name = 박둘", "travelers.age < 10"]));
    assert!(!matches(&m, &e, &["travelers.name = 김하나", "travelers.age < 10"]));
    assert!(matches(&m, &e, &["payments = card", "payments.card.amount >= 10000"]));
    assert!(!matches(&m, &e, &["payments = cash", "payments.card.amount >= 10000"]));
    assert!(!matches(&m, &e, &["payments != card"]), "`!=` on a list means not in the list");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn scalar_many() {
    let (m, dir) = setup();
    let e = inst(&m, TRIP);
    assert!(matches(&m, &e, &["tags = 가족", "tags = 봄"]));
    assert!(!matches(&m, &e, &["tags = 여름"]));
    assert!(matches(&m, &e, &["tags != 여름"]));
    assert!(!matches(&m, &e, &["tags != 봄"]));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn date_offsets_do_not_mix() {
    let (m, dir) = setup();
    let e = inst(&m, TRIP);
    let conds = vec![Cond::parse("Day.date < 2026-05-03T12:00+09:00").expect("cond")];
    let j = judge(m.entity("Trip").expect("Trip"), "trip-1", &e, &conds);
    assert!(!j.matched);
    assert!(j.incomparable);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn container_existence_premise_across_all_structures() {
    let (m, dir) = setup();
    let empty = inst(&m, "status: planning\n");
    // Absent single group: sub-field absent and != are both false; parent absent is true.
    assert!(matches(&m, &empty, &["contact absent"]));
    assert!(!matches(&m, &empty, &["contact.email absent"]));
    assert!(!matches(&m, &empty, &["contact.email != a@b.c"]));
    // Present single group with one empty sub-field: absent and != hold on that open slot.
    let partial_group = inst(&m, "contact:\n  phone: 010-1234\n");
    assert!(matches(&m, &partial_group, &["contact.email absent"]));
    assert!(matches(&m, &partial_group, &["contact.email != a@b.c"]));
    assert!(!matches(&m, &partial_group, &["contact.phone absent"]));
    // Nested group: outer genuinely present (via sibling label), inner absent -> inner sub-field absent/!= are false.
    let nested_absent = inst(&m, "meta:\n  label: ok\n");
    assert!(matches(&m, &nested_absent, &["meta exists", "meta.inner absent"]));
    assert!(!matches(&m, &nested_absent, &["meta.inner.note absent"]));
    assert!(!matches(&m, &nested_absent, &["meta.inner.note != hi"]));
    // Choice inside group: outer group present, choice absent or different branch -> sub-field absent/!= are false.
    assert!(!matches(&m, &nested_absent, &["meta.kind.a.detail absent"]));
    let nested_choice_b = inst(&m, "meta:\n  kind: b\n");
    assert!(!matches(&m, &nested_choice_b, &["meta.kind.a.detail absent"]));
    let nested_choice_a = inst(&m, "meta:\n  kind: a\n");
    assert!(matches(&m, &nested_choice_a, &["meta.kind.a.detail absent"]));
    // Group inside choice: chosen branch present, nested group absent -> sub-field absent/!= are false.
    let card_no_bank = inst(&m, "payment:\n  card:\n    last4: '0482'\n");
    assert!(matches(&m, &card_no_bank, &["payment.card.bank absent"]));
    assert!(!matches(&m, &card_no_bank, &["payment.card.bank.code absent"]));
    assert!(!matches(&m, &card_no_bank, &["payment.card.bank.code != kb"]));
    // Single choice absent or different branch -> branch sub-field absent/!= are false.
    assert!(!matches(&m, &empty, &["payment.card.last4 absent"]));
    assert!(!matches(&m, &empty, &["payment.card.last4 != 0482"]));
    let cash = inst(&m, "payment: cash\n");
    assert!(!matches(&m, &cash, &["payment.card.last4 absent"]));
    assert!(!matches(&m, &cash, &["payment.card.last4 != 0482"]));
    // Selected branch with empty sub-field -> absent/!= hold.
    let card_empty = inst(&m, "payment: card\n");
    assert!(matches(&m, &card_empty, &["payment.card.last4 absent"]));
    assert!(matches(&m, &card_empty, &["payment.card.last4 != 0482"]));
    // Choice many: other branch must not satisfy card sub-field absent/!=.
    let cash_only = inst(&m, "payments:\n  - cash\n");
    assert!(!matches(&m, &cash_only, &["payments.card.amount absent"]));
    assert!(!matches(&m, &cash_only, &["payments.card.amount != 100"]));
    let with_empty_card = inst(&m, "payments:\n  - cash\n  - card\n");
    assert!(matches(&m, &with_empty_card, &["payments.card.amount absent"]));
    assert!(matches(&m, &with_empty_card, &["payments.card.amount != 100"]));
    // Group many and child Entity absent -> sub-field absent/!= are false.
    assert!(!matches(&m, &empty, &["travelers.name absent"]));
    assert!(!matches(&m, &empty, &["travelers.name != kim"]));
    assert!(!matches(&m, &empty, &["Day.plan absent"]));
    assert!(!matches(&m, &empty, &["Day.id != day-1"]));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn date_many_ne_handles_incomparable_offsets() {
    let (m, dir) = setup();
    let decl = m.entity("Trip").expect("Trip");
    let cond = vec![Cond::parse("dates != 2026-05-03T10:00+09:00").expect("cond")];

    // Local datetime cannot be compared to offset -> unmatched + incomparable.
    let local_only = inst(&m, "dates: [2026-05-03T10:00]\n");
    let j = judge(decl, "t1", &local_only, &cond);
    assert!(!j.matched);
    assert!(j.incomparable);

    // Mixed local + non-equal offset -> still uncertain -> unmatched + incomparable.
    let mixed_uncertain = inst(&m, "dates: [2026-05-03T10:00, 2026-05-04T10:00+09:00]\n");
    let j = judge(decl, "t2", &mixed_uncertain, &cond);
    assert!(!j.matched);
    assert!(j.incomparable);

    // Mixed local + definitely equal offset -> definitively false (not incomparable).
    let mixed_equal = inst(&m, "dates: [2026-05-03T10:00, 2026-05-03T10:00+09:00]\n");
    let j = judge(decl, "t3", &mixed_equal, &cond);
    assert!(!j.matched);
    assert!(!j.incomparable);

    // Comparable non-equal offset -> matches.
    let diff = inst(&m, "dates: [2026-05-04T10:00+09:00]\n");
    let j = judge(decl, "t4", &diff, &cond);
    assert!(j.matched);
    assert!(!j.incomparable);

    // Empty list -> matches (`!=` on list is ¬∃).
    let empty = inst(&m, "dates: []\n");
    let j = judge(decl, "t5", &empty, &cond);
    assert!(j.matched);
    assert!(!j.incomparable);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn id_and_child_id_conditions_and_projection() {
    let (m, dir) = setup();
    let decl = m.entity("Trip").expect("Trip");
    let e = inst(&m, TRIP);
    assert!(matches_id(&m, "osaka-2026", &e, &["id = osaka-2026"]));
    assert!(!matches_id(&m, "osaka-2026", &e, &["id != osaka-2026"]));
    assert!(matches_id(&m, "osaka-2026", &e, &["id != jeju"]));
    assert!(matches_id(&m, "osaka-2026", &e, &["Day.id = day-1", "Day.plan = 도착"]));
    assert!(!matches_id(&m, "osaka-2026", &e, &["Day.id = day-2", "Day.plan exists"]));
    assert!(matches_id(&m, "osaka-2026", &e, &["Day.id != day-1", "Day.plan absent"]));

    // `id` only supports `=` and `!=`.
    assert!(crate::model::path::check_condition(decl, "id", CmpOp::Eq, Some("a")).is_ok());
    assert!(crate::model::path::check_condition(decl, "id", CmpOp::Ne, Some("a")).is_ok());
    assert!(crate::model::path::check_condition(decl, "id", CmpOp::Exists, None).is_err());
    assert!(crate::model::path::check_condition(decl, "id", CmpOp::Absent, None).is_err());
    assert!(crate::model::path::check_condition(decl, "Day.id", CmpOp::Gt, Some("day-1")).is_err());

    // Projection (`--show`).
    let proj = |p: &str| {
        let r = crate::model::path::resolve_query(decl, p).expect(p);
        project("osaka-2026", &e, &r)
    };
    assert_eq!(proj("id"), serde_json::json!("osaka-2026"));
    assert_eq!(proj("budget"), serde_json::json!(2000000));
    assert_eq!(proj("status"), serde_json::json!("planning"));
    assert_eq!(proj("contact.email"), serde_json::Value::Null);
    assert_eq!(proj("tags"), serde_json::json!(["가족", "봄"]));
    assert_eq!(proj("Day.id"), serde_json::json!(["day-1", "day-2"]));
    assert_eq!(proj("payments.card.amount"), serde_json::json!([50000]));

    // 2-level nested child Entity `Day.Stop.id`.
    let nested = inst(
        &m,
        "Day:\n  day-1:\n    Stop:\n      namba:\n        place: 난바\n      umeda:\n        place: 우메다\n  day-2:\n    date: 2026-05-04\n",
    );
    assert!(matches_id(&m, "osaka", &nested, &["Day.Stop.id = umeda", "Day.Stop.place = 우메다"]));
    assert!(!matches_id(&m, "osaka", &nested, &["Day.Stop.id = namba", "Day.Stop.place = 우메다"]));
    assert!(matches_id(&m, "osaka", &nested, &["Day.Stop.id != namba"]));
    let r_stop = crate::model::path::resolve_query(decl, "Day.Stop.id").expect("Day.Stop.id");
    assert_eq!(project("osaka", &nested, &r_stop), serde_json::json!(["namba", "umeda"]));
    let _ = std::fs::remove_dir_all(dir);
}

fn inst_with_invalid(m: &Model, yaml: &str) -> (CEnt, Vec<crate::value::canon::InvalidSlot>) {
    let mut diags = Vec::new();
    let (data, slots, _) = crate::instance::card_from_text_with_invalid(m.entity("Trip").expect("Trip"), yaml, "t.yaml", &mut diags);
    (data, slots)
}

#[test]
fn invalid_values_never_false_match_and_respect_and_order() {
    let (m, dir) = setup();
    let decl = m.entity("Trip").expect("Trip");
    let eval = |yaml: &str, cs: &[&str]| {
        let (e, slots) = inst_with_invalid(&m, yaml);
        let conds: Vec<Cond> = cs.iter().map(|s| Cond::parse(s).expect("cond")).collect();
        judge_with_invalid(decl, "t1", &e, &slots, &conds)
    };

    // Scalar type-mismatch: `budget: "500"` must not match `absent`, `!=`, `=`, or `>`.
    for q in ["budget = 500", "budget != 500", "budget absent", "budget exists", "budget > 100"] {
        let j = eval("status: planning\nbudget: \"500\"\n", &[q]);
        assert!(!j.matched && j.invalid, "{q}: {j:?}");
    }
    // Unrelated valid field matches cleanly without invalid flag.
    let j = eval("status: planning\nbudget: \"500\"\n", &["status = planning"]);
    assert!(j.matched && !j.invalid, "{j:?}");

    // AND order-independence: definitively false sibling suppresses `invalid`.
    let j1 = eval("status: planning\nbudget: \"500\"\n", &["status = done", "budget = 500"]);
    let j2 = eval("status: planning\nbudget: \"500\"\n", &["budget = 500", "status = done"]);
    assert!(!j1.matched && !j1.invalid, "{j1:?}");
    assert!(!j2.matched && !j2.invalid, "{j2:?}");

    // Group whose only sub-field is invalid collapses to absent in CEnt, but must NOT match `contact absent`.
    let j = eval("contact:\n  phone: [1, 2]\n", &["contact absent"]);
    assert!(!j.matched && j.invalid, "{j:?}");
    let j = eval("contact:\n  phone: [1, 2]\n", &["contact.phone != 010"]);
    assert!(!j.matched && j.invalid, "{j:?}");

    // Choice with unknown option must not match `payment absent` or `payment.card.last4 absent`.
    let j = eval("payment: ghost\n", &["payment absent"]);
    assert!(!j.matched && j.invalid, "{j:?}");
    let j = eval("payment: ghost\n", &["payment.card.last4 absent"]);
    assert!(!j.matched && j.invalid, "{j:?}");

    // Many scalar with one valid and one invalid item: `=` on valid matches, `!=` on valid is definitively false,
    // `=`/`!=` on another value is uncertain (`invalid`).
    let j = eval("tags: [가족, [bad]]\n", &["tags = 가족"]);
    assert!(j.matched && !j.invalid, "{j:?}");
    let j = eval("tags: [가족, [bad]]\n", &["tags != 가족"]);
    assert!(!j.matched && !j.invalid, "{j:?}");
    let j = eval("tags: [가족, [bad]]\n", &["tags = 봄"]);
    assert!(!j.matched && j.invalid, "{j:?}");
    let j = eval("tags: [가족, [bad]]\n", &["tags != 봄"]);
    assert!(!j.matched && j.invalid, "{j:?}");
    let j = eval("tags: [[bad]]\n", &["tags absent"]);
    assert!(!j.matched && j.invalid, "{j:?}");

    // Many struct: surviving element with invalid sub-field must not match sub-field `absent`/`!=`.
    let j = eval("payments:\n  - card:\n      amount: \"bad\"\n", &["payments.card.amount absent"]);
    assert!(!j.matched && j.invalid, "{j:?}");
    let j = eval("payments:\n  - card:\n      amount: \"bad\"\n", &["payments.card.amount != 100"]);
    assert!(!j.matched && j.invalid, "{j:?}");

    // Child entity: one valid child + one child with invalid field.
    let yaml = "Day:\n  day-1:\n    plan: 도착\n  day-2:\n    plan: [bad]\n";
    let j = eval(yaml, &["Day.plan = 도착"]);
    assert!(j.matched && !j.invalid, "{j:?}");
    let j = eval(yaml, &["Day.plan absent"]);
    assert!(!j.matched && j.invalid, "{j:?}");
    let j = eval(yaml, &["Day.plan != 도착"]);
    assert!(!j.matched && j.invalid, "{j:?}");

    // Many date range comparisons: order-independent when one range is definitively false.
    let j1 = eval("dates: [2026-01-01T10:00+09:00]\n", &["dates >= 2026-01-01T00:00", "dates <= 2025-12-31"]);
    let j2 = eval("dates: [2026-01-01T10:00+09:00]\n", &["dates <= 2025-12-31", "dates >= 2026-01-01T00:00"]);
    assert!(!j1.matched && !j1.incomparable, "{j1:?}");
    assert!(!j2.matched && !j2.incomparable, "{j2:?}");

    // Surviving value with slot_invalid (e.g. duplicate markdown section): `=` on surviving matches,
    // `=` on other or `!=` on other marks `invalid`.
    let e_ok = inst(&m, "status: planning\n");
    let dup_slots = vec![crate::value::canon::InvalidSlot { child_path: String::new(), field_path: "status".into() }];
    let c_eq_hit = vec![Cond::parse("status = planning").expect("cond")];
    let c_eq_miss = vec![Cond::parse("status = done").expect("cond")];
    let c_ne_hit = vec![Cond::parse("status != done").expect("cond")];
    let c_ne_miss = vec![Cond::parse("status != planning").expect("cond")];
    assert!(judge_with_invalid(decl, "t1", &e_ok, &dup_slots, &c_eq_hit).matched);
    let jm = judge_with_invalid(decl, "t1", &e_ok, &dup_slots, &c_eq_miss);
    assert!(!jm.matched && jm.invalid, "{jm:?}");
    let jn = judge_with_invalid(decl, "t1", &e_ok, &dup_slots, &c_ne_hit);
    assert!(!jn.matched && jn.invalid, "{jn:?}");
    let jnf = judge_with_invalid(decl, "t1", &e_ok, &dup_slots, &c_ne_miss);
    assert!(!jnf.matched && !jnf.invalid, "{jnf:?}");

    let _ = std::fs::remove_dir_all(dir);
}
