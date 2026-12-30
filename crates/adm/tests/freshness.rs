//! Open-write freshness, external user-cache isolation, and zero-mutation rules.

mod common;

use adm_core::command::{Anchor, Context, read, search};
use adm_core::index::cache_path;
use adm_core::model::{LoadOptions, Model};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Create a fresh workspace holding a model root (`model/`) and an isolated cache root (`cache/`).
fn sandbox(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!("adm-fresh-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let model = base.join("model");
    let cache = base.join("cache");
    std::fs::create_dir_all(model.join(".adm")).expect("model dir");
    (base, model, cache)
}

fn write(p: &Path, rel: &str, text: &str) {
    let f = p.join(rel);
    std::fs::create_dir_all(f.parent().expect("parent")).expect("dir");
    std::fs::write(f, text).expect("write");
}

fn snapshot_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).expect("read_dir").flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let p = entry.path();
            let rel = p.strip_prefix(base).expect("strip").to_string_lossy().into_owned();
            let ft = entry.file_type().expect("ft");
            if ft.is_dir() {
                out.insert(format!("{rel}/"), Vec::new());
                walk(base, &p, out);
            } else {
                out.insert(rel, std::fs::read(&p).expect("read"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

const MODEL: &str = "model m (모델) {\n  summary s\n}\n\nentity Note (메모) {\n  summary s\n  identity i\n  repository yaml\n  text (글) text\n}\n\nentity Log (기록) {\n  summary s\n  identity i\n  repository jsonl\n  text (글) text\n}\n";

fn find(ctx: &Context, pattern: &str) -> Vec<String> {
    let args = search::SearchArgs { pattern: Some(pattern.into()), sort: Some(search::Sort::Id), all: true, ..Default::default() };
    search::run(ctx, &args).expect("search").results.into_iter().map(|h| h.address).collect()
}

fn read_text(ctx: &Context, address: &str) -> String {
    let args = read::ReadArgs { address: address.into(), inside: None, depth: read::Depth::N(1), offset: 0, limit: None, all: false };
    read::run(ctx, &args).map(|r| r.data["text"].as_str().unwrap_or_default().to_string()).unwrap_or_else(|e| e.code)
}

#[test]
fn writes_show_up_on_the_next_call() {
    let (base, p, cache) = sandbox("writes");
    write(&p, ".adm/model.adm", MODEL);
    write(&p, "adm_instances/Note/a.yaml", "text: 첫 관측\n");
    write(&p, "adm_instances/Log.jsonl", "{\"id\":\"l-1\",\"text\":\"기록 하나\"}\n");
    let ctx = Context::new(p.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache.clone()));
    assert_eq!(find(&ctx, "관측"), ["Note/a"]);
    // Never creates `.adm/.gitignore` or `.adm/index.db` inside the model root.
    assert!(!p.join(".adm/.gitignore").exists(), "adm must not create .adm/.gitignore");
    assert!(!p.join(".adm/index.db").exists(), "adm must not create .adm/index.db");
    let opts = LoadOptions { cache_dir: Some(cache.clone()), ..Default::default() };
    let db = cache_path(&Model::load(&p, &opts).expect("model")).expect("cache path");
    assert!(db.exists(), "derived cache written under cache_dir");

    // Change, add, remove files: the next call sees all of it.
    write(&p, "adm_instances/Note/a.yaml", "text: 바뀐 글\n");
    write(&p, "adm_instances/Note/b.yaml", "text: 새 관측\n");
    assert_eq!(find(&ctx, "관측"), ["Note/b"]);
    std::fs::remove_file(p.join("adm_instances/Note/b.yaml")).expect("rm");
    assert!(find(&ctx, "관측").is_empty());
    // jsonl: an edit in the middle with an append in the same write is not missed.
    write(&p, "adm_instances/Log.jsonl", "{\"id\":\"l-1\",\"text\":\"고친 기록\"}\n{\"id\":\"l-2\",\"text\":\"덧붙인 기록\"}\n");
    assert_eq!(read_text(&ctx, "Log/l-2"), "덧붙인 기록");
    assert_eq!(read_text(&ctx, "Log/l-1"), "고친 기록");
    // Removing the derived cache loses nothing: it is rebuilt from the files.
    std::fs::remove_file(&db).expect("rm index");
    assert_eq!(find(&ctx, "기록"), ["Log/l-1", "Log/l-2"]);
    assert!(db.exists(), "derived cache rebuilt under cache_dir");
    // A declaration change rebuilds the index against the new declaration.
    write(&p, ".adm/model.adm", &MODEL.replace("text (글) text\n}\n\nentity Log", "text (글) text\n  extra (덧) text\n}\n\nentity Log"));
    write(&p, "adm_instances/Note/c.yaml", "text: 셋째\nextra: 덧붙임\n");
    assert_eq!(find(&ctx, "덧붙임"), ["Note/c"]);
    assert!(!p.join(".adm/.gitignore").exists());
    assert!(!p.join(".adm/index.db").exists());
    let _ = std::fs::remove_dir_all(base);
}

#[cfg(unix)]
#[test]
fn read_only_model_uses_external_cache_and_unwritable_cache_falls_back_to_memory() {
    use std::os::unix::fs::PermissionsExt;
    let (base, ro, cache) = sandbox("readonly");
    write(&ro, ".adm/model.adm", MODEL);
    write(&ro, "adm_instances/Note/shared.yaml", "text: 공유 관측\n");
    std::fs::set_permissions(ro.join(".adm"), std::fs::Permissions::from_mode(0o555)).expect("chmod model");

    // 1. A read-only model root still benefits from a writable external cache directory.
    let ctx = Context::new(ro.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache.clone()));
    assert_eq!(find(&ctx, "관측"), ["Note/shared"]);
    assert!(!ro.join(".adm/index.db").exists(), "no write into .adm/");
    let opts = LoadOptions { cache_dir: Some(cache.clone()), ..Default::default() };
    let db = cache_path(&Model::load(&ro, &opts).expect("model")).expect("cache path");
    assert!(db.exists(), "external cache works even for read-only model roots");

    // 2. An unwritable cache directory (e.g., strict sandbox) falls back transparently to in-memory SQLite.
    let ro_cache = base.join("ro-cache");
    std::fs::create_dir_all(&ro_cache).expect("ro-cache");
    std::fs::set_permissions(&ro_cache, std::fs::Permissions::from_mode(0o555)).expect("chmod cache");
    let ctx_ro_cache = Context::new(ro.clone(), Anchor::Explicit, None).with_cache_dir(Some(ro_cache.clone()));
    assert_eq!(find(&ctx_ro_cache, "관측"), ["Note/shared"]);
    assert!(!ro_cache.join("index").exists(), "no write into read-only cache dir");

    std::fs::set_permissions(&ro_cache, std::fs::Permissions::from_mode(0o755)).expect("chmod cache back");
    assert_eq!(find(&ctx_ro_cache, "관측"), ["Note/shared"]);
    let opts_ro = LoadOptions { cache_dir: Some(ro_cache.clone()), ..Default::default() };
    assert!(cache_path(&Model::load(&ro, &opts_ro).expect("model")).expect("db").exists());

    std::fs::set_permissions(ro.join(".adm"), std::fs::Permissions::from_mode(0o755)).expect("chmod model back");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn concurrent_callers_do_not_duplicate_rows() {
    let (base, p, cache) = sandbox("concurrent");
    write(&p, ".adm/model.adm", MODEL);
    for i in 0..200 {
        write(&p, &format!("adm_instances/Note/n-{i}.yaml"), &format!("text: 관측 {i}\n"));
    }
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let p = p.clone();
            let cache = cache.clone();
            std::thread::spawn(move || {
                let ctx = Context::new(p, Anchor::Explicit, None).with_cache_dir(Some(cache));
                find(&ctx, "관측").len()
            })
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().expect("thread"), 200);
    }
    let ctx = Context::new(p.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache));
    let args = search::SearchArgs { values: Some("text".into()), ..Default::default() };
    let r = search::run(&ctx, &args).expect("search");
    assert_eq!(r.values.expect("values").iter().map(|v| v.count).sum::<usize>(), 200, "each value once");
    assert!(!p.join(".adm/index.db").exists());
    assert!(!p.join(".adm/.gitignore").exists());
    let _ = std::fs::remove_dir_all(base);
}

