//! Every JSON output of the conformance cases and the real fixture:
//!
//! - it validates against its report schema in `schemas/`, and `adm serve` results against the
//!   schema of their method;
//! - `--json` goldens compare exactly: trycmd turns `\` into `/` on both sides, so it cannot tell `\n`
//!   from `/n` in a JSON string. Here the golden must equal the output byte for byte (after `[CWD]`·`[ROOT]`).
//!
//! Each case runs in a fresh copy of its fixture, like trycmd's sandbox.

mod common;

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Schemas(BTreeMap<String, jsonschema::Validator>);

impl Schemas {
    fn load() -> Self {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
        let mut m = BTreeMap::new();
        for e in std::fs::read_dir(dir).expect("schemas").flatten() {
            let name = e.file_name().to_string_lossy().trim_end_matches(".json").to_string();
            let v: Value = serde_json::from_str(&std::fs::read_to_string(e.path()).expect("read")).expect("json");
            m.insert(name, jsonschema::validator_for(&v).expect("schema"));
        }
        Schemas(m)
    }

    fn check(&self, schema: &str, v: &Value, label: &str, problems: &mut Vec<String>) {
        let Some(validator) = self.0.get(schema) else {
            problems.push(format!("{label}: no schema {schema}.json"));
            return;
        };
        let errs: Vec<String> = validator.iter_errors(v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
        if !errs.is_empty() {
            problems.push(format!("{label}: does not fit schemas/{schema}.json:\n    {}", errs.join("\n    ")));
        }
    }
}

/// Return the subcommand name and its trailing args, skipping any leading `--root <val>` / `--root=<val>`.
fn subcommand(args: &[String]) -> Option<(&str, &[String])> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--root" {
            i += 2;
        } else if a.starts_with("--root=") {
            i += 1;
        } else {
            return Some((a, &args[i + 1..]));
        }
    }
    None
}

/// The report schema a command's JSON output follows, `None` when the output is not a report.
fn schema_of(args: &[String], v: &Value) -> Option<&'static str> {
    if v.get("error").is_some() && v.as_object().is_some_and(|o| o.keys().all(|k| ["root", "anchor", "error"].contains(&k.as_str()))) {
        return Some("error");
    }
    let (cmd, _rest) = subcommand(args)?;
    match cmd {
        "schema" => None,
        "ir" => Some("ir"),
        "brief" => Some("brief"),
        "model" => Some("model"),
        "read" => Some("read"),
        "search" => Some("search"),
        "check" => Some("check"),
        "impact" => Some("impact"),
        "import" => Some("import"),
        "run" => Some("run"),
        "init" => Some("init"),
        "prompt" => Some("prompt"),
        "guide" => Some("guide"),
        _ => None,
    }
}

fn wants_json(args: &[String]) -> bool {
    let Some((cmd, rest)) = subcommand(args) else {
        return false;
    };
    let before_dashdash: Vec<&String> = rest.iter().take_while(|a| a.as_str() != "--").collect();
    match cmd {
        "ir" | "schema" => true,
        "run" => {
            let mut i = 0;
            while i < before_dashdash.len() {
                let a = before_dashdash[i].as_str();
                if a == "--json" {
                    return true;
                } else if a == "--root" {
                    i += 2;
                } else if a.starts_with("--root=") {
                    i += 1;
                } else {
                    break;
                }
            }
            false
        }
        _ => before_dashdash.iter().any(|a| a.as_str() == "--json"),
    }
}

struct Out {
    stdout: String,
    stderr: String,
}

fn run(cwd: &Path, args: &[String], env: &[(String, String)], stdin: Option<&[u8]>) -> Out {
    let mut cmd = Command::new(common::adm());
    cmd.args(args).current_dir(cwd).env_remove("ADM_ROOT");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn adm");
    if let Some(input) = stdin {
        use std::io::Write;
        let mut pipe = child.stdin.take().expect("stdin");
        let input = input.to_vec();
        std::thread::spawn(move || {
            let _ = pipe.write_all(&input);
        });
    }
    let o = child.wait_with_output().expect("wait");
    Out { stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() }
}

