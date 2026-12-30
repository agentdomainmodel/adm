//! Performance budgets. Run with:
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

/// Median of `RUNS` timings of `f`; prints it against the budget and records a miss.
const RUNS: usize = 5;

struct Budgets(Vec<String>);

impl Budgets {
    fn time<T>(&mut self, label: &str, budget_ms: Option<u64>, mut f: impl FnMut() -> T) -> T {
        let mut times = Vec::new();
        let mut last = None;
        for _ in 0..RUNS {
            // The previous result is dropped before the clock starts (an index closes its WAL then).
            drop(last.take());
            let t = Instant::now();
            let v = f();
            times.push(t.elapsed());
            last = Some(v);
        }
        times.sort();
        let d = times[RUNS / 2];
        let ms = d.as_secs_f64() * 1000.0;
        match budget_ms {
            Some(b) if d > Duration::from_millis(b) => {
                println!("{label:<44} {ms:>8.1} ms  (budget {b} ms) OVER");
                self.0.push(format!("{label}: {ms:.1} ms > {b} ms"));
            }
            Some(b) => println!("{label:<44} {ms:>8.1} ms  (budget {b} ms) ok"),
            None => println!("{label:<44} {ms:>8.1} ms  (reference)"),
        }
        last.expect("ran")
    }
}

#[test]
#[ignore]
fn budgets() {
    let root = std::env::temp_dir().join("adm-perf-10k");
    if !root.join("adm_instances/Note/n-9999.yaml").exists() {
        build(&root);
    }
    let mut b = Budgets(Vec::new());
    let cache = std::env::temp_dir().join("adm-perf-cache");
    let opts = LoadOptions { cache_dir: Some(cache.clone()), ..Default::default() };
    let model = Model::load(&root, &opts).expect("model");
    let db = adm_core::index::cache_path(&model).expect("cache path");
    // A whole call: rebuild, then close (the WAL is checkpointed into the file when the index closes).
    let reparsed = b.time("full rebuild (10k yaml)", Some(1000), || {
        let _ = std::fs::remove_file(&db);
        for suffix in ["-wal", "-shm"] {
            let mut s = db.as_os_str().to_os_string();
            s.push(suffix);
            let _ = std::fs::remove_file(std::path::PathBuf::from(s));
        }
        Index::open(&model).expect("index").reparsed
    });
    assert_eq!(reparsed, N);
    let ix = b.time("stat comparison, nothing changed", Some(30), || Index::open(&model).expect("index"));
    assert_eq!(ix.reparsed, 0);
    drop(ix);
    let ctx = Context::new(root.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache.clone()));
    let world = adm_core::command::world::World::open(&model).expect("world");
    use adm_core::command::search::SearchArgs;
    let mut search = |label: &str, args: SearchArgs| {
        // Most of the candidates match: every one is judged on its canonical form.
        let r = adm_core::command::search::search(&ctx, &world, &args).expect("search");
        let budget = if r.total * 2 > N { 40 } else { 20 };
        let r = b.time(label, Some(budget), || adm_core::command::search::search(&ctx, &world, &args).expect("search"));
        println!("{:<44} {} matches", "", r.total);
    };
    search("search --pattern 경매 (literal, FTS)", SearchArgs { pattern: Some("경매".into()), ..Default::default() });
    search("search --pattern obs123 (literal, selective)", SearchArgs { pattern: Some("obs123".into()), ..Default::default() });
    search("search --pattern 'obs12[0-9]4' (regex)", SearchArgs { pattern: Some("obs12[0-9]4".into()), ..Default::default() });
    search("search --where 'score = 42'", SearchArgs { wheres: vec!["score = 42".into()], ..Default::default() });
    search("search --where 'title = 노트 77 obs77'", SearchArgs { wheres: vec!["title = 노트 77 obs77".into()], ..Default::default() });
    search(
        "search --where 'day >= 2026-12-01' --count",
        SearchArgs { wheres: vec!["day >= 2026-12-01".into()], count: true, ..Default::default() },
    );
    b.time("search, end to end (open + stat + search)", None, || {
        adm_core::command::search::run(&ctx, &SearchArgs { pattern: Some("obs123".into()), ..Default::default() }).expect("search")
    });
    b.time("brief (index up to date)", Some(50), || adm_core::command::brief::run(&ctx).expect("brief"));
    let r = b.time("check (everything)", None, || {
        adm_core::command::check::run(&ctx, &adm_core::command::check::CheckArgs::default()).expect("check")
    });
    assert_eq!(r.errors, 0);
    // One jsonl line of about 7 MB: positions are found in linear time (it took 37 s, M8 S3).
    let items: Vec<String> = (0..400_000).map(|i| format!("\"값 {i}\"")).collect();
    let line = format!("{{\"id\":\"big\",\"tags\":[{}]}}", items.join(","));
    assert!(line.len() > 3_000_000);
    b.time("one jsonl line of 3+ MB, parsed", Some(1000), || adm_core::media::json::parse(&line, 1).is_ok());

    // 8,000-line jsonl + 1 appended line incremental reindex (was 3.6 s due to O(N^2) FTS delete).
    let jroot = std::env::temp_dir().join("adm-perf-jsonl-8k");
    let _ = std::fs::remove_dir_all(&jroot);
    std::fs::create_dir_all(jroot.join(".adm")).expect("dir");
    std::fs::create_dir_all(jroot.join("adm_instances")).expect("dir");
    std::fs::write(
        jroot.join(".adm/model.adm"),
        "model perf (성능) {\n  summary 성능\n}\n\nentity Log (기록) {\n  summary 기록\n  identity 기록\n  repository jsonl\n  text (내용) text required\n}\n",
    )
    .expect("model");
    let mut base = String::new();
    for i in 0..8_000 {
        base.push_str(&format!("{{\"id\":\"l-{i}\",\"text\":\"관측 기록 {i} obs{i}\"}}\n"));
    }
    std::fs::write(jroot.join("adm_instances/Log.jsonl"), &base).expect("jsonl");
    let jmodel = Model::load(&jroot, &opts).expect("jmodel");
    let _ = Index::open(&jmodel).expect("initial jsonl index");
    let mut seq = 0usize;
    b.time("jsonl 8k + 1 line reindex", Some(1000), || {
        seq += 1;
        let appended = format!("{base}{{\"id\":\"extra-{seq}\",\"text\":\"새로 추가 {seq}\"}}\n");
        std::fs::write(jroot.join("adm_instances/Log.jsonl"), &appended).expect("append");
        Index::open(&jmodel).expect("reindex")
    });
    let _ = std::fs::remove_dir_all(&jroot);
    let _ = std::fs::remove_dir_all(&cache);

    assert!(b.0.is_empty(), "over budget:\n{}", b.0.join("\n"));
}
