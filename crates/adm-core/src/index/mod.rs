//! `index.db`: a purely derived cache of the file instances (`spec/03` 0~2).
//!
//! Freshness comes from a one-level `stat` comparison on every open (`spec/03` 1.2).
//! The index narrows candidates; final judgments read the canonical form (`impl/architecture.md` 1).

use crate::diag::{Diagnostic, Severity};
use crate::instance::{self, Instance};
use crate::layout::Address;
use crate::media::json;
use crate::model::{Model, ir};
use crate::value::canon::{self, CEnt, Interp};
use crate::value::raw::At;
use rayon::prelude::*;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Bump when the tables or what goes in them change: every index rebuilds itself.
pub const FORMAT_VERSION: &str = "7";

#[derive(Debug, thiserror::Error)]
#[error("index: {message}")]
pub struct IndexError {
    message: String,
    code: Option<rusqlite::ErrorCode>,
}

impl From<rusqlite::Error> for IndexError {
    fn from(e: rusqlite::Error) -> Self {
        IndexError { code: e.sqlite_error_code(), message: e.to_string() }
    }
}

impl IndexError {
    /// The file is not an SQLite database or is damaged: remove it and build it again (`spec/03` 0).
    fn is_broken(&self) -> bool {
        matches!(self.code, Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt))
    }

    /// The index cannot be written here (a read-only upstream): an in-memory index serves (`spec/03` 3).
    fn is_unwritable(&self) -> bool {
        matches!(self.code, Some(rusqlite::ErrorCode::ReadOnly | rusqlite::ErrorCode::CannotOpen | rusqlite::ErrorCode::PermissionDenied))
    }
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS files(path TEXT PRIMARY KEY, entity TEXT NOT NULL, medium TEXT NOT NULL,
  mtime_ns INTEGER NOT NULL, size INTEGER NOT NULL, ino INTEGER NOT NULL, errors INTEGER NOT NULL,
  indexed_ns INTEGER NOT NULL, unindexed INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS instances(entity TEXT NOT NULL, id TEXT NOT NULL, path TEXT NOT NULL,
  line_no INTEGER, byte_offset INTEGER, byte_len INTEGER, mtime_ms INTEGER, broken INTEGER NOT NULL,
  data TEXT NOT NULL, unparsed INTEGER NOT NULL, PRIMARY KEY(entity, id));
CREATE TABLE IF NOT EXISTS field_values(entity TEXT NOT NULL, id TEXT NOT NULL, child_path TEXT NOT NULL,
  field_path TEXT NOT NULL, text_val TEXT NOT NULL, num_val REAL, path TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS refs(from_entity TEXT NOT NULL, from_id TEXT NOT NULL, from_path TEXT NOT NULL,
  field_path TEXT NOT NULL, to_upstream TEXT NOT NULL, to_entity TEXT NOT NULL, to_id TEXT NOT NULL,
  line INTEGER NOT NULL, col INTEGER NOT NULL, path TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS problems(path TEXT NOT NULL, line INTEGER NOT NULL, col INTEGER, severity TEXT NOT NULL,
  code TEXT NOT NULL, message TEXT NOT NULL);
CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5(tokens, entity UNINDEXED, id UNINDEXED, tokenize='ascii');
";

/// Secondary indexes: dropped around a full rebuild and made again after the bulk insert.
const INDEXES: &str = "
CREATE INDEX IF NOT EXISTS instances_path ON instances(path);
CREATE INDEX IF NOT EXISTS field_values_lookup ON field_values(entity, field_path, text_val);
CREATE INDEX IF NOT EXISTS field_values_id ON field_values(entity, id);
CREATE INDEX IF NOT EXISTS field_values_num ON field_values(entity, field_path, num_val) WHERE num_val IS NOT NULL;
CREATE INDEX IF NOT EXISTS refs_to ON refs(to_upstream, to_entity, to_id);
CREATE INDEX IF NOT EXISTS refs_from ON refs(from_entity, from_id);
CREATE INDEX IF NOT EXISTS refs_path ON refs(path);
CREATE INDEX IF NOT EXISTS problems_path ON problems(path);
";

const DROP_INDEXES: &str = "
DROP INDEX IF EXISTS instances_path; DROP INDEX IF EXISTS field_values_lookup; DROP INDEX IF EXISTS field_values_id;
DROP INDEX IF EXISTS field_values_num; DROP INDEX IF EXISTS refs_to; DROP INDEX IF EXISTS refs_from;
DROP INDEX IF EXISTS refs_path; DROP INDEX IF EXISTS problems_path;
";

/// Lowercase letter by letter, without the context rules of whole strings (a word-final `Σ` stays `σ`), and
/// `ς` as `σ`: the folding case-insensitive matching uses, so narrowing never drops a match (`spec/04` 2.4).
pub fn fold(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).map(|c| if c == 'ς' { 'σ' } else { c }).collect()
}

/// Overlapping two-character pieces of each letter-or-digit word, folded, each once (spike S3).
/// The index only narrows candidates, so presence is enough.
pub fn bigrams(s: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    bigrams_all(s).into_iter().filter(|b| seen.insert(b.clone())).collect()
}

fn bigrams_all(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in fold(s).split(|c: char| !c.is_alphanumeric()) {
        let cs: Vec<char> = word.chars().collect();
        if cs.len() == 1 {
            out.push(cs[0].to_string());
        }
        for w in cs.windows(2) {
            out.push(w.iter().collect());
        }
    }
    out
}

/// An FTS query for a literal: every two-character piece of its words; `None` when there is none.
pub fn fts_query(literal: &str) -> Option<String> {
    let mut toks = BTreeSet::new();
    for word in fold(literal).split(|c: char| !c.is_alphanumeric()) {
        let cs: Vec<char> = word.chars().collect();
        for w in cs.windows(2) {
            toks.insert(format!("\"{}\"", w.iter().collect::<String>()));
        }
    }
    (!toks.is_empty()).then(|| toks.into_iter().collect::<Vec<_>>().join(" AND "))
}

/// A file's stat fingerprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stat {
    mtime_ns: i64,
    size: i64,
    ino: i64,
}

/// Nanoseconds since 1970 of a time, negative before it (`spec/03` 1.2).
pub fn unix_ns(t: std::time::SystemTime) -> i64 {
    match t.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_nanos()).unwrap_or(i64::MAX),
        Err(e) => -i64::try_from(e.duration().as_nanos()).unwrap_or(i64::MAX),
    }
}