/// Paths of the sandbox as the output may spell them, longest first.
fn redact(text: &str, cwd: &Path, root: &Path) -> String {
    let mut pairs = Vec::new();
    for (p, tag) in [(cwd, "[CWD]"), (root, "[ROOT]")] {
        let s = p.to_string_lossy();
        let trimmed = s.trim_end_matches(['/', '\\']);
        if !trimmed.is_empty() {
            pairs.push((trimmed.to_string(), tag));
        }
        if let Ok(c) = p.canonicalize() {
            let cs = c.to_string_lossy();
            let ctrimmed = cs.trim_end_matches(['/', '\\']);
            if !ctrimmed.is_empty() {
                pairs.push((ctrimmed.to_string(), tag));
            }
        }
    }
    pairs.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
    let mut out = text.to_string();
    for (p, tag) in pairs {
        out = out.replace(&p, tag);
    }
    out
}

/// `(command line, expected output)` of every `$ adm …` step in the console blocks of a trycmd markdown case.
fn md_steps(text: &str) -> Vec<(String, String)> {
    let mut steps = Vec::new();
    let mut fence: Option<String> = None;
    let mut current: Option<(String, Vec<String>)> = None;
    for line in text.lines() {
        match &fence {
            None => {
                let ticks: String = line.chars().take_while(|c| *c == '`').collect();
                if ticks.len() >= 3 && line[ticks.len()..].trim() == "console" {
                    fence = Some(ticks);
                }
            }
            Some(ticks) => {
                if line == ticks.as_str() {
                    steps.extend(current.take().map(|(c, e)| (c, e.join("\n"))));
                    fence = None;
                } else if let Some(cmd) = line.strip_prefix("$ ") {
                    steps.extend(current.take().map(|(c, e)| (c, e.join("\n"))));
                    current = Some((cmd.to_string(), Vec::new()));
                } else if let Some((_, e)) = &mut current {
                    e.push(line.to_string());
                }
            }
        }
    }
    steps
}

fn strip_status(expected: &str) -> String {
    let lines: Vec<&str> = expected.lines().filter(|l| !(l.starts_with("? ") && l[2..].trim().parse::<i32>().is_ok())).collect();
    lines.join("\n").trim_end().to_string()
}

fn elided(expected: &str) -> bool {
    expected.contains("[..]") || expected.lines().any(|l| l.trim() == "...")
}

fn check_output(
    schemas: &Schemas,
    label: &str,
    args: &[String],
    out: &Out,
    expected: Option<&str>,
    (cwd, root): (&Path, &Path),
    problems: &mut Vec<String>,
) -> Option<(String, String)> {
    let text = out.stdout.trim_end();
    let explicit = args.iter().any(|a| a == "--json");
    if text.is_empty() && !explicit && !out.stderr.is_empty() {
        // `adm ir` without --json reports a command error as text on standard error.
        return None;
    }
    if text.is_empty() {
        problems.push(format!("{label}: no JSON on standard output (stderr: {})", out.stderr.trim()));
        return None;
    }
    match serde_json::from_str::<Value>(text) {
        Ok(v) => {
            if let Some(schema) = schema_of(args, &v) {
                schemas.check(schema, &v, label, problems);
            } else if subcommand(args).map(|(c, _)| c) == Some("schema") {
                // `adm schema <Entity>`: the output is itself a JSON Schema.
                if jsonschema::validator_for(&v).is_err() {
                    problems.push(format!("{label}: not a valid JSON Schema"));
                }
            }
        }
        Err(e) => problems.push(format!("{label}: standard output is not JSON: {e}")),
    }
    if let Some(expected) = expected {
        let expected = strip_status(expected);
        if !elided(&expected) {
            let mut actual = redact(&out.stdout, cwd, root);
            actual.push_str(&redact(&out.stderr, cwd, root));
            let actual = actual.trim_end().to_string();
            if actual != expected {
                if overwrite() {
                    return Some((expected, actual));
                }
                let line = actual.lines().zip(expected.lines()).position(|(a, b)| a != b).unwrap_or(0);
                problems.push(format!(
                    "{label}: output differs from the golden byte for byte (first at line {}):\n    actual:   {}\n    expected: {}",
                    line + 1,
                    actual.lines().nth(line).unwrap_or(""),
                    expected.lines().nth(line).unwrap_or("")
                ));
            }
        }
    }
    None
}

