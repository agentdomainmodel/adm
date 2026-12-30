//! `adm serve`: stdio JSON-RPC 2.0 with LSP framing for hosts in other languages.
//!
//! Each request opens its model root afresh: the one-level `stat` comparison keeps every answer
//! current without a file watcher.

use adm_core::command::{self, Anchor, CmdError, Context};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::PathBuf;

/// Version of the request/response protocol (`0.x` until `adm` 1.0 freezes it).
pub const PROTOCOL_VERSION: &str = "0.3";

const METHODS: &[&str] =
    &["brief", "model", "read", "search", "check", "impact", "export", "import", "run", "ir", "schema", "guide", "prompt", "init"];

/// Read one `Content-Length` framed message. `None` at the end of input.
fn read_message(r: &mut impl BufRead) -> Result<Option<String>, String> {
    let mut length: Option<usize> = None;
    let mut saw_header = false;
    loop {
        let mut line = String::new();
        let n = r.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 {
            return if saw_header { Err("input ended inside a message header".into()) } else { Ok(None) };
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            if !saw_header {
                continue;
            }
            break;
        }
        saw_header = true;
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case("content-length")
        {
            length = Some(v.trim().parse().map_err(|_| format!("bad Content-Length `{}`", v.trim()))?);
        }
    }
    let len = length.ok_or("a message needs a Content-Length header")?;
    if len > adm_core::limits::MAX_MESSAGE_BYTES {
        let max = adm_core::limits::MAX_MESSAGE_BYTES;
        return Err(format!("the message body is {len} bytes, more than {max} (input safety limit)"));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    String::from_utf8(buf).map(Some).map_err(|_| "the message body is not UTF-8".into())
}

fn send(w: &mut impl Write, v: &Value) {
    let body = v.to_string();
    let _ = write!(w, "Content-Length: {}\r\n\r\n{body}", body.len());
    let _ = w.flush();
}

fn error(id: &Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut e = json!({ "code": code, "message": message });
    if let Some(d) = data {
        e["data"] = d;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": e })
}

/// Serve until standard input closes or `shutdown`.
pub fn serve(home: Option<PathBuf>, path: Option<std::ffi::OsString>, cache_dir: Option<PathBuf>) -> u8 {
    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    loop {
        let body = match read_message(&mut reader) {
            Ok(Some(b)) => b,
            Ok(None) => return 0,
            Err(e) => {
                send(&mut out, &error(&Value::Null, -32700, &e, None));
                return 1;
            }
        };
        let msg: Value = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                send(&mut out, &error(&Value::Null, -32700, &format!("parse error: {e}"), None));
                continue;
            }
        };
        // A batch, or a request without a string method, is not a request this server takes.
        let Some(obj) = msg.as_object() else {
            send(&mut out, &error(&Value::Null, -32600, "invalid request: send one JSON object per message (no batches)", None));
            continue;
        };
        let id = obj.get("id").cloned();
        let Some(method) = obj.get("method").and_then(Value::as_str).map(str::to_string) else {
            send(&mut out, &error(&id.unwrap_or(Value::Null), -32600, "invalid request: `method` is a string", None));
            continue;
        };
        let params = obj.get("params").cloned().unwrap_or(Value::Null);
        let reply = match method.as_str() {
            "initialize" => Ok(json!({
                "protocol_version": PROTOCOL_VERSION,
                "ir_version": adm_core::model::ir::IR_VERSION,
                "adm_version": adm_core::VERSION,
                "methods": METHODS,
            })),
            "shutdown" => {
                if let Some(id) = &id {
                    send(&mut out, &json!({ "jsonrpc": "2.0", "id": id, "result": Value::Null }));
                }
                return 0;
            }
            "exit" => return 0,
            m if METHODS.contains(&m) => call(m, &params, home.clone(), path.clone(), cache_dir.clone()).map_err(|e| {
                let data = json!({ "code": e.code, "message": e.message });
                let code = if e.code == "invalid-argument" { -32602 } else { -32000 };
                (code, e.message, Some(data))
            }),
            other => Err((-32601, format!("method not found: {other}"), None)),
        };
        let Some(id) = id else { continue }; // a notification gets no answer
        match reply {
            Ok(result) => send(&mut out, &json!({ "jsonrpc": "2.0", "id": id, "result": result })),
            Err((code, message, data)) => send(&mut out, &error(&id, code, &message, data)),
        }
    }
}

fn bad(msg: impl Into<String>) -> CmdError {
    CmdError::cannot_run("invalid-argument", msg)
}

/// An argument of the wrong type is an error, never a default.
fn given<'v>(p: &'v Value, k: &str) -> Option<&'v Value> {
    p.get(k).filter(|v| !v.is_null())
}

fn s(p: &Value, k: &str) -> Result<Option<String>, CmdError> {
    match given(p, k) {
        None => Ok(None),
        Some(Value::String(x)) => Ok(Some(x.clone())),
        Some(_) => Err(bad(format!("`{k}` is a string"))),
    }
}