/// A broken cache DB is removed and built again, not replaced by an in-memory index on every call.
#[test]
fn a_broken_index_is_rebuilt_on_disk() {
    let (base, p, cache) = sandbox("broken");
    write(&p, ".adm/model.adm", MODEL);
    for i in 0..300 {
        write(&p, &format!("adm_instances/Note/n-{i}.yaml"), &format!("text: 메모 {i} 관측\n"));
    }
    // Files older than the time unit of indexing, so a fresh index trusts their fingerprints.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let ctx = Context::new(p.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache.clone()));
    let opts = LoadOptions { cache_dir: Some(cache.clone()), ..Default::default() };
    let model = || Model::load(&p, &opts).expect("model");
    assert_eq!(find(&ctx, "메모 7 ").len(), 1);
    let db = cache_path(&model()).expect("cache path");
    let sidecar = |suffix: &str| {
        let mut s = db.as_os_str().to_os_string();
        s.push(suffix);
        PathBuf::from(s)
    };
    // Garbage bytes, then a file cut to a third: each time the next call rebuilds the file once.
    let full = std::fs::read(&db).expect("db");
    for broken in [b"not a database at all, just bytes".repeat(200), full[..full.len() / 3].to_vec()] {
        let _ = std::fs::remove_file(sidecar("-wal"));
        let _ = std::fs::remove_file(sidecar("-shm"));
        std::fs::write(&db, &broken).expect("break");
        assert_eq!(find(&ctx, "메모 7 ").len(), 1);
        let again = adm_core::index::Index::open(&model()).expect("open");
        assert_eq!(again.reparsed, 0, "the rebuilt index is on disk and fresh");
        assert!(std::fs::read(&db).expect("db").starts_with(b"SQLite format 3\0"));
    }
    let _ = std::fs::remove_dir_all(base);
}