/// `ADM_JSON_OVERWRITE=1` writes the actual output into the goldens that differ.
fn overwrite() -> bool {
    std::env::var_os("ADM_JSON_OVERWRITE").is_some()
}

fn md_cases(schemas: &Schemas, problems: &mut Vec<String>) -> usize {
    let mut n = 0;
    let mut files: Vec<PathBuf> = glob(&common::conformance(), "md");
    files.sort();
    for md in files {
        let text = std::fs::read_to_string(&md).expect("read");
        let steps = md_steps(&text);
        if !steps.iter().any(|(c, _)| shlex::split(c).is_some_and(|a| wants_json(&a[1..]))) {
            continue;
        }
        let scratch = common::Scratch::new("json");
        let root = scratch.path().join("case");
        let input = md.with_extension("in");
        if input.is_dir() {
            common::copy_tree(&input, &root);
        } else {
            std::fs::create_dir_all(&root).expect("dir");
        }
        let mut fixes = Vec::new();
        for (i, (cmd, expected)) in steps.iter().enumerate() {
            let words = shlex::split(cmd).expect("command line");
            let args = &words[1..];
            let out = run(&root, args, &[], None);
            if wants_json(args) {
                n += 1;
                let label = format!("{} step {} `{cmd}`", md.strip_prefix(common::conformance()).unwrap_or(&md).display(), i + 1);
                fixes.extend(check_output(schemas, &label, args, &out, Some(expected), (&root, &root), problems));
            }
        }
        if !fixes.is_empty() {
            let mut text = text.clone();
            let mut at = 0;
            for (old, new) in fixes {
                let pos = text[at..].find(&old).expect("golden block") + at;
                text.replace_range(pos..pos + old.len(), &new);
                at = pos + new.len();
            }
            std::fs::write(&md, text).expect("write golden");
        }
    }
    n
}

fn glob(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for area in std::fs::read_dir(dir).expect("conformance").flatten() {
        if !area.path().is_dir() {
            continue;
        }
        for f in std::fs::read_dir(area.path()).expect("area").flatten() {
            let p = f.path();
            if p.extension().and_then(|e| e.to_str()) == Some(ext) && p.is_file() {
                out.push(p);
            }
        }
    }
    out
}

struct TomlCase {
    args: Vec<String>,
    base: PathBuf,
    cwd: PathBuf,
    env: Vec<(String, String)>,
    stdin: Option<Vec<u8>>,
}

fn toml_case(path: &Path) -> TomlCase {
    let doc: toml_edit::DocumentMut = std::fs::read_to_string(path).expect("read").parse().expect("toml");
    let dir = path.parent().expect("dir");
    let args = match doc.get("args") {
        Some(toml_edit::Item::Value(toml_edit::Value::Array(a))) => a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        Some(item) => shlex::split(item.as_str().expect("args")).expect("args"),
        None => vec![],
    };
    let fs = doc.get("fs");
    let get = |k: &str| fs.and_then(|t| t.get(k)).and_then(|v| v.as_str()).map(|s| dir.join(s));
    let base = get("base").unwrap_or_else(|| path.with_extension("in"));
    let cwd = get("cwd").unwrap_or_else(|| base.clone());
    let mut env = Vec::new();
    if let Some(add) = doc.get("env").and_then(|e| e.get("add")).and_then(|a| a.as_table_like()) {
        for (k, v) in add.iter() {
            env.push((k.to_string(), v.as_str().unwrap_or_default().to_string()));
        }
    }
    let stdin = match doc.get("stdin").and_then(|v| v.as_str()) {
        Some(s) => Some(s.as_bytes().to_vec()),
        None => {
            let f = path.with_extension("stdin");
            f.is_file().then(|| std::fs::read(f).expect("stdin"))
        }
    };
    TomlCase { args, base, cwd, env, stdin }
}

/// Frames of a `Content-Length` stream.
fn frames(bytes: &[u8]) -> Vec<Value> {
    let mut out = Vec::new();
    let text = String::from_utf8_lossy(bytes);
    let mut rest: &str = &text;
    while let Some(at) = rest.find("Content-Length:") {
        rest = &rest[at + "Content-Length:".len()..];
        let Some(end) = rest.find("\r\n\r\n") else { break };
        let Ok(len) = rest[..end].trim().parse::<usize>() else { break };
        let body_start = end + 4;
        let Some(body) = rest.get(body_start..body_start + len) else { break };
        if let Ok(v) = serde_json::from_str(body) {
            out.push(v);
        }
        rest = &rest[body_start + len..];
    }
    out
}