/// A file's fingerprint. `None` only when the file is gone; a time the system cannot give is
/// `i64::MIN`, which is never trusted (the file is read again).
fn stat(p: &Path) -> Option<Stat> {
    let m = match std::fs::metadata(p) {
        Ok(m) => m,
        Err(e) if crate::layout::absent(&e) => return None,
        // There but its fingerprint cannot be taken: track it untrusted, so reading it reports why (`D117`).
        Err(_) => return Some(Stat { mtime_ns: i64::MIN, size: -1, ino: 0 }),
    };
    let mtime_ns = m.modified().map(unix_ns).unwrap_or(i64::MIN);
    #[cfg(unix)]
    let ino = std::os::unix::fs::MetadataExt::ino(&m) as i64;
    #[cfg(not(unix))]
    let ino = 0;
    Some(Stat { mtime_ns, size: m.len() as i64, ino })
}

/// One instance file the declarations point at.
#[derive(Debug, Clone)]
struct Tracked {
    rel: String,
    entity: String,
    medium: String,
    stat: Stat,
}

/// The current instance files: one level per place (`spec/03` 1.1).
fn scan(m: &Model) -> Vec<Tracked> {
    let mut out = Vec::new();
    for e in m.root_entities() {
        let Some(r) = &e.repository else { continue };
        let Some(place) = &r.resolved_path else { continue };
        match r.medium.as_str() {
            "jsonl" => {
                // A symbolic link is refused by `adm check` and never read (`spec/02` 1.3, `D118`).
                let is_link = std::fs::symlink_metadata(m.root.join(place)).is_ok_and(|md| md.file_type().is_symlink());
                if is_link {
                    continue;
                }
                if let Some(st) = stat(&m.root.join(place)) {
                    out.push(Tracked { rel: place.clone(), entity: e.name.clone(), medium: r.medium.clone(), stat: st });
                }
            }
            "yaml" | "markdown" => {
                for rel in instance::card_files(m, place, instance::extension(&r.medium)) {
                    if let Some(st) = stat(&m.root.join(&rel)) {
                        out.push(Tracked { rel, entity: e.name.clone(), medium: r.medium.clone(), stat: st });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// What parsing one file gives the index.
struct Parsed {
    file: Tracked,
    instances: Vec<Instance>,
    problems: Vec<Diagnostic>,
    /// When the file was read: before this, its fingerprint described what was read.
    indexed_ns: i64,
    /// What could not be indexed: the file (unparsed card), or each `jsonl` line that gave no instance.
    unindexed: usize,
}

/// The longest text the `where` equality lookup index holds (bytes); longer ones are narrowed by FTS.
const LOOKUP_MAX_BYTES: usize = 256;

/// The time unit within which a same-size edit cannot be told apart by the fingerprint (`D115`).
const RACY_UNIT_NS: i64 = 1_000_000_000;

fn parse_file(m: &Model, t: &Tracked) -> Parsed {
    let indexed_ns = unix_ns(std::time::SystemTime::now());
    let Some(e) = m.entity(&t.entity) else {
        return Parsed { file: t.clone(), instances: vec![], problems: vec![], indexed_ns, unindexed: 0 };
    };
    let read = if t.medium == "jsonl" { instance::read_jsonl(m, e, &t.rel) } else { instance::read_card(m, e, &t.rel) };
    let unindexed = read.unread_lines.len() + read.instances.iter().filter(|i| i.unparsed).count();
    Parsed { file: t.clone(), instances: read.instances, problems: read.diags, indexed_ns, unindexed }
}

/// An opened, fresh index of one model.
pub struct Index {
    conn: Connection,
    /// The model's display prefix (upstream location) for problem files.
    prefix: String,
    /// Files whose rows were rebuilt by this open (for measurements and tests).
    pub reparsed: usize,
}

/// A stored instance row.
#[derive(Debug, Clone)]
pub struct Row {
    pub entity: String,
    pub id: String,
    pub path: String,
    pub line: Option<u32>,
    pub offset: Option<(u64, u64)>,
    pub mtime_ms: Option<i64>,
    pub broken: bool,
    pub data: String,
    pub unparsed: bool,
}

impl Row {
    /// Its file (and `jsonl` line), with the model's display prefix.
    pub fn place(&self, prefix: &str) -> crate::command::Location {
        crate::command::Location { file: format!("{prefix}{}", self.path), line: self.line, column: None }
    }

    /// The canonical form, read back through the declaration. Stored data the index cannot read back is
    /// an index fault, not an empty instance (`D117`).
    pub fn canonical(&self, decl: &ir::Entity) -> Result<CEnt, IndexError> {
        let raw = json::parse(&self.data, 1).map_err(|e| IndexError {
            message: format!("stored data of {}/{} cannot be read: {}", self.entity, self.id, e.message),
            code: None,
        })?;
        let mut it = Interp::new("");
        Ok(it.entity(decl, &raw, At { line: 1, col: 1 }))
    }
}

/// One stored `ref`.
#[derive(Debug, Clone)]
pub struct RefRow {
    pub from_entity: String,
    pub from_id: String,
    pub from_path: String,
    pub field_path: String,
    pub to: Address,
    pub line: u32,
    pub col: u32,
    pub path: String,
}

fn ensure_gitignore(root: &Path) {
    let p = root.join(".adm/.gitignore");
    if !p.exists() {
        let _ = std::fs::write(p, "index.db\nindex.db-wal\nindex.db-shm\n");
    }
}

impl Index {
    /// Open (or create) the model's index and bring it up to date. A broken `index.db` is removed and built
    /// again; a model root where the index cannot be written gets an in-memory index (`spec/03` 0·3, `D117`).
    pub fn open(m: &Model) -> Result<Index, IndexError> {
        let path = m.root.join(".adm/index.db");
        let mut rebuilt = false;
        loop {
            let attempt = Connection::open(&path).map_err(IndexError::from).and_then(|c| Self::start(c, m, true));
            match attempt {
                Ok(ix) => return Ok(ix),
                Err(e) if e.is_broken() && !rebuilt => {
                    for f in ["index.db", "index.db-wal", "index.db-shm"] {
                        let _ = std::fs::remove_file(m.root.join(".adm").join(f));
                    }
                    rebuilt = true;
                }
                Err(e) if e.is_unwritable() => return Self::start(Connection::open_in_memory()?, m, false),
                Err(e) => return Err(e),
            }
        }
    }

    fn start(conn: Connection, m: &Model, on_disk: bool) -> Result<Index, IndexError> {
        // Wait for other callers first: switching to WAL takes a lock they may hold.
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        if on_disk {
            // Switching a new file to WAL can fail at once with SQLITE_BUSY while another caller holds it
            // (the busy handler is not asked); try again until the same 10 s are up.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                match conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get::<_, String>(0)) {
                    Ok(_) => break,
                    Err(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy) && std::time::Instant::now() < deadline => {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            ensure_gitignore(&m.root);
        }
        conn.execute_batch("PRAGMA synchronous=NORMAL; PRAGMA temp_store=MEMORY;")?;
        // Schema set-up and format changes happen under the write lock: other callers may be here too.
        {
            conn.execute_batch("BEGIN IMMEDIATE")?;
            let tx = &conn;
            let set_up = (|| -> Result<(), IndexError> {
                tx.execute_batch("CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);")?;
                let format: Option<String> =
                    tx.query_row("SELECT value FROM meta WHERE key='format_version'", [], |r| r.get(0)).optional()?;
                if format.as_deref() != Some(FORMAT_VERSION) {
                    // Another format: drop everything; the tables are rebuilt from the files (`spec/03` 0).
                    tx.execute_batch(
                        "DROP TABLE IF EXISTS files; DROP TABLE IF EXISTS instances; DROP TABLE IF EXISTS field_values;
                         DROP TABLE IF EXISTS refs; DROP TABLE IF EXISTS problems; DROP TABLE IF EXISTS fts; DELETE FROM meta;",
                    )?;
                }
                tx.execute_batch(SCHEMA)?;
                tx.execute_batch(INDEXES)?;
                Ok(())
            })();
            if let Err(e) = set_up {
                let _ = tx.execute_batch("ROLLBACK");
                return Err(e);
            }
            tx.execute_batch("COMMIT")?;
        }
        let mut ix = Index { conn, prefix: m.prefix.clone(), reparsed: 0 };
        ix.sync(m)?;
        Ok(ix)
    }

    /// Stat comparison: re-read added and changed files, drop removed ones (`spec/03` 1.2).
    /// What changed since the index was last brought up to date.
    fn plan<'t>(conn: &Connection, m: &Model, current: &'t [Tracked]) -> Result<(bool, Vec<&'t Tracked>, Vec<String>), IndexError> {
        let meta = |k: &str| -> Result<Option<String>, IndexError> {
            Ok(conn.query_row("SELECT value FROM meta WHERE key=?", [k], |r| r.get(0)).optional()?)
        };
        let full = meta("format_version")?.as_deref() != Some(FORMAT_VERSION)
            || meta("adm_version")?.as_deref() != Some(crate::VERSION)
            || meta("model_fingerprint")?.as_deref() != Some(m.fingerprint.as_str());
        let mut stored: BTreeMap<String, Stat> = BTreeMap::new();
        let mut racy: BTreeSet<String> = BTreeSet::new();
        if !full {
            let mut st = conn.prepare("SELECT path, mtime_ns, size, ino, indexed_ns FROM files")?;
            let rows = st.query_map([], |r| {
                let stat = Stat { mtime_ns: r.get(1)?, size: r.get(2)?, ino: r.get(3)? };
                Ok((r.get::<_, String>(0)?, stat, r.get::<_, i64>(4)?))
            })?;
            for row in rows {
                let (p, s, indexed_ns) = row?;
                // Modified in the same second as it was indexed, or later: the fingerprint cannot tell
                // a same-size edit apart, so the file is read again (racy-git, `D115`).
                if s.mtime_ns == i64::MIN || s.mtime_ns.div_euclid(RACY_UNIT_NS) >= indexed_ns.div_euclid(RACY_UNIT_NS) {
                    racy.insert(p.clone());
                }
                stored.insert(p, s);
            }
        }
        let changed: Vec<&Tracked> = current.iter().filter(|t| stored.get(&t.rel) != Some(&t.stat) || racy.contains(&t.rel)).collect();
        let present: BTreeSet<&str> = current.iter().map(|t| t.rel.as_str()).collect();
        let removed: Vec<String> = stored.keys().filter(|p| !present.contains(p.as_str())).cloned().collect();
        Ok((full, changed, removed))
    }

    /// Stat comparison: re-read added and changed files, drop removed ones (`spec/03` 1.2).
    /// The decision is made again under the write lock, so concurrent callers never apply stale plans.
    fn sync(&mut self, m: &Model) -> Result<(), IndexError> {
        let current = scan(m);
        let (full, changed, removed) = Self::plan(&self.conn, m, &current)?;
        if !full && changed.is_empty() && removed.is_empty() {
            return Ok(());
        }
        if full {
            // A pure cache: a lost write only means a rebuild on the next call (`spec/03` 0).
            self.conn.execute_batch("PRAGMA synchronous=OFF;")?;
        }
        let tx = self.conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let (full, changed, removed) = Self::plan(&tx, m, &current)?;
        if !full && changed.is_empty() && removed.is_empty() {
            tx.commit()?;
            return Ok(());
        }
        let parsed: Vec<Parsed> = changed.par_iter().map(|t| parse_file(m, t)).collect();
        self.reparsed = parsed.len();
        if full {
            tx.execute_batch(DROP_INDEXES)?;
            tx.execute_batch(
                "DELETE FROM meta; DELETE FROM files; DELETE FROM instances; DELETE FROM field_values;
                 DELETE FROM refs; DELETE FROM problems; DELETE FROM fts;",
            )?;
            tx.execute(
                "INSERT INTO meta(key, value) VALUES ('format_version', ?), ('adm_version', ?), ('model_fingerprint', ?)",
                params![FORMAT_VERSION, crate::VERSION, m.fingerprint],
            )?;
        }
        {
            let mut del_files = tx.prepare("DELETE FROM files WHERE path=?")?;
            let mut del_inst = tx.prepare("DELETE FROM instances WHERE path=?")?;
            let mut del_vals = tx.prepare("DELETE FROM field_values WHERE entity=? AND id=?")?;
            let mut del_refs = tx.prepare("DELETE FROM refs WHERE path=?")?;
            let mut del_probs = tx.prepare("DELETE FROM problems WHERE path=?")?;
            let mut sel_fts = tx.prepare("SELECT entity, id FROM instances WHERE path=?")?;
            let mut del_fts = tx.prepare("DELETE FROM fts WHERE entity=? AND id=?")?;
            let gone = removed.iter().chain(changed.iter().map(|t| &t.rel));
            for p in gone {
                let ids: Vec<(String, String)> = sel_fts.query_map([p], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
                for (e, id) in ids {
                    del_fts.execute(params![e, id])?;
                    del_vals.execute(params![e, id])?;
                }
                del_files.execute([p])?;
                del_inst.execute([p])?;
                del_refs.execute([p])?;
                del_probs.execute([p])?;
            }
            let mut ins_file = tx.prepare("INSERT OR REPLACE INTO files VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")?;
            let mut ins_inst = tx.prepare("INSERT OR IGNORE INTO instances VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?;
            let mut ins_val = tx.prepare("INSERT INTO field_values VALUES (?, ?, ?, ?, ?, ?, ?)")?;
            let mut ins_ref = tx.prepare("INSERT INTO refs VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?;
            let mut ins_prob = tx.prepare("INSERT INTO problems VALUES (?, ?, ?, ?, ?, ?)")?;
            let mut ins_fts = tx.prepare("INSERT INTO fts(tokens, entity, id) VALUES (?, ?, ?)")?;
            for p in &parsed {
                let t = &p.file;
                ins_file.execute(params![
                    t.rel,
                    t.entity,
                    t.medium,
                    t.stat.mtime_ns,
                    t.stat.size,
                    t.stat.ino,
                    p.problems.len() as i64,
                    p.indexed_ns,
                    p.unindexed as i64
                ])?;
                for d in &p.problems {
                    ins_prob.execute(params![t.rel, d.line, d.col, d.severity.as_str(), d.code, d.message])?;
                }
                let decl = m.entity(&t.entity);
                for i in &p.instances {
                    let data = i.data.to_json().to_string();
                    let (off, len) = i.offset.map_or((None, None), |(o, l)| (Some(o as i64), Some(l as i64)));
                    ins_inst.execute(params![i.entity, i.id, t.rel, i.line, off, len, i.mtime_ms, i.broken, data, i.unparsed])?;
                    let mut text = i.id.clone();
                    for l in canon::leaves(&i.data) {
                        // Lookups read only short texts, numbers and dates: long texts go to FTS alone.
                        if l.number.is_some() || l.text.len() <= LOOKUP_MAX_BYTES {
                            ins_val.execute(params![i.entity, i.id, l.child_path, l.field_path, l.text, l.number, t.rel])?;
                        }
                        text.push('\n');
                        text.push_str(&l.text);
                    }
                    ins_fts.execute(params![bigrams(&text).join(" "), i.entity, i.id])?;
                    if let Some(decl) = decl {
                        for r in canon::refs(decl, &i.data) {
                            let Some(a) = Address::parse(&r.target) else { continue };
                            ins_ref.execute(params![
                                i.entity,
                                i.id,
                                r.child_path,
                                r.field_path,
                                a.alias.clone().unwrap_or_default(),
                                a.entity,
                                a.id,
                                r.at.line,
                                r.at.col,
                                t.rel
                            ])?;
                        }
                    }
                }
            }
        }
        if full {
            tx.execute_batch(INDEXES)?;
        }
        tx.commit()?;
        if full {
            self.conn.execute_batch("PRAGMA synchronous=NORMAL;")?;
        }
        Ok(())
    }

    // ---- reads ----

    fn row(r: &rusqlite::Row) -> rusqlite::Result<Row> {
        let off: Option<i64> = r.get(4)?;
        let len: Option<i64> = r.get(5)?;
        Ok(Row {
            entity: r.get(0)?,
            id: r.get(1)?,
            path: r.get(2)?,
            line: r.get::<_, Option<i64>>(3)?.map(|l| l as u32),
            offset: off.zip(len).map(|(o, l)| (o as u64, l as u64)),
            mtime_ms: r.get(6)?,
            broken: r.get::<_, i64>(7)? != 0,
            data: r.get(8)?,
            unparsed: r.get::<_, i64>(9)? != 0,
        })
    }

    const ROW: &'static str = "SELECT entity, id, path, line_no, byte_offset, byte_len, mtime_ms, broken, data, unparsed FROM instances";

    pub fn get(&self, entity: &str, id: &str) -> Result<Option<Row>, IndexError> {
        Ok(self.conn.query_row(&format!("{} WHERE entity=? AND id=?", Self::ROW), params![entity, id], Self::row).optional()?)
    }

    pub fn exists(&self, entity: &str, id: &str) -> Result<bool, IndexError> {
        Ok(self.conn.query_row("SELECT 1 FROM instances WHERE entity=? AND id=?", params![entity, id], |_| Ok(())).optional()?.is_some())
    }

    pub fn rows(&self, entity: &str) -> Result<Vec<Row>, IndexError> {
        let mut st = self.conn.prepare(&format!("{} WHERE entity=?", Self::ROW))?;
        let rows = st.query_map([entity], Self::row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn rows_by_ids(&self, entity: &str, ids: &BTreeSet<String>) -> Result<Vec<Row>, IndexError> {
        let ids: Vec<&String> = ids.iter().collect();
        let mut out = Vec::new();
        for chunk in ids.chunks(400) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut st = self.conn.prepare_cached(&format!("{} WHERE entity=? AND id IN ({marks})", Self::ROW))?;
            let mut args: Vec<&dyn rusqlite::ToSql> = vec![&entity];
            args.extend(chunk.iter().map(|s| *s as &dyn rusqlite::ToSql));
            out.extend(st.query_map(args.as_slice(), Self::row)?.collect::<Result<Vec<_>, _>>()?);
        }
        Ok(out)
    }

    pub fn ids(&self, entity: &str) -> Result<BTreeSet<String>, IndexError> {
        let mut st = self.conn.prepare("SELECT id FROM instances WHERE entity=?")?;
        let ids = st.query_map([entity], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(ids)
    }

    pub fn count(&self, entity: &str) -> Result<usize, IndexError> {
        Ok(self.conn.query_row("SELECT count(*) FROM instances WHERE entity=?", [entity], |r| r.get::<_, i64>(0))? as usize)
    }

    /// Stored format problems of every file (layer 3), with the model's display prefix.
    pub fn problems(&self) -> Result<Vec<Diagnostic>, IndexError> {
        let mut st = self.conn.prepare("SELECT path, line, col, severity, code, message FROM problems")?;
        let rows = st.query_map([], |r| {
            let sev: String = r.get(3)?;
            Ok(Diagnostic {
                severity: if sev == "warning" { Severity::Warning } else { Severity::Error },
                code: r.get(4)?,
                file: format!("{}{}", self.prefix, r.get::<_, String>(0)?),
                line: r.get(1)?,
                col: r.get(2)?,
                message: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Errors in the files of one Entity (with the model's display prefix).
    pub fn errors_of(&self, entity: &str) -> Result<Vec<Diagnostic>, IndexError> {
        let mut st = self.conn.prepare(
            "SELECT p.path, p.line, p.col, p.code, p.message FROM problems p JOIN files f ON f.path=p.path
             WHERE f.entity=? AND p.severity='error' ORDER BY p.path, p.line",
        )?;
        let rows = st.query_map([entity], |r| {
            Ok(Diagnostic {
                severity: Severity::Error,
                code: r.get(3)?,
                file: format!("{}{}", self.prefix, r.get::<_, String>(0)?),
                line: r.get(1)?,
                col: r.get(2)?,
                message: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// How many instance files could not be read whole (parse errors, `spec/03` 2.3).
    /// Files and `jsonl` lines that could not be indexed (`spec/03` 2.3): each counts once.
    pub fn not_indexed(&self, entities: &[String]) -> Result<usize, IndexError> {
        let mut n = 0;
        let mut st = self.conn.prepare("SELECT coalesce(sum(unindexed), 0) FROM files WHERE entity=?")?;
        for e in entities {
            n += st.query_row([e], |r| r.get::<_, i64>(0))? as usize;
        }
        Ok(n)
    }

    fn ref_row(r: &rusqlite::Row) -> rusqlite::Result<RefRow> {
        let up: String = r.get(4)?;
        Ok(RefRow {
            from_entity: r.get(0)?,
            from_id: r.get(1)?,
            from_path: r.get(2)?,
            field_path: r.get(3)?,
            to: Address { alias: (!up.is_empty()).then_some(up), entity: r.get(5)?, id: r.get(6)? },
            line: r.get(7)?,
            col: r.get(8)?,
            path: r.get(9)?,
        })
    }

    const REF: &'static str =
        "SELECT from_entity, from_id, from_path, field_path, to_upstream, to_entity, to_id, line, col, path FROM refs";

    pub fn refs_all(&self) -> Result<Vec<RefRow>, IndexError> {
        let mut st = self.conn.prepare(Self::REF)?;
        Ok(st.query_map([], Self::ref_row)?.collect::<Result<_, _>>()?)
    }

    /// References whose target is missing among local file instances (a join, `spec/03` 4).
    pub fn dangling_local(&self) -> Result<Vec<RefRow>, IndexError> {
        let mut st = self.conn.prepare(
            "SELECT r.from_entity, r.from_id, r.from_path, r.field_path, r.to_upstream, r.to_entity, r.to_id, r.line, r.col, r.path
             FROM refs r WHERE r.to_upstream='' AND NOT EXISTS (SELECT 1 FROM instances i WHERE i.entity=r.to_entity AND i.id=r.to_id)",
        )?;
        Ok(st.query_map([], Self::ref_row)?.collect::<Result<_, _>>()?)
    }

    pub fn refs_to(&self, a: &Address) -> Result<Vec<RefRow>, IndexError> {
        let mut st = self.conn.prepare(&format!("{} WHERE to_upstream=? AND to_entity=? AND to_id=?", Self::REF))?;
        let up = a.alias.clone().unwrap_or_default();
        Ok(st.query_map(params![up, a.entity, a.id], Self::ref_row)?.collect::<Result<_, _>>()?)
    }

    pub fn refs_from(&self, entity: &str, id: &str) -> Result<Vec<RefRow>, IndexError> {
        let mut st = self.conn.prepare(&format!("{} WHERE from_entity=? AND from_id=?", Self::REF))?;
        Ok(st.query_map(params![entity, id], Self::ref_row)?.collect::<Result<_, _>>()?)
    }

    /// Instances with a leaf whose text contains every two-character piece of `literal`.
    /// Instances whose values hold every two-character piece of one of `literals` (`None`: cannot narrow).
    pub fn fts_candidates(&self, entity: &str, literals: &[String]) -> Result<Option<BTreeSet<String>>, IndexError> {
        let mut parts = Vec::new();
        for l in literals {
            match fts_query(l) {
                Some(q) => parts.push(format!("({q})")),
                None => return Ok(None),
            }
        }
        if parts.is_empty() {
            return Ok(None);
        }
        let mut st = self.conn.prepare("SELECT id FROM fts WHERE fts MATCH ? AND entity=?")?;
        let ids = st.query_map(params![parts.join(" OR "), entity], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(Some(ids))
    }

    /// Instances with a leaf at `field_path` equal to `text`.
    /// Long texts (over 256 bytes) are not stored for lookups, which keeps a rebuild in budget
    /// (`impl/architecture.md` 6): for them the answer is `None` and the caller narrows another way.
    pub fn ids_with_text(&self, entity: &str, field_path: &str, text: &str) -> Result<Option<BTreeSet<String>>, IndexError> {
        if text.len() > LOOKUP_MAX_BYTES {
            return Ok(None);
        }
        let mut st = self.conn.prepare("SELECT DISTINCT id FROM field_values WHERE entity=? AND field_path=? AND text_val=?")?;
        Ok(Some(st.query_map(params![entity, field_path, text], |r| r.get(0))?.collect::<Result<_, _>>()?))
    }

    /// Instances with a leaf at `field_path` whose text sorts within `[lo, hi]` (ISO dates).
    pub fn ids_with_text_range(&self, entity: &str, field_path: &str, lo: &str, hi: &str) -> Result<BTreeSet<String>, IndexError> {
        let mut st =
            self.conn.prepare("SELECT DISTINCT id FROM field_values WHERE entity=? AND field_path=? AND text_val BETWEEN ? AND ?")?;
        Ok(st.query_map(params![entity, field_path, lo, hi], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    /// Instances with a number leaf at `field_path` in `[lo, hi]`.
    pub fn ids_with_number(&self, entity: &str, field_path: &str, lo: f64, hi: f64) -> Result<BTreeSet<String>, IndexError> {
        let mut st =
            self.conn.prepare("SELECT DISTINCT id FROM field_values WHERE entity=? AND field_path=? AND num_val BETWEEN ? AND ?")?;
        Ok(st.query_map(params![entity, field_path, lo, hi], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }
}

#[cfg(test)]
mod version_tests {
    use super::*;

    /// An index written by another adm version is rebuilt (`spec/03` 0, `D115`).
    #[test]
    fn another_adm_version_rebuilds() {
        let root = std::env::temp_dir().join(format!("adm-index-version-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".adm")).expect("dir");
        std::fs::create_dir_all(root.join("adm_instances/Note")).expect("dir");
        std::fs::write(
            root.join(".adm/model.adm"),
            "model m (모델) {\n  summary s\n}\n\nentity Note (메모) {\n  summary s\n  identity i\n  repository yaml\n  text (글) text\n}\n",
        )
        .expect("model");
        std::fs::write(root.join("adm_instances/Note/a.yaml"), "text: a\n").expect("note");
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        std::fs::File::options().write(true).open(root.join("adm_instances/Note/a.yaml")).expect("open").set_modified(old).expect("mtime");
        let m = Model::load(&root, &Default::default()).expect("model");
        assert_eq!(Index::open(&m).expect("index").reparsed, 1);
        let ix = Index::open(&m).expect("index");
        assert_eq!(ix.reparsed, 0);
        ix.conn.execute("UPDATE meta SET value='0.0.0-other' WHERE key='adm_version'", []).expect("update");
        drop(ix);
        assert_eq!(Index::open(&m).expect("index").reparsed, 1);
        let _ = std::fs::remove_dir_all(root);
    }
}