/// A file changed within the same time unit as its indexing, with the same size and
/// time stamp, is read again; a time stamp before 1970 is still a fingerprint.
#[test]
fn same_second_edits_and_old_time_stamps() {
    let (base, p, cache) = sandbox("racy");
    write(&p, ".adm/model.adm", MODEL);
    // A file system with whole-second time stamps: every write gets the current second.
    let coarse = |f: &Path| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("now").as_secs();
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(now);
        std::fs::File::options().write(true).open(f).expect("open").set_modified(t).expect("set mtime");
    };
    let f = p.join("adm_instances/Note/a.yaml");
    write(&p, "adm_instances/Note/a.yaml", "text: 05-03\n");
    coarse(&f);
    let ctx = Context::new(p.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache));
    assert_eq!(find(&ctx, "05-03"), ["Note/a"]);
    // Same size and inode; within the same second the same mtime: only the time of indexing tells it may
    // have changed.
    std::fs::write(&f, "text: 05-04\n").expect("write");
    coarse(&f);
    assert_eq!(find(&ctx, "05-04"), ["Note/a"], "the index read the file again");
    // A time stamp before 1970.
    write(&p, "adm_instances/Note/old.yaml", "text: 옛 메모\n");
    let old = std::time::UNIX_EPOCH - std::time::Duration::from_secs(86_400 * 400);
    std::fs::File::options().write(true).open(p.join("adm_instances/Note/old.yaml")).expect("open").set_modified(old).expect("set");
    assert_eq!(read_text(&ctx, "Note/old"), "옛 메모");
    assert_eq!(find(&ctx, "옛 메모"), ["Note/old"]);
    let _ = std::fs::remove_dir_all(base);
}

/// `where` equality on a text longer than the lookup index holds (256 bytes) is narrowed by FTS and still
/// judged exactly (M8 S3).
#[test]
fn long_text_equality_still_matches() {
    let (base, p, cache) = sandbox("long-eq");
    write(&p, ".adm/model.adm", MODEL);
    let long = "긴 글 ".repeat(60) + "끝";
    write(&p, "adm_instances/Note/a.yaml", &format!("text: {long}\n"));
    write(&p, "adm_instances/Note/b.yaml", &format!("text: {long} 다름\n"));
    let ctx = Context::new(p.clone(), Anchor::Explicit, None).with_cache_dir(Some(cache));
    let args = search::SearchArgs { wheres: vec![format!("text = {long}")], sort: Some(search::Sort::Id), ..Default::default() };
    let found: Vec<String> = search::run(&ctx, &args).expect("search").results.into_iter().map(|h| h.address).collect();
    assert_eq!(found, ["Note/a"]);
    let _ = std::fs::remove_dir_all(base);
}

