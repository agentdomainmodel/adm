//! Performance budgets (`impl/architecture.md` 6). Run with:
//! `cargo test --release -p adm --test perf -- --ignored --nocapture`

use adm_core::command::{Anchor, Context};
use adm_core::index::Index;
use adm_core::model::{LoadOptions, Model};
use std::time::{Duration, Instant};

const N: usize = 10_000;

const MODEL: &str = "model perf (성능) {
  summary 성능 예산을 잰다.
}

entity Note (노트) {
  summary 노트 하나
  identity 노트 하나
  repository yaml
  title (제목) text required
  status (상태) choice {
    open (열림)
    done (끝)
  }
  score (점수) number
  day (날짜) date
  body (본문) text
  tags (꼬리표) text many
}
";

const WORDS: &[&str] = &[
    "관측",
    "색인",
    "경매",
    "에이전트가",
    "모델을",
    "세우고",
    "조사의",
    "결과",
    "adm",
    "index",
    "Rust",
    "확인했다",
    "주제어",
    "참조",
    "검색",
    "프로바이더",
    "세션",
    "hook",
    "MCP",
    "판단",
];

fn build(root: &std::path::Path) {
    let _ = std::fs::remove_dir_all(root);
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::create_dir_all(root.join("adm_instances/Note")).expect("dir");
    std::fs::write(root.join(".adm/model.adm"), MODEL).expect("model");
    let mut rng: u64 = 7;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    for i in 0..N {
        let body: Vec<&str> = (0..110).map(|_| WORDS[(next() % WORDS.len() as u64) as usize]).collect();
        let doc = format!(
            "title: 노트 {i} obs{i}\nstatus: {}\nscore: {}\nday: 2026-{:02}-{:02}\nbody: |\n  {}\ntags: [t{}, 공통]\n",
            if i % 3 == 0 { "done" } else { "open" },
            i % 100,
            i % 12 + 1,
            i % 28 + 1,
            body.join(" "),
            i % 50
        );
        std::fs::write(root.join(format!("adm_instances/Note/n-{i}.yaml")), doc).expect("write");
    }
}

fn time<T>(label: &str, budget_ms: u64, f: impl FnOnce() -> T) -> (T, Duration) {
    let t = Instant::now();
    let v = f();
    let d = t.elapsed();
    let mark = if d <= Duration::from_millis(budget_ms) { "ok" } else { "OVER" };
    println!("{label:<44} {:>8.1} ms  (budget {budget_ms} ms) {mark}", d.as_secs_f64() * 1000.0);
    (v, d)
}

#[test]
#[ignore]
fn budgets() {
    let root = std::env::temp_dir().join("adm-perf-10k");
    if !root.join("adm_instances/Note/n-9999.yaml").exists() {
        build(&root);
    }
    let _ = std::fs::remove_file(root.join(".adm/index.db"));
    let model = Model::load(&root, &LoadOptions::default()).expect("model");
    let (ix, _) = time("full rebuild (10k yaml)", 1000, || Index::open(&model).expect("index"));
    assert_eq!(ix.reparsed, N);
    drop(ix);
    let (ix, _) = time("stat comparison, nothing changed", 30, || Index::open(&model).expect("index"));
    assert_eq!(ix.reparsed, 0);
    drop(ix);
    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let world = adm_core::command::world::World::open(&model).expect("world");
    let search = |label: &str, args: adm_core::command::search::SearchArgs| {
        let (r, _) = time(label, 20, || adm_core::command::search::search(&ctx, &world, &args).expect("search"));
        println!("{:<44} {} matches", "", r.total);
    };
    use adm_core::command::search::SearchArgs;
    search("search --pattern 경매 (literal, FTS)", SearchArgs { pattern: Some("경매".into()), ..Default::default() });
    search("search --pattern obs123 (literal, selective)", SearchArgs { pattern: Some("obs123".into()), ..Default::default() });
    search("search --pattern 'obs12[0-9]4' (regex)", SearchArgs { pattern: Some("obs12[0-9]4".into()), ..Default::default() });
    search("search --where 'score = 42'", SearchArgs { wheres: vec!["score = 42".into()], ..Default::default() });
    search("search --where 'title = 노트 77 obs77'", SearchArgs { wheres: vec!["title = 노트 77 obs77".into()], ..Default::default() });
    search(
        "search --where 'day >= 2026-12-01' --count",
        SearchArgs { wheres: vec!["day >= 2026-12-01".into()], count: true, ..Default::default() },
    );
    let (_, _) = time("search, end to end (open + stat + search)", 60, || {
        adm_core::command::search::run(&ctx, &SearchArgs { pattern: Some("obs123".into()), ..Default::default() }).expect("search")
    });
    let (_, _) = time("brief (index up to date)", 50, || adm_core::command::brief::run(&ctx).expect("brief"));
    let (r, _) = time("check (everything)", 5000, || {
        adm_core::command::check::run(&ctx, &adm_core::command::check::CheckArgs::default()).expect("check")
    });
    assert_eq!(r.errors, 0);
}
