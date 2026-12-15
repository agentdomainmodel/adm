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
  }
}
";

fn setup() -> (Model, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "adm-query-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("t").replace("::", "-")
    ));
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

fn matches(m: &Model, e: &CEnt, conds: &[&str]) -> bool {
    let conds: Vec<Cond> = conds.iter().map(|c| Cond::parse(c).expect("cond")).collect();
    judge(m.entity("Trip").expect("Trip"), e, &conds).matched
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
    let j = judge(m.entity("Trip").expect("Trip"), &e, &conds);
    assert!(!j.matched);
    assert!(j.incomparable);
    let _ = std::fs::remove_dir_all(dir);
}