fn b(p: &Value, k: &str) -> Result<bool, CmdError> {
    match given(p, k) {
        None => Ok(false),
        Some(Value::Bool(x)) => Ok(*x),
        Some(_) => Err(bad(format!("`{k}` is true or false"))),
    }
}

fn n(p: &Value, k: &str) -> Result<Option<usize>, CmdError> {
    match given(p, k) {
        None => Ok(None),
        Some(v) => v.as_u64().and_then(|x| usize::try_from(x).ok()).map(Some).ok_or_else(|| bad(format!("`{k}` is a number from 0"))),
    }
}

fn strings(p: &Value, k: &str) -> Result<Vec<String>, CmdError> {
    match given(p, k) {
        None => Ok(vec![]),
        Some(Value::String(one)) => Ok(vec![one.clone()]),
        Some(Value::Array(a)) => {
            a.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(|| bad(format!("`{k}` is a list of strings")))).collect()
        }
        Some(_) => Err(bad(format!("`{k}` is a string or a list of strings"))),
    }
}

fn to_value<T: serde::Serialize>(r: &T) -> Result<Value, CmdError> {
    serde_json::to_value(r).map_err(|e| CmdError::failed("internal", e.to_string()))
}

fn reject_unknown_keys(p: &Value, method: &str, allowed: &[&str]) -> Result<(), CmdError> {
    let Some(obj) = p.as_object() else { return Ok(()) };
    let mut unknown: Vec<&str> = obj.keys().map(String::as_str).filter(|k| !allowed.contains(k)).collect();
    unknown.sort_unstable();
    if let Some(first) = unknown.first() {
        return Err(bad(format!("unknown argument `{first}` for `{method}`")));
    }
    Ok(())
}