fn serve_case(schemas: &Schemas, label: &str, case: &TomlCase, out: &Out, problems: &mut Vec<String>) -> usize {
    let requests = frames(case.stdin.as_deref().unwrap_or_default());
    let methods: BTreeMap<String, String> =
        requests.iter().filter_map(|r| Some((r.get("id")?.to_string(), r.get("method")?.as_str()?.to_string()))).collect();
    let mut n = 0;
    for resp in frames(out.stdout.as_bytes()) {
        let id = resp.get("id").map(Value::to_string).unwrap_or_default();
        let method = methods.get(&id).cloned().unwrap_or_default();
        let label = format!("{label} response id {id} ({method})");
        if let Some(result) = resp.get("result") {
            let args = vec![method.clone()];
            match method.as_str() {
                "export" if result.is_array() => {}
                "initialize" | "shutdown" | "export" => {}
                "ir" if result.get("$schema").is_some() => {}
                _ => {
                    n += 1;
                    match schema_of(&args, result) {
                        Some(s) => schemas.check(s, result, &label, problems),
                        None => problems.push(format!("{label}: no schema for the method")),
                    }
                }
            }
        } else if let Some(data) = resp.get("error").and_then(|e| e.get("data")) {
            n += 1;
            schemas.check("error", &serde_json::json!({ "error": data }), &label, problems);
        }
    }
    n
}

fn toml_cases(schemas: &Schemas, problems: &mut Vec<String>) -> usize {
    let mut n = 0;
    let mut files = glob(&common::conformance(), "toml");
    files.sort();
    for path in files {
        let case = toml_case(&path);
        let is_serve = case.args.first().map(String::as_str) == Some("serve");
        let is_real = path.parent().and_then(|p| p.file_name()).is_some_and(|n| n == "real");
        // The real fixture: every report command also runs with --json.
        let extra = is_real
            && !wants_json(&case.args)
            && matches!(case.args.first().map(String::as_str), Some("brief" | "check" | "model" | "read" | "search" | "impact" | "import"));
        if !(is_serve || wants_json(&case.args) || extra) {
            continue;
        }
        let scratch = common::Scratch::new("json");
        let root = scratch.path().join("case");
        common::copy_tree(&case.base, &root);
        let rel = case.cwd.strip_prefix(&case.base).unwrap_or(Path::new(""));
        let cwd = if rel.as_os_str().is_empty() { root.clone() } else { root.join(rel) };
        let env: Vec<(String, String)> = case
            .env
            .iter()
            .map(|(k, v)| {
                // ADM_ROOT and file paths in the environment are relative to the case's cwd.
                (k.clone(), v.clone())
            })
            .collect();
        let label = path.strip_prefix(common::conformance()).unwrap_or(&path).display().to_string();
        if is_serve {
            let out = run(&cwd, &case.args, &env, case.stdin.as_deref());
            n += serve_case(schemas, &label, &case, &out, problems);
            continue;
        }
        let mut args = case.args.clone();
        if extra {
            args.push("--json".into());
        }
        let out = run(&cwd, &args, &env, case.stdin.as_deref());
        n += 1;
        let expected = if extra { None } else { std::fs::read_to_string(path.with_extension("stdout")).ok() };
        if let Some((_, actual)) =
            check_output(schemas, &format!("{label} `{}`", args.join(" ")), &args, &out, expected.as_deref(), (&cwd, &root), problems)
        {
            std::fs::write(path.with_extension("stdout"), actual + "\n").expect("write golden");
        }
    }
    n
}

#[test]
fn every_json_output_fits_its_schema_and_golden() {
    let schemas = Schemas::load();
    let mut problems = Vec::new();
    let n = md_cases(&schemas, &mut problems) + toml_cases(&schemas, &mut problems);
    assert!(n > 40, "only {n} JSON outputs found");
    assert!(problems.is_empty(), "{} of {n} JSON outputs failed:\n{}", problems.len(), problems.join("\n"));
}
