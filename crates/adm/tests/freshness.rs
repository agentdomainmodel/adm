//! Open-write freshness and upstream index rules (`spec/03` 0·1·3), exercised by editing files between calls.

use adm_core::command::{Anchor, Context, read, search};
use std::path::{Path, PathBuf};

fn root(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("adm-fresh-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(p.join(".adm")).expect("dir");
    p
}

fn write(p: &Path, rel: &str, text: &str) {
    let f = p.join(rel);
    std::fs::create_dir_all(f.parent().expect("parent")).expect("dir");
    std::fs::write(f, text).expect("write");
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
    let p = root("writes");
    write(&p, ".adm/model.adm", MODEL);
    write(&p, "adm_instances/Note/a.yaml", "text: 첫 관측\n");
    write(&p, "adm_instances/Log.jsonl", "{\"id\":\"l-1\",\"text\":\"기록 하나\"}\n");
    let ctx = Context::new(p.clone(), Anchor::Explicit, None);
    assert_eq!(find(&ctx, "관측"), ["Note/a"]);
    assert_eq!(std::fs::read_to_string(p.join(".adm/.gitignore")).expect("gitignore"), "index.db\nindex.db-wal\nindex.db-shm\n");
    // Change, add, remove files: the next call sees all of it.
    write(&p, "adm_instances/Note/a.yaml", "text: 바뀐 글\n");
    write(&p, "adm_instances/Note/b.yaml", "text: 새 관측\n");
    assert_eq!(find(&ctx, "관측"), ["Note/b"]);
    std::fs::remove_file(p.join("adm_instances/Note/b.yaml")).expect("rm");
    assert!(find(&ctx, "관측").is_empty());
    // jsonl: an edit in the middle with an append in the same write is not missed (`spec/03` 1.4).
    write(&p, "adm_instances/Log.jsonl", "{\"id\":\"l-1\",\"text\":\"고친 기록\"}\n{\"id\":\"l-2\",\"text\":\"덧붙인 기록\"}\n");
    assert_eq!(read_text(&ctx, "Log/l-2"), "덧붙인 기록");
    assert_eq!(read_text(&ctx, "Log/l-1"), "고친 기록");
    // Removing the index loses nothing: it is rebuilt from the files.
    std::fs::remove_file(p.join(".adm/index.db")).expect("rm index");
    assert_eq!(find(&ctx, "기록"), ["Log/l-1", "Log/l-2"]);
    // A declaration change rebuilds the index against the new declaration.
    write(&p, ".adm/model.adm", &MODEL.replace("text (글) text\n}\n\nentity Log", "text (글) text\n  extra (덧) text\n}\n\nentity Log"));
    write(&p, "adm_instances/Note/c.yaml", "text: 셋째\nextra: 덧붙임\n");
    assert_eq!(find(&ctx, "덧붙임"), ["Note/c"]);
    let _ = std::fs::remove_dir_all(p);
}

#[cfg(unix)]
#[test]
fn read_only_upstream_is_read_in_memory() {
    use std::os::unix::fs::PermissionsExt;
    let up = root("upstream");
    write(&up, ".adm/model.adm", MODEL);
    write(&up, "adm_instances/Note/shared.yaml", "text: 공유 관측\n");
    let own = root("own");
    write(&own, ".adm/model.adm", &format!("model own (내 모델) {{\n  summary s\n  upstream home {}\n}}\n\nuse home.Note\n", up.display()));
    std::fs::set_permissions(up.join(".adm"), std::fs::Permissions::from_mode(0o555)).expect("chmod");
    let ctx = Context::new(own.clone(), Anchor::Explicit, None);
    assert_eq!(find(&ctx, "관측"), ["home.Note/shared"]);
    assert!(!up.join(".adm/index.db").exists(), "no write into a read-only upstream");
    std::fs::set_permissions(up.join(".adm"), std::fs::Permissions::from_mode(0o755)).expect("chmod");
    // A writable upstream keeps its own index; the own index holds no copy of it (`spec/03` 3).
    assert_eq!(find(&ctx, "관측"), ["home.Note/shared"]);
    assert!(up.join(".adm/index.db").exists());
    let _ = std::fs::remove_dir_all(up);
    let _ = std::fs::remove_dir_all(own);
}

#[test]
fn concurrent_callers_do_not_duplicate_rows() {
    let p = root("concurrent");
    write(&p, ".adm/model.adm", MODEL);
    for i in 0..200 {
        write(&p, &format!("adm_instances/Note/n-{i}.yaml"), &format!("text: 관측 {i}\n"));
    }
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let p = p.clone();
            std::thread::spawn(move || {
                let ctx = Context::new(p, Anchor::Explicit, None);
                find(&ctx, "관측").len()
            })
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().expect("thread"), 200);
    }
    let ctx = Context::new(p.clone(), Anchor::Explicit, None);
    let args = search::SearchArgs { values: Some("text".into()), ..Default::default() };
    let r = search::run(&ctx, &args).expect("search");
    assert_eq!(r.values.expect("values").iter().map(|v| v.count).sum::<usize>(), 200, "each value once");
    let _ = std::fs::remove_dir_all(p);
}

