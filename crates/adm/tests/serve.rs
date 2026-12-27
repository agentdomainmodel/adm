//! `adm serve` as a host drives it: Content-Length framing, several model roots in one
//! process, answers current without a watcher, results equal to the CLI's `--json`, JSON-RPC errors.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Host {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
}

impl Host {
    fn start() -> Host {
        let mut child =
            Command::new(env!("CARGO_BIN_EXE_adm")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("spawn");
        let input = child.stdin.take().expect("stdin");
        let output = BufReader::new(child.stdout.take().expect("stdout"));
        Host { child, input, output, next: 1 }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let body = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string();
        write!(self.input, "Content-Length: {}\r\n\r\n{body}", body.len()).expect("write");
        self.input.flush().expect("flush");
        let mut len = 0usize;
        loop {
            let mut line = String::new();
            self.output.read_line(&mut line).expect("header");
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(v) = line.strip_prefix("Content-Length: ") {
                len = v.parse().expect("length");
            }
        }
        let mut buf = vec![0u8; len];
        self.output.read_exact(&mut buf).expect("body");
        let v: Value = serde_json::from_slice(&buf).expect("json");
        assert_eq!(v["id"], json!(id));
        v
    }
}

fn model(dir: &Path, name: &str, text: &str) -> PathBuf {
    let root = dir.join(name);
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::create_dir_all(root.join("adm_instances/Note")).expect("dir");
    std::fs::write(root.join(".adm/model.adm"), format!("model {name} (모델) {{\n  summary s\n}}\n\nentity Note (메모) {{\n  summary s\n  identity i\n  repository yaml\n  text (글) text\n}}\n")).expect("model");
    std::fs::write(root.join("adm_instances/Note/a.yaml"), format!("text: {text}\n")).expect("note");
    root
}

fn cli_json(root: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_adm")).args(args).arg("--json").env("ADM_ROOT", root).output().expect("cli");
    serde_json::from_slice(&out.stdout).expect("json")
}

fn without_anchor(mut v: Value) -> Value {
    if let Some(o) = v.as_object_mut() {
        o.remove("anchor");
        o.remove("root_shown");
    }
    v
}

#[test]
fn a_host_session() {
    let dir = std::env::temp_dir().join(format!("adm-serve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let one = model(&dir, "one", "첫째 모델");
    let two = model(&dir, "two", "둘째 모델");
    let mut h = Host::start();
    let init = h.call("initialize", json!({ "protocol_version": "0.3" }));
    assert_eq!(init["result"]["protocol_version"], "0.3");
    assert_eq!(init["result"]["ir_version"], "0.2.0");
    assert_eq!(init["result"]["adm_version"], adm_core::VERSION);
    assert!(init["result"].get("watch").is_none(), "watch field removed: {init}");
    assert!(init["result"]["methods"].as_array().is_some_and(|m| m.iter().any(|x| x == "schema")));
    assert!(init["result"]["methods"].as_array().is_some_and(|m| m.iter().any(|x| x == "guide")));
    assert!(init["result"]["methods"].as_array().is_some_and(|m| m.iter().any(|x| x == "prompt")));
    assert!(init["result"]["methods"].as_array().is_some_and(|m| m.iter().any(|x| x == "init")));
    // `prompt` needs no `root` and matches `adm prompt --json`.
    let p_res = h.call("prompt", json!({}));
    assert_eq!(p_res["result"], cli_json(&one, &["prompt"]));
    assert!(p_res["result"]["text"].as_str().is_some_and(|t| t.starts_with("# Working with `adm`")));
    assert_eq!(h.call("prompt", json!(["bad"]))["error"]["code"], -32602);
    // `init` creates an empty `.adm/model.adm` without touching `AGENTS.md`, and matches `adm init <dir> --json`.
    let fresh = dir.join("fresh");
    let i_created = h.call("init", json!({ "root": &fresh }));
    assert_eq!(i_created["result"]["status"], "created");
    assert_eq!(i_created["result"]["declared_in"], ".adm/model.adm");
    assert!(!fresh.join("AGENTS.md").exists());
    let i_undeclared = h.call("init", json!({ "root": &fresh }));
    assert_eq!(i_undeclared["result"]["status"], "undeclared");
    assert_eq!(i_undeclared["result"], cli_json(&one, &["init", fresh.to_str().expect("utf8")]));
    let i_declared = h.call("init", json!({ "root": &one }));
    assert_eq!(i_declared["result"]["status"], "declared");
    assert_eq!(i_declared["result"], cli_json(&one, &["init", one.to_str().expect("utf8")]));
    assert_eq!(h.call("init", json!({}))["error"]["code"], -32602);
    // `guide` needs no `root` and matches `adm guide --json`.
    let g_list = h.call("guide", json!({}));
    assert_eq!(g_list["result"], cli_json(&one, &["guide"]));
    let g_modeling = h.call("guide", json!({ "topic": "modeling" }));
    assert_eq!(g_modeling["result"], cli_json(&one, &["guide", "modeling"]));
    let g_part = h.call("guide", json!({ "topic": "modeling", "part": "evolution" }));
    assert_eq!(g_part["result"], cli_json(&one, &["guide", "modeling", "evolution"]));
    let g_rev = h.call("guide", json!({ "topic": "modeling", "part": "revision" }));
    assert_eq!(g_rev["result"], cli_json(&one, &["guide", "modeling", "revision"]));
    assert!(g_rev["result"]["text"].as_str().is_some_and(|t| t.starts_with("# Model Revision, Migration, and Media Transitions")));
    let g_bundle = h.call("guide", json!({ "topic": "modeling", "part": "bundle" }));
    assert_eq!(g_bundle["result"], cli_json(&one, &["guide", "modeling", "bundle"]));
    assert!(g_bundle["result"]["text"].as_str().is_some_and(|t| t.starts_with("# Model Bundles: Authoring, Adopting, and Updating")));
    let g_up = h.call("guide", json!({ "topic": "upgrade", "from": adm_core::VERSION }));
    assert_eq!(g_up["result"], cli_json(&one, &["guide", "upgrade", "--from", adm_core::VERSION]));
    assert_eq!(g_up["result"]["upgrade"]["impact"], "none");
    assert_eq!(g_up["result"]["upgrade"]["milestones"], json!([]));
    // `guide` errors: bad arguments are -32602, unknown guides (including removed `rules`) are -32000 not-found.
    assert_eq!(h.call("guide", json!({ "part": "judgment" }))["error"]["code"], -32602);
    assert_eq!(h.call("guide", json!({ "topic": "modeling", "from": "0.1.0" }))["error"]["code"], -32602);
    assert_eq!(h.call("guide", json!({ "topic": "upgrade", "from": "nope" }))["error"]["code"], -32602);
    assert_eq!(h.call("guide", json!({ "topic": "upgrade", "from": "99.0.0" }))["error"]["code"], -32602);
    let g_rules = h.call("guide", json!({ "topic": "rules" }));
    assert_eq!(g_rules["error"]["code"], -32000);
    assert_eq!(g_rules["error"]["data"]["code"], "not-found");
    let g_missing = h.call("guide", json!({ "topic": "nosuch" }));
    assert_eq!(g_missing["error"]["code"], -32000);
    assert_eq!(g_missing["error"]["data"]["code"], "not-found");
    // Two model roots in one process.
    let r1 = h.call("read", json!({ "root": one, "address": "Note/a" }));
    let r2 = h.call("read", json!({ "root": two, "address": "Note/a" }));
    assert_eq!(r1["result"]["data"]["text"], "첫째 모델");
    assert_eq!(r2["result"]["data"]["text"], "둘째 모델");
    assert_eq!(r1["result"]["anchor"], "explicit");
    // Writes between requests show up without a watcher.
    let long_multiline = format!("첫째 줄\n{}", "가".repeat(140));
    std::fs::write(one.join("adm_instances/Note/b.yaml"), format!("text: |-\n  첫째 줄\n  {}\n", "가".repeat(140))).expect("write");
    let found = h.call("search", json!({ "root": one, "pattern": "첫째 줄", "in": "text", "show": ["id", "text"] }));
    assert_eq!(found["result"]["total"], 1);
    assert_eq!(
        found["result"]["results"][0]["shown"],
        json!([{ "path": "id", "value": "b" }, { "path": "text", "value": long_multiline }])
    );
    let by_id = h.call("search", json!({ "root": one, "where": ["id = a"], "show": "text" }));
    assert_eq!(by_id["result"]["total"], 1);
    assert_eq!(by_id["result"]["results"][0]["shown"], json!([{ "path": "text", "value": "첫째 모델" }]));
    let escaped_or = h.call("search", json!({ "root": one, "pattern": "첫째\\|새" }));
    assert_eq!(escaped_or["result"]["total"], 0);
    assert_eq!(escaped_or["result"]["notes"], json!([{ "kind": "pattern_escaped_or" }]));
    assert_eq!(h.call("search", json!({ "root": one, "in": "text" }))["error"]["code"], -32602);
    assert_eq!(h.call("search", json!({ "root": one, "show": ["text"], "count": true }))["error"]["code"], -32602);
    // The same data as the CLI's --json.
    for (method, args) in [("brief", vec!["brief"]), ("check", vec!["check"]), ("ir", vec!["ir"])] {
        let served = h.call(method, json!({ "root": two }));
        assert_eq!(without_anchor(served["result"].clone()), without_anchor(cli_json(&two, &args)), "{method}");
    }
    // `schema` returns the Draft 2020-12 JSON Schema matching `adm schema <Entity>`.
    let served_schema = h.call("schema", json!({ "root": two, "entity": "Note" }));
    assert_eq!(served_schema["result"], cli_json(&two, &["schema", "Note"]));
    assert_eq!(h.call("schema", json!({ "root": two }))["error"]["code"], -32602);
    assert_eq!(h.call("ir", json!({ "root": two, "instance_schema": "Note" }))["error"]["code"], -32602);
    // `model` requires non-empty `target`.
    assert_eq!(h.call("model", json!({ "root": two }))["error"]["code"], -32602);
    assert_eq!(h.call("model", json!({ "root": two, "target": "" }))["error"]["code"], -32602);
    // Errors: JSON-RPC error objects with the --json error in `data`; watch is not offered.
    let missing = h.call("read", json!({ "root": one, "address": "Note/zzz" }));
    assert_eq!(missing["error"]["data"]["code"], "not-found");
    let no_root = h.call("brief", json!({ "root": dir.join("nowhere") }));
    assert_eq!(no_root["error"]["data"]["code"], "no-model-root");
    let params = h.call("read", json!({ "root": one }));
    assert_eq!(params["error"]["code"], -32602);
    let watch = h.call("watch", json!({ "root": one }));
    assert_eq!(watch["error"]["code"], -32601);
    assert_eq!(watch["error"]["message"], "method not found: watch");
    let unwatch = h.call("unwatch", json!({ "root": one }));
    assert_eq!(unwatch["error"]["code"], -32601);
    assert_eq!(unwatch["error"]["message"], "method not found: unwatch");
    // Unknown arguments (such as camelCase typo `dryRun`) are rejected with -32602 without writing.
    let bad_import = h.call(
        "import",
        json!({ "root": two, "entity": "Note", "instances": [{ "id": "typo", "text": "must not write" }], "dryRun": true }),
    );
    assert_eq!(bad_import["error"]["code"], -32602);
    assert_eq!(bad_import["error"]["data"]["code"], "invalid-argument");
    assert!(!two.join("adm_instances/Note/typo.yaml").exists(), "unknown arg typo must not write");
    assert_eq!(h.call("brief", json!({ "root": one, "with_rules": true }))["error"]["code"], -32602);
    assert_eq!(h.call("prompt", json!({ "extra": 1 }))["error"]["code"], -32602);
    assert_eq!(h.call("guide", json!({ "topic": "modeling", "extra": true }))["error"]["code"], -32602);
    assert_eq!(h.call("search", json!({ "root": one, "field": "text", "pattern": "a" }))["error"]["code"], -32602);
    // Export and import through the protocol.
    let exported = h.call("export", json!({ "root": one, "entity": "Note" }));
    assert_eq!(exported["result"].as_array().map(Vec::len), Some(2));
    let imported = h.call("import", json!({ "root": two, "entity": "Note", "instances": [{ "id": "c", "text": "들인 메모" }] }));
    assert_eq!(imported["result"]["imported"], 1);
    // Closing standard input ends the process.
    drop(h.input);
    let status = h.child.wait().expect("wait");
    assert!(status.success());
    let _ = std::fs::remove_dir_all(dir);
}

/// Run `adm serve` on raw input bytes; the answers as JSON values and whether the process ended well.
fn serve_raw(input: &[u8]) -> (Vec<Value>, bool) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_adm"))
        .arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    let mut stdin = child.stdin.take().expect("stdin");
    let input = input.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let out = child.wait_with_output().expect("wait");
    let _ = writer.join();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut answers = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("Content-Length: ") {
        rest = &rest[at + 16..];
        let end = rest.find("\r\n\r\n").expect("header end");
        let len: usize = rest[..end].parse().expect("length");
        let body = &rest[end + 4..end + 4 + len];
        answers.push(serde_json::from_str(body).expect("json"));
        rest = &rest[end + 4 + len..];
    }
    (answers, out.status.success())
}

fn frame(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{body}", body.len())
}

#[test]
fn an_oversized_body_is_a_frame_error_and_ends_the_session() {
    // a body over 64 MiB is answered with -32700 and the process ends; it is never allocated.
    let mut input = String::from("Content-Length: 99999999999999999\r\n\r\n{}");
    input.push_str(&frame(r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#));
    let (answers, _) = serve_raw(input.as_bytes());
    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_eq!(answers[0]["error"]["code"], -32700);
    let over = adm_core::limits::MAX_MESSAGE_BYTES + 1;
    let (answers, _) = serve_raw(format!("Content-Length: {over}\r\n\r\n").as_bytes());
    assert_eq!(answers[0]["error"]["code"], -32700);
}

#[test]
fn request_and_argument_errors_have_their_codes() {
    // request shape errors -32600, wrong argument types and core invalid-argument -32602;
    // a wrongly typed argument is never replaced by a default.
    let s = std::env::temp_dir().join(format!("adm-serve-args-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&s);
    let root = model(&s, "one", "첫째");
    let r = root.to_string_lossy().into_owned();
    let mut input = String::new();
    input.push_str(&frame(r#"[{"jsonrpc":"2.0","id":1,"method":"brief","params":{}}]"#));
    input.push_str(&frame(r#"{"jsonrpc":"2.0","id":2}"#));
    input.push_str(&frame(r#"{"jsonrpc":"2.0","id":3,"method":5}"#));
    let call = |id: u32, method: &str, params: Value| json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}).to_string();
    input.push_str(&frame(&call(4, "search", json!({"root": r, "limit": -5}))));
    input.push_str(&frame(&call(5, "search", json!({"root": r, "count": "yes"}))));
    input.push_str(&frame(&call(6, "read", json!({"root": r, "address": "Note/a", "depth": 4294967296u64}))));
    input.push_str(&frame(&call(7, "search", json!({"root": r, "where": ["nope = 1"]}))));
    input.push_str(&frame(&call(8, "search", json!({"root": r, "entities": 5}))));
    input.push_str(&frame(&call(9, "read", json!({"root": r, "address": "Note/a"}))));
    let (answers, ok) = serve_raw(input.as_bytes());
    assert!(ok);
    let code = |i: usize| answers.get(i).map(|a| a["error"]["code"].clone()).unwrap_or(Value::Null);
    assert_eq!(answers.len(), 9, "{answers:#?}");
    assert_eq!((code(0), answers[0]["id"].clone()), (json!(-32600), Value::Null), "batch");
    assert_eq!(code(1), json!(-32600), "no method");
    assert_eq!(code(2), json!(-32600), "method not a string");
    assert_eq!(code(3), json!(-32602), "limit -5");
    assert_eq!(code(4), json!(-32602), "count \"yes\"");
    assert_eq!(code(5), json!(-32602), "depth out of range");
    assert_eq!(code(6), json!(-32602), "core invalid-argument");
    assert_eq!(answers[6]["error"]["data"]["code"], "invalid-argument");
    assert_eq!(code(7), json!(-32602), "entities not strings");
    assert_eq!(answers[8]["result"]["data"]["text"], "첫째");
    let _ = std::fs::remove_dir_all(s);
}

#[test]
fn serve_awareness_matches_cli_root_flag() {
    let dir = std::env::temp_dir().join(format!("adm-serve-aware-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let one = model(&dir, "one", "첫째 모델");
    let _two = model(&dir, "two", "둘째 모델");
    std::fs::write(one.join(".admaware"), "../two Note\n../two Note/a\n../missing Note\n").expect("write");

    let mut h = Host::start();
    let s_brief = h.call("brief", json!({ "root": &one }))["result"].clone();
    let s_check = h.call("check", json!({ "root": &one }))["result"].clone();
    let _ = h.call("shutdown", json!({}));
    let _ = h.child.wait();

    let cli = |args: &[&str]| -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_adm"))
            .arg("--root")
            .arg(&one)
            .args(args)
            .arg("--json")
            .env_remove("ADM_ROOT")
            .output()
            .expect("cli");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        serde_json::from_slice(&out.stdout).expect("json")
    };
    let c_brief = cli(&["brief"]);
    let c_check = cli(&["check"]);

    // `adm serve` root and CLI `--root` both set `anchor: "explicit"` and produce identical reports.
    assert_eq!(s_brief["anchor"], "explicit");
    assert_eq!(s_brief, c_brief);
    assert_eq!(s_brief["awareness"].as_array().map(Vec::len), Some(2));
    assert_eq!(s_brief["awareness_warnings"], 1);
    assert_eq!(s_check, c_check);
    assert_eq!(s_check["errors"], 0);
    assert_eq!(s_check["warnings"], 1);
    assert_eq!(s_check["diagnostics"][0]["code"], "awareness-model-invalid");

    // Empty `root` is rejected with -32602 (`invalid-argument`) just like CLI `--root ""`.
    let mut h2 = Host::start();
    assert_eq!(h2.call("brief", json!({ "root": "" }))["error"]["code"], -32602);
    assert_eq!(h2.call("init", json!({ "root": "" }))["error"]["code"], -32602);
    let _ = h2.call("shutdown", json!({}));
    let _ = h2.child.wait();

    // CLI `--root` edge cases: empty `--root`, `--root=<path>`, duplicate `--root`,
    // `adm run --root --json target`, `adm brief --json --root` (no cwd fallback in ErrorReport),
    // and `~/my team` expansion with spaces.
    let empty_out =
        Command::new(env!("CARGO_BIN_EXE_adm")).args(["--root", "", "brief", "--json"]).env_remove("ADM_ROOT").output().expect("cli");
    assert_eq!(empty_out.status.code(), Some(2));
    let empty_json: Value = serde_json::from_slice(&empty_out.stdout).expect("json");
    assert_eq!(empty_json["error"]["code"], "invalid-argument");

    let eq_out = Command::new(env!("CARGO_BIN_EXE_adm"))
        .arg(format!("--root={}", one.display()))
        .args(["brief", "--json"])
        .env_remove("ADM_ROOT")
        .output()
        .expect("cli");
    assert!(eq_out.status.success());
    let eq_json: Value = serde_json::from_slice(&eq_out.stdout).expect("json");
    assert_eq!(eq_json["anchor"], "explicit");

    let dup_out = Command::new(env!("CARGO_BIN_EXE_adm"))
        .arg("--root")
        .arg(&one)
        .arg("--root")
        .arg(&one)
        .arg("brief")
        .env_remove("ADM_ROOT")
        .output()
        .expect("cli");
    assert_eq!(dup_out.status.code(), Some(2));

    let missing_val = Command::new(env!("CARGO_BIN_EXE_adm"))
        .args(["brief", "--json", "--root"])
        .current_dir(&one)
        .env_remove("ADM_ROOT")
        .output()
        .expect("cli");
    assert_eq!(missing_val.status.code(), Some(2));
    let mv_json: Value = serde_json::from_slice(&missing_val.stdout).expect("json");
    assert_eq!(mv_json["error"]["code"], "invalid-argument");
    assert!(mv_json.get("root").is_none(), "must not fall back to cwd: {mv_json}");

    let run_flag = Command::new(env!("CARGO_BIN_EXE_adm"))
        .args(["run", "--root", "--json", "echo"])
        .current_dir(&one)
        .env_remove("ADM_ROOT")
        .output()
        .expect("cli");
    assert_eq!(run_flag.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&run_flag.stderr).contains("no-model-root"));

    // `~` expansion with spaces in `--root` (mirrors `adm --root "~/my team" ...` hint).
    let spaced = dir.join("my team");
    std::fs::create_dir_all(spaced.join(".adm")).expect("dir");
    std::fs::write(spaced.join(".adm/model.adm"), "model my-team (팀) {\n  summary 띄어쓰기.\n}\n").expect("write");
    let tilde_out = Command::new(env!("CARGO_BIN_EXE_adm"))
        .args(["--root", "~/my team", "brief", "--json"])
        .env("HOME", &dir)
        .env_remove("ADM_ROOT")
        .output()
        .expect("cli");
    assert!(tilde_out.status.success(), "{}", String::from_utf8_lossy(&tilde_out.stderr));
    let tilde_json: Value = serde_json::from_slice(&tilde_out.stdout).expect("json");
    assert_eq!(tilde_json["root"], spaced.to_string_lossy().as_ref());

    // Own model with declaration errors + `.admaware` warnings: check exits 1, reports both,
    // and never adds `deprecated_declarations` / `adm guide upgrade`.
    let broken_own = dir.join("broken_own");
    std::fs::create_dir_all(broken_own.join(".adm")).expect("mkdir");
    std::fs::write(
        broken_own.join(".adm/model.adm"),
        "model broken (오류) {\n  summary 오류.\n}\n\nentity Bad (잘못) {\n  summary 잘못.\n  identity 한 건.\n  repository yaml\n  r (참조) ref Ghost\n}\n",
    )
    .expect("write");
    std::fs::write(broken_own.join(".admaware"), "../missing Note\n").expect("write");
    let broken_check = Command::new(env!("CARGO_BIN_EXE_adm"))
        .arg("--root")
        .arg(&broken_own)
        .args(["check", "--json"])
        .env_remove("ADM_ROOT")
        .output()
        .expect("cli");
    assert_eq!(broken_check.status.code(), Some(1));
    let bc_json: Value = serde_json::from_slice(&broken_check.stdout).expect("json");
    assert_eq!(bc_json["errors"], 1);
    assert_eq!(bc_json["warnings"], 1);
    assert!(bc_json["diagnostics"].as_array().expect("diags").iter().any(|d| d["code"] == "awareness-model-invalid"));
    assert!(
        !bc_json["notes"].as_array().expect("notes").iter().any(|n| n["kind"] == "deprecated_declarations"),
        "awareness warnings must not trigger upgrade signpost: {bc_json}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_surface_help_root_schema_model_guide() {
    let dir = std::env::temp_dir().join(format!("adm-cli-surface-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let one = model(&dir, "one", "한 건");

    // 1. Top-level `--help` shows all 4 sections and all 15 commands.
    let help = Command::new(env!("CARGO_BIN_EXE_adm")).arg("--help").output().expect("help");
    assert!(help.status.success());
    let help_text = String::from_utf8_lossy(&help.stdout);
    for heading in ["Model & Guidance:", "Instances & Activities:", "Verification & Impact:", "Data & Host Integration:"] {
        assert!(help_text.contains(heading), "missing heading `{heading}`:\n{help_text}");
    }
    for cmd in [
        "init", "brief", "model", "guide", "read", "search", "run", "check", "impact", "export", "import", "ir", "schema", "prompt",
        "serve",
    ] {
        assert!(help_text.contains(&format!("  {cmd}")), "missing command `{cmd}` in top-level help:\n{help_text}");
    }

    // 2. Rootless commands do NOT expose `--root` in their `--help`, and model-targeting ones do.
    for rootless in ["init", "guide", "prompt", "serve"] {
        let out = Command::new(env!("CARGO_BIN_EXE_adm")).args([rootless, "--help"]).output().expect("help");
        assert!(out.status.success(), "{rootless} --help failed");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(!text.contains("--root"), "`adm {rootless} --help` must not list --root:\n{text}");
    }
    for rooted in ["brief", "model", "read", "search", "run", "check", "impact", "export", "import", "ir", "schema"] {
        let out = Command::new(env!("CARGO_BIN_EXE_adm")).args([rooted, "--help"]).output().expect("help");
        assert!(out.status.success(), "{rooted} --help failed");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("--root <PATH>"), "`adm {rooted} --help` must list --root <PATH>:\n{text}");
    }

    // 3. Duplicate `--root` before and after subcommand is rejected with exit 2.
    let dup = Command::new(env!("CARGO_BIN_EXE_adm"))
        .arg("--root")
        .arg(&one)
        .args(["brief", "--root"])
        .arg(&one)
        .args(["--json"])
        .env_remove("ADM_ROOT")
        .output()
        .expect("dup");
    assert_eq!(dup.status.code(), Some(2));
    let dup_json: Value = serde_json::from_slice(&dup.stdout).expect("json");
    assert_eq!(dup_json["error"]["code"], "invalid-argument");

    // 4. `adm model` without `<TARGET>` fails with exit 2 and points to `adm brief` in text and `--json`.
    let m_text = Command::new(env!("CARGO_BIN_EXE_adm")).arg("model").current_dir(&one).env_remove("ADM_ROOT").output().expect("model");
    assert_eq!(m_text.status.code(), Some(2));
    let m_err = String::from_utf8_lossy(&m_text.stderr);
    assert!(m_err.contains("adm brief"), "expected adm brief hint:\n{m_err}");

    let m_json_out = Command::new(env!("CARGO_BIN_EXE_adm"))
        .args(["model", "--json"])
        .current_dir(&one)
        .env_remove("ADM_ROOT")
        .output()
        .expect("model --json");
    assert_eq!(m_json_out.status.code(), Some(2));
    let m_json: Value = serde_json::from_slice(&m_json_out.stdout).expect("json");
    assert_eq!(m_json["error"]["code"], "invalid-argument");
    assert!(m_json["error"]["message"].as_str().is_some_and(|s| s.contains("adm brief")), "{m_json}");

    // 5. `adm guide` subcommands isolate `--from` to `upgrade` only while keeping unknown topics `not-found` (exit 1).
    let g_mod_help = Command::new(env!("CARGO_BIN_EXE_adm")).args(["guide", "modeling", "--help"]).output().expect("help");
    assert!(g_mod_help.status.success());
    assert!(!String::from_utf8_lossy(&g_mod_help.stdout).contains("--from"));

    let g_up_help = Command::new(env!("CARGO_BIN_EXE_adm")).args(["guide", "upgrade", "--help"]).output().expect("help");
    assert!(g_up_help.status.success());
    assert!(String::from_utf8_lossy(&g_up_help.stdout).contains("--from <SEMVER>"));

    let g_bad_from =
        Command::new(env!("CARGO_BIN_EXE_adm")).args(["guide", "modeling", "--from", "0.1.0", "--json"]).output().expect("bad from");
    assert_eq!(g_bad_from.status.code(), Some(2));
    let g_bad_json: Value = serde_json::from_slice(&g_bad_from.stdout).expect("json");
    assert_eq!(g_bad_json["error"]["code"], "invalid-argument");

    // 6. `adm ir --instance-schema` is removed (exit 2); `adm schema <Entity>` works and formats errors with `--json`.
    let old_ir = Command::new(env!("CARGO_BIN_EXE_adm"))
        .args(["ir", "--instance-schema", "Note"])
        .current_dir(&one)
        .env_remove("ADM_ROOT")
        .output()
        .expect("old ir");
    assert_eq!(old_ir.status.code(), Some(2));

    let schema_ok =
        Command::new(env!("CARGO_BIN_EXE_adm")).args(["schema", "Note"]).current_dir(&one).env_remove("ADM_ROOT").output().expect("schema");
    assert!(schema_ok.status.success(), "{}", String::from_utf8_lossy(&schema_ok.stderr));
    let schema_val: Value = serde_json::from_slice(&schema_ok.stdout).expect("schema json");
    assert_eq!(schema_val["title"], "메모");

    let schema_missing = Command::new(env!("CARGO_BIN_EXE_adm"))
        .args(["schema", "Ghost", "--json"])
        .current_dir(&one)
        .env_remove("ADM_ROOT")
        .output()
        .expect("schema missing");
    assert_eq!(schema_missing.status.code(), Some(2));
    let sm_json: Value = serde_json::from_slice(&schema_missing.stdout).expect("json");
    assert_eq!(sm_json["error"]["code"], "invalid-argument");

    let _ = std::fs::remove_dir_all(&dir);
}