/// End-to-end CLI regression: check, brief, model, read, search, impact, export, and `.admaware`
/// lookups never create or modify any file inside the own model root, aware source model roots, or
/// declaration-only bundles—and declaration-only bundles do not even leave an on-disk cache file.
#[test]
fn read_and_check_commands_never_mutate_model_or_awareness_roots() {
    let base = std::env::temp_dir().join(format!("adm-fresh-zero-mutation-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let own = base.join("own");
    let upstream = base.join("upstream");
    let bundle = base.join("bundle");
    let cache = base.join("cache");

    write(&own, ".adm/model.adm", MODEL);
    write(&own, "adm_instances/Note/n-1.yaml", "text: local note\n");
    write(&own, ".admaware", "../upstream Note\n../upstream Note/u-1\n");

    write(&upstream, ".adm/model.adm", MODEL);
    write(&upstream, "adm_instances/Note/u-1.yaml", "text: upstream note\n");

    // Declaration-only bundle (0 file instances).
    write(&bundle, ".adm/model.adm", MODEL);

    let before_own = snapshot_tree(&own);
    let before_upstream = snapshot_tree(&upstream);
    let before_bundle = snapshot_tree(&bundle);

    let run_cli = |root: &Path, args: &[&str]| {
        let out = Command::new(common::adm())
            .env_remove("ADM_ROOT")
            .env("ADM_CACHE_DIR", &cache)
            .arg("--root")
            .arg(root)
            .args(args)
            .output()
            .expect("run adm");
        assert!(
            out.status.success(),
            "adm --root {} {:?} failed: stdout={} stderr={}",
            root.display(),
            args,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    };

    // Exercise declaration-only bundle first: no on-disk cache file should be created for 0 instances.
    run_cli(&bundle, &["check"]);
    run_cli(&bundle, &["brief"]);
    run_cli(&bundle, &["model", "Note"]);
    assert_eq!(snapshot_tree(&bundle), before_bundle, "bundle tree must stay untouched");
    assert!(!cache.join("index").exists(), "0-instance model must not create an on-disk cache DB");

    // Exercise all read/check commands on own model (which also evaluates `.admaware` against upstream).
    run_cli(&own, &["check"]);
    run_cli(&own, &["check", "Note/n-1"]);
    run_cli(&own, &["brief"]);
    run_cli(&own, &["model", "Note"]);
    run_cli(&own, &["read", "Note/n-1"]);
    run_cli(&own, &["search", "--pattern", "local"]);
    run_cli(&own, &["impact", "Note"]);
    run_cli(&own, &["export", "Note"]);

    assert_eq!(snapshot_tree(&own), before_own, "own model tree must stay untouched");
    assert_eq!(snapshot_tree(&upstream), before_upstream, "awareness source tree must stay untouched");

    // Cache files for `own` and `upstream` live exclusively under `ADM_CACHE_DIR/index/`.
    let opts = LoadOptions { cache_dir: Some(cache.clone()), ..Default::default() };
    assert!(cache_path(&Model::load(&own, &opts).expect("own")).expect("p").exists());
    assert!(cache_path(&Model::load(&upstream, &opts).expect("up")).expect("p").exists());
    assert!(!cache_path(&Model::load(&bundle, &opts).expect("bundle")).expect("p").exists());

    let _ = std::fs::remove_dir_all(base);
}

/// Legacy `.adm/index.db` and `.adm/.gitignore` files left by older `adm` versions do not break
/// `adm check` or `adm brief` and are left untouched by the engine.
#[test]
fn legacy_dot_adm_index_and_gitignore_are_ignored_non_destructively() {
    let (base, p, cache) = sandbox("legacy");
    write(&p, ".adm/model.adm", MODEL);
    write(&p, "adm_instances/Note/a.yaml", "text: legacy model\n");
    write(&p, ".adm/index.db", "not-touched-legacy-bytes");
    write(&p, ".adm/.gitignore", "index.db\nindex.db-wal\nindex.db-shm\n");

    let before = snapshot_tree(&p);
    let out = Command::new(common::adm())
        .env_remove("ADM_ROOT")
        .env("ADM_CACHE_DIR", &cache)
        .arg("--root")
        .arg(&p)
        .arg("check")
        .output()
        .expect("check");
    assert!(out.status.success(), "check failed: {}", String::from_utf8_lossy(&out.stdout));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("0 errors, 0 warnings"), "{stdout}");
    assert_eq!(snapshot_tree(&p), before, "legacy files inside .adm/ must remain untouched");

    let _ = std::fs::remove_dir_all(base);
}