/// A broken `index.db` is removed and built again, not replaced by an in-memory index on every call
/// (`spec/03` 0, `D117`).
#[test]
fn a_broken_index_is_rebuilt_on_disk() {
    let p = root("broken");
    write(&p, ".adm/model.adm", MODEL);
    for i in 0..300 {
        write(&p, &format!("adm_instances/Note/n-{i}.yaml"), &format!("text: 메모 {i} 관측\n"));
    }
    // Files older than the time unit of indexing, so a fresh index trusts their fingerprints (`D115`).
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let ctx = Context::new(p.clone(), Anchor::Explicit, None);
    let model = || adm_core::model::Model::load(&p, &Default::default()).expect("model");
    assert_eq!(find(&ctx, "메모 7 ").len(), 1);
    let db = p.join(".adm/index.db");
    // Garbage bytes, then a file cut to a third: each time the next call rebuilds the file once.
    let full = std::fs::read(&db).expect("db");
    for broken in [b"not a database at all, just bytes".repeat(200), full[..full.len() / 3].to_vec()] {
        let _ = std::fs::remove_file(p.join(".adm/index.db-wal"));
        let _ = std::fs::remove_file(p.join(".adm/index.db-shm"));
        std::fs::write(&db, &broken).expect("break");
        assert_eq!(find(&ctx, "메모 7 ").len(), 1);
        let again = adm_core::index::Index::open(&model()).expect("open");
        assert_eq!(again.reparsed, 0, "the rebuilt index is on disk and fresh");
        assert!(std::fs::read(&db).expect("db").starts_with(b"SQLite format 3\0"));
    }
    let _ = std::fs::remove_dir_all(p);
}

/// `spec/03` 1.2 (`D115`): a file changed within the same time unit as its indexing, with the same size and
/// time stamp, is read again; a time stamp before 1970 is still a fingerprint.
#[test]
fn same_second_edits_and_old_time_stamps() {
    let p = root("racy");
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
    let ctx = Context::new(p.clone(), Anchor::Explicit, None);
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
    let _ = std::fs::remove_dir_all(p);
}

/// `where` equality on a text longer than the lookup index holds (256 bytes) is narrowed by FTS and still
/// judged exactly (`impl/architecture.md` 6, M8 S3).
#[test]
fn long_text_equality_still_matches() {
    let p = root("long-eq");
    write(&p, ".adm/model.adm", MODEL);
    let long = "긴 글 ".repeat(60) + "끝";
    write(&p, "adm_instances/Note/a.yaml", &format!("text: {long}\n"));
    write(&p, "adm_instances/Note/b.yaml", &format!("text: {long} 다름\n"));
    let ctx = Context::new(p.clone(), Anchor::Explicit, None);
    let args = search::SearchArgs { wheres: vec![format!("text = {long}")], sort: Some(search::Sort::Id), ..Default::default() };
    let found: Vec<String> = search::run(&ctx, &args).expect("search").results.into_iter().map(|h| h.address).collect();
    assert_eq!(found, ["Note/a"]);
    let _ = std::fs::remove_dir_all(p);
}