/// One command method: the same report as the CLI's `--json`.
fn call(
    method: &str,
    p: &Value,
    home: Option<PathBuf>,
    path: Option<std::ffi::OsString>,
    cache_dir: Option<PathBuf>,
) -> Result<Value, CmdError> {
    if method == "prompt" {
        if !(p.is_null() || p.is_object()) {
            return Err(bad("`params` must be an object"));
        }
        reject_unknown_keys(p, method, &[])?;
        return to_value(&adm_core::guide::prompt());
    }
    if method == "guide" {
        if !(p.is_null() || p.is_object()) {
            return Err(bad("`params` must be an object"));
        }
        reject_unknown_keys(p, method, &["topic", "part", "from"])?;
        let topic = s(p, "topic")?;
        let part = s(p, "part")?;
        let from = s(p, "from")?;
        return to_value(&adm_core::guide::report(topic.as_deref(), part.as_deref(), from.as_deref())?);
    }
    if method == "init" {
        if !p.is_object() {
            return Err(bad("init takes `root`: the folder to initialize"));
        }
        reject_unknown_keys(p, method, &["root"])?;
        let root = s(p, "root")?.ok_or_else(|| bad("init takes `root`: the folder to initialize"))?;
        if root.is_empty() {
            return Err(bad("`root` cannot be empty"));
        }
        let cwd = std::env::current_dir().map_err(|e| CmdError::cannot_run("io-error", e.to_string()))?;
        let root = adm_core::layout::clean(&cwd.join(adm_core::layout::expand_home(&root, home.as_deref())));
        return to_value(&command::init::run(&root, home.as_deref())?);
    }
    if !p.is_object() {
        return Err(bad("every method takes `root`: the model root"));
    }
    let allowed: &[&str] = match method {
        "brief" => &["root"],
        "model" => &["root", "target"],
        "read" => &["root", "address", "inside", "depth", "offset", "limit", "all"],
        "search" => &[
            "root",
            "entities",
            "where",
            "spec",
            "pattern",
            "case_sensitive",
            "in",
            "show",
            "ref_to",
            "related_to",
            "values",
            "count",
            "sort",
            "offset",
            "limit",
            "all",
        ],
        "check" => &["root", "address", "check_external", "all"],
        "impact" => &["root", "target", "all"],
        "export" => &["root", "entity", "out"],
        "import" => &["root", "entity", "instances", "file", "dry_run"],
        "run" => &["root", "target", "args"],
        "ir" => &["root"],
        "schema" => &["root", "entity"],
        _ => return Err(bad(format!("unknown method {method}"))),
    };
    reject_unknown_keys(p, method, allowed)?;
    let root = s(p, "root")?.ok_or_else(|| bad("every method takes `root`: the model root"))?;
    if root.is_empty() {
        return Err(bad("`root` cannot be empty"));
    }
    let cwd = std::env::current_dir().map_err(|e| CmdError::cannot_run("io-error", e.to_string()))?;
    let root = adm_core::layout::clean(&cwd.join(adm_core::layout::expand_home(&root, home.as_deref())));
    if !crate::has_model_dir(&root).map_err(|e| CmdError::cannot_run("io-error", e))? {
        return Err(CmdError::cannot_run("no-model-root", format!("no model root at {}", root.display())));
    }
    let ctx = Context::new(root.clone(), Anchor::Explicit, home).with_path(path).with_cache_dir(cache_dir);
    let rel = |f: &str| if std::path::Path::new(f).is_absolute() { PathBuf::from(f) } else { root.join(f) };
    match method {
        "brief" => to_value(&command::brief::run(&ctx)?),
        "model" => {
            let target = s(p, "target")?
                .filter(|t| !t.trim().is_empty())
                .ok_or_else(|| bad("model takes `target`; for the model map, call `brief`"))?;
            to_value(&command::modelview::run(&ctx, &target)?)
        }
        "read" => {
            let depth = match given(p, "depth") {
                None => command::read::Depth::N(1),
                Some(Value::String(x)) if x == "all" => command::read::Depth::All,
                Some(v) => command::read::Depth::N(
                    v.as_u64().and_then(|x| u32::try_from(x).ok()).ok_or_else(|| bad("`depth` is a number from 0, or \"all\""))?,
                ),
            };
            let args = command::read::ReadArgs {
                address: s(p, "address")?.ok_or_else(|| bad("read takes `address`"))?,
                inside: s(p, "inside")?,
                depth,
                offset: n(p, "offset")?.unwrap_or(0),
                limit: n(p, "limit")?,
                all: b(p, "all")?,
            };
            to_value(&command::read::run(&ctx, &args)?)
        }
        "search" => {
            let sort = match s(p, "sort")? {
                Some(x) => Some(x.parse().map_err(bad)?),
                None => None,
            };
            let args = command::search::SearchArgs {
                entities: strings(p, "entities")?,
                wheres: strings(p, "where")?,
                spec: s(p, "spec")?,
                pattern: s(p, "pattern")?,
                case_sensitive: b(p, "case_sensitive")?,
                in_field: s(p, "in")?,
                show: strings(p, "show")?,
                ref_to: s(p, "ref_to")?,
                related_to: s(p, "related_to")?,
                values: s(p, "values")?,
                count: b(p, "count")?,
                sort,
                offset: n(p, "offset")?.unwrap_or(0),
                limit: n(p, "limit")?,
                all: b(p, "all")?,
            };
            to_value(&command::search::run(&ctx, &args)?)
        }
        "check" => {
            let args = command::check::CheckArgs { target: s(p, "address")?, check_external: b(p, "check_external")?, all: b(p, "all")? };
            to_value(&command::check::run(&ctx, &args)?)
        }
        "impact" => to_value(&command::impact::run(&ctx, &s(p, "target")?.ok_or_else(|| bad("impact takes `target`"))?, b(p, "all")?)?),
        "export" => {
            let entity = s(p, "entity")?.ok_or_else(|| bad("export takes `entity`"))?;
            match s(p, "out")? {
                Some(out) => {
                    let (text, count) = command::transfer::export(&ctx, &entity)?;
                    let path = rel(&out);
                    std::fs::write(&path, &text).map_err(|e| CmdError::cannot_run("io-error", format!("{}: {e}", path.display())))?;
                    Ok(json!({ "root": root, "anchor": "explicit", "out": path, "count": count }))
                }
                None => Ok(Value::Array(command::transfer::export_objects(&ctx, &entity)?)),
            }
        }
        "import" => {
            let entity = s(p, "entity")?.ok_or_else(|| bad("import takes `entity`"))?;
            let (input, label) = match (p.get("instances"), s(p, "file")?) {
                (Some(Value::Array(items)), _) => {
                    (items.iter().map(Value::to_string).collect::<Vec<_>>().join("\n"), "instances".to_string())
                }
                (_, Some(f)) => {
                    let path = rel(&f);
                    (std::fs::read_to_string(&path).map_err(|e| CmdError::cannot_run("io-error", format!("{}: {e}", path.display())))?, f)
                }
                _ => return Err(bad("import takes `instances` (an array of canonical objects with \"id\") or `file`")),
            };
            to_value(&command::transfer::import(&ctx, &entity, &input, &label, b(p, "dry_run")?)?)
        }
        "run" => {
            let target = s(p, "target")?.ok_or_else(|| bad("run takes `target`: <Entity>.<op|method> or <service>"))?;
            to_value(&command::run::run(&ctx, &target, &strings(p, "args")?, true)?)
        }
        "ir" => to_value(&command::ir::run(&ctx)?),
        "schema" => {
            let entity = s(p, "entity")?.ok_or_else(|| bad("schema takes `entity`"))?;
            command::ir::instance_schema(&ctx, &entity)
        }
        _ => Err(bad(format!("unknown method {method}"))),
    }
}
