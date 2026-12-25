//! `adm`: the command line surface. Finds the own model, picks text or JSON, sets the exit code.

use adm_core::command::{self, Anchor, CmdError, Context, ErrorReport, Failure};
use adm_core::render;
use clap::{Parser, Subcommand};
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

mod serve;

#[derive(Parser)]
#[command(
    name = "adm",
    version = adm_core::VERSION,
    about = "Agent domain model engine",
    disable_help_subcommand = true,
    after_help = "Prompts & guides: run `adm prompt` for the base working prompt, `adm guide` for on-demand guides (modeling, upgrade), and `adm init` to initialize a model root."
)]
struct Cli {
    /// Model root directory (overrides ADM_ROOT and cwd search; symmetric with `adm serve`'s `root`)
    #[arg(long, global = true, value_name = "PATH")]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print the session brief: the model's map and model-wide policies
    Brief {
        #[arg(long)]
        json: bool,
    },
    /// Print the base agent working prompt shipped with adm (no model root needed)
    Prompt {
        #[arg(long)]
        json: bool,
    },
    /// Print an on-demand guide that ships with adm: `adm guide` lists them
    Guide {
        /// `modeling` or `upgrade`
        topic: Option<String>,
        /// A part of the guide, such as `judgment` in `adm guide modeling judgment`
        part: Option<String>,
        /// Baseline `adm` SemVer version to filter transitions (`adm guide upgrade --from <version>`)
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Initialize a folder as an adm model root with an empty .adm/model.adm
    Init {
        /// The folder to initialize (default: the working directory)
        dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Check declarations, closed places and instances
    Check {
        /// `<Entity>/<id>` to check one instance
        address: Option<String>,
        /// Run `op get` for references to external stores
        #[arg(long)]
        check_external: bool,
        /// Lift the size guard
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
    /// Show one element of the model: an Entity, a model-wide Policy, or a Service
    Model {
        /// `<Entity>`, `<Policy>`, `<Service>`, or `<Entity>.<member>` (redirects to the root Entity)
        target: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Run a declared `run` activity: `adm run [--json] <target> [--] [args…]`
    ///
    /// Everything after `<target>` goes to the command as it is; one `--` right after the target
    /// only marks the end of adm's own arguments (`spec/04` 3.3).
    Run {
        #[arg(long)]
        json: bool,
        /// `<Entity>.<op|method>` or `<service>`
        target: String,
        /// Passed to the command as they are
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Show one instance in its Aggregate view unit
    Read {
        /// `<Entity>/<id>`
        address: String,
        /// A place inside the Aggregate (`Day/day-1`) or one child kind (`Day`)
        inside: Option<String>,
        /// Layers of child instances to open: a number or `all`
        #[arg(long, default_value = "1")]
        depth: command::read::Depth,
        #[arg(long, default_value_t = 0)]
        offset: usize,
        #[arg(long)]
        limit: Option<usize>,
        /// Lift the size guards
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
    /// Find instances by conditions, patterns and references
    Search {
        /// Entities to search (default: every file Entity of the closed world)
        entities: Vec<String>,
        /// `<path> <op> <value>` or `<path> exists|absent`; repeat for AND
        #[arg(long = "where")]
        wheres: Vec<String>,
        /// Search with a Specification's where: `[<Entity>.]<Spec>`
        #[arg(long)]
        spec: Option<String>,
        /// Regular expression over every value and id (case-insensitive by default)
        #[arg(long)]
        pattern: Option<String>,
        #[arg(long)]
        case_sensitive: bool,
        /// Accepted as a no-op for grep habit (case-insensitive is already the default)
        #[arg(short = 'i', hide = true, conflicts_with = "case_sensitive")]
        ignore_case: bool,
        /// Limit --pattern to one field path (or id)
        #[arg(long = "in", value_name = "PATH")]
        in_field: Option<String>,
        /// Include a field path's value in each match; repeat for several
        #[arg(long = "show", value_name = "PATH")]
        show: Vec<String>,
        /// Instances that point at this address
        #[arg(long)]
        ref_to: Option<String>,
        /// Instances that point at or are pointed at by this address
        #[arg(long)]
        related_to: Option<String>,
        /// Count the values of a field path among the matches
        #[arg(long)]
        values: Option<String>,
        /// Only count the matches
        #[arg(long)]
        count: bool,
        /// updated, id or relevance
        #[arg(long)]
        sort: Option<command::search::Sort>,
        #[arg(long, default_value_t = 0)]
        offset: usize,
        #[arg(long)]
        limit: Option<usize>,
        /// Lift the size guard
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
    /// Show what follows a change to an element before making it
    Impact {
        /// `<Entity>`, `<Entity>.<field path>`, `<Entity>.<choice>.<option>`, `<Entity>.<Policy|Spec|method|op>`, `<Policy>`, `<Service>`, or `<Entity>/<id>`
        target: String,
        /// Lift the size guard
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
    /// Write every instance of an Entity as canonical JSONL
    Export {
        entity: String,
        /// Write to this file instead of standard output
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Check canonical JSONL against the declaration and write it into the Entity's medium
    Import {
        entity: String,
        /// Input file, or `-` (default) for standard input
        file: Option<String>,
        /// Only check
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
    /// Serve JSON-RPC 2.0 over standard input and output (Content-Length framing) for host programs
    Serve,
    /// Print the standard model data (IR) as JSON
    Ir {
        /// Print the JSON Schema of one Entity's canonical form instead
        #[arg(long, value_name = "ENTITY")]
        instance_schema: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

/// What a command produced: a report to render and whether it failed.
struct Outcome {
    text: String,
    /// Bytes to write instead of `text` (an op's output, passed through as is).
    raw: Option<Vec<u8>>,
    json: serde_json::Value,
    exit: u8,
    /// The text names the root itself (no `→ model root … (found from cwd)` line).
    own_header: bool,
}

fn outcome<T: Serialize>(report: &T, text: String, failed: bool) -> Outcome {
    let json = serde_json::to_value(report).unwrap_or(serde_json::Value::Null);
    Outcome { text, raw: None, json, exit: u8::from(failed), own_header: false }
}

/// Whether `dir` holds a `.adm/` folder. One that cannot be looked at (permission denied, a sandbox)
/// is not "none": the error names it and why (`D117`).
pub(crate) fn has_model_dir(dir: &std::path::Path) -> Result<bool, String> {
    let p = dir.join(".adm");
    match std::fs::metadata(&p) {
        Ok(md) => Ok(md.is_dir()),
        Err(e) if adm_core::layout::absent(&e) => Ok(false),
        Err(e) => Err(format!("{} cannot be read: {e}", p.display())),
    }
}

fn find_root(explicit: Option<&std::path::Path>) -> Result<(PathBuf, Anchor), CmdError> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let cwd = std::env::current_dir().map_err(|e| CmdError::cannot_run("io-error", format!("cannot read the working directory: {e}")))?;
    if let Some(raw) = explicit {
        let v = raw.to_string_lossy();
        if v.is_empty() {
            return Err(CmdError::cannot_run("invalid-argument", "`--root` cannot be empty"));
        }
        let p = adm_core::layout::expand_home(&v, home.as_deref());
        let p = adm_core::layout::clean(&cwd.join(p));
        if !has_model_dir(&p).map_err(|e| CmdError::cannot_run("io-error", format!("--root points at {}, but {e}", p.display())))? {
            return Err(CmdError::cannot_run("no-model-root", format!("--root points at {}, which has no .adm/", p.display())));
        }
        return Ok((p, Anchor::Explicit));
    }
    if let Some(v) = std::env::var_os("ADM_ROOT").filter(|v| !v.is_empty()) {
        let v = v.to_string_lossy().into_owned();
        let p = adm_core::layout::expand_home(&v, home.as_deref());
        let p = adm_core::layout::clean(&cwd.join(p));
        if !has_model_dir(&p).map_err(|e| CmdError::cannot_run("io-error", format!("ADM_ROOT points at {}, but {e}", p.display())))? {
            return Err(CmdError::cannot_run("no-model-root", format!("ADM_ROOT points at {}, which has no .adm/", p.display())));
        }
        return Ok((p, Anchor::AdmRoot));
    }
    for dir in cwd.ancestors() {
        // A folder that cannot be looked at may be the model root: stop there rather than climb past it.
        if has_model_dir(dir)
            .map_err(|e| CmdError::cannot_run("io-error", format!("looking for a model root from {}, {e}", cwd.display())))?
        {
            return Ok((dir.to_path_buf(), Anchor::Cwd));
        }
    }
    Err(CmdError::cannot_run(
        "no-model-root",
        format!(
            "no model root found from {}: pass --root, set ADM_ROOT, run inside a model root, or start a model with adm guide modeling",
            cwd.display()
        ),
    ))
}

fn run(cmd: &Cmd, ctx: &Context) -> Result<Outcome, CmdError> {
    match cmd {
        Cmd::Brief { .. } => {
            let r = command::brief::run(ctx)?;
            let failed = r.syntax_error.is_some();
            let mut o = outcome(&r, render::brief(&r), false);
            if failed {
                o.exit = 2;
            }
            o.own_header = true;
            Ok(o)
        }
        Cmd::Check { address, check_external, all, .. } => {
            let args = command::check::CheckArgs { target: address.clone(), check_external: *check_external, all: *all };
            let r = command::check::run(ctx, &args)?;
            Ok(outcome(&r, render::check(&r), r.failed()))
        }
        Cmd::Model { target, .. } => {
            let r = command::modelview::run(ctx, target.as_deref())?;
            Ok(outcome(&r, render::model(&r), false))
        }
        Cmd::Run { json: true, target, args } => {
            let r = command::run::run(ctx, target, args, true)?;
            let mut o = outcome(&r, String::new(), false);
            o.exit = u8::try_from(r.exit_code).unwrap_or(1);
            o.own_header = true;
            Ok(o)
        }
        Cmd::Run { json: false, target, args } => {
            let code = command::run::stream(ctx, target, args)?;
            Ok(Outcome {
                text: String::new(),
                raw: None,
                json: serde_json::Value::Null,
                exit: u8::try_from(code).unwrap_or(1),
                own_header: true,
            })
        }
        Cmd::Read { address, inside, depth, offset, limit, all, .. } => {
            let args = command::read::ReadArgs {
                address: address.clone(),
                inside: inside.clone(),
                depth: *depth,
                offset: *offset,
                limit: *limit,
                all: *all,
            };
            let r = command::read::run(ctx, &args)?;
            Ok(outcome(&r, render::read(&r), false))
        }
        Cmd::Search {
            entities,
            wheres,
            spec,
            pattern,
            case_sensitive,
            ignore_case: _,
            in_field,
            show,
            ref_to,
            related_to,
            values,
            count,
            sort,
            offset,
            limit,
            all,
            ..
        } => {
            let args = command::search::SearchArgs {
                entities: entities.clone(),
                wheres: wheres.clone(),
                spec: spec.clone(),
                pattern: pattern.clone(),
                case_sensitive: *case_sensitive,
                in_field: in_field.clone(),
                show: show.clone(),
                ref_to: ref_to.clone(),
                related_to: related_to.clone(),
                values: values.clone(),
                count: *count,
                sort: *sort,
                offset: *offset,
                limit: *limit,
                all: *all,
            };
            let r = command::search::run(ctx, &args)?;
            Ok(outcome(&r, render::search(&r), false))
        }
        Cmd::Impact { target, all, .. } => {
            let r = command::impact::run(ctx, target, *all)?;
            Ok(outcome(&r, render::impact(&r), false))
        }
        Cmd::Export { entity, out } => {
            let (text, n) = command::transfer::export(ctx, entity)?;
            match out {
                Some(path) => {
                    std::fs::write(path, &text).map_err(|e| CmdError::cannot_run("io-error", format!("{}: {e}", path.display())))?;
                    let msg = format!("→ exported {n} instances of {entity} to {}\n", path.display());
                    Ok(Outcome { text: msg, raw: None, json: serde_json::Value::Null, exit: 0, own_header: false })
                }
                None => Ok(Outcome { text, raw: None, json: serde_json::Value::Null, exit: 0, own_header: true }),
            }
        }
        Cmd::Import { entity, file, dry_run, .. } => {
            let (input, label) = match file.as_deref() {
                None | Some("-") => {
                    let mut s = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)
                        .map_err(|e| CmdError::cannot_run("io-error", format!("standard input: {e}")))?;
                    (s, "-".to_string())
                }
                Some(f) => (std::fs::read_to_string(f).map_err(|e| CmdError::cannot_run("io-error", format!("{f}: {e}")))?, f.to_string()),
            };
            let r = command::transfer::import(ctx, entity, &input, &label, *dry_run)?;
            Ok(outcome(&r, render::import(&r), r.failed()))
        }
        Cmd::Serve | Cmd::Prompt { .. } | Cmd::Guide { .. } | Cmd::Init { .. } => {
            unreachable!("main runs these before looking for a model root")
        }
        Cmd::Ir { instance_schema: Some(entity), .. } => {
            let v = command::ir::instance_schema(ctx, entity)?;
            let text = serde_json::to_string_pretty(&v).unwrap_or_default() + "\n";
            Ok(Outcome { text, raw: None, json: v, exit: 0, own_header: true })
        }
        Cmd::Ir { .. } => {
            let r = command::ir::run(ctx)?;
            let text = serde_json::to_string_pretty(&r).unwrap_or_default() + "\n";
            let mut o = outcome(&r, text, false);
            o.own_header = true;
            Ok(o)
        }
    }
}

fn json_flag(cmd: &Cmd) -> bool {
    match cmd {
        Cmd::Export { .. } | Cmd::Serve | Cmd::Prompt { .. } | Cmd::Guide { .. } | Cmd::Init { .. } => false,
        Cmd::Brief { json, .. }
        | Cmd::Model { json, .. }
        | Cmd::Run { json, .. }
        | Cmd::Check { json, .. }
        | Cmd::Read { json, .. }
        | Cmd::Search { json, .. }
        | Cmd::Impact { json, .. }
        | Cmd::Import { json, .. }
        | Cmd::Ir { json, .. } => *json,
    }
}

/// `adm [--root <path>] run [--root <path>] [--json] <target> [--] [args…]`:
/// nothing after `<target>` is an adm flag (`spec/04` 3.3). `None` when the line is not a `run` call
/// with a target (help, duplicate flags, flag-like `--root` values, and missing targets go through clap).
fn parse_run(argv: &[String]) -> Option<Cli> {
    let mut i = 1;
    let mut root: Option<PathBuf> = None;
    while i < argv.len() {
        if argv[i] == "--root" {
            if root.is_some() {
                return None;
            }
            let val = argv.get(i + 1).filter(|v| !v.starts_with('-'))?;
            root = Some(PathBuf::from(val));
            i += 2;
        } else if let Some(val) = argv[i].strip_prefix("--root=") {
            if root.is_some() {
                return None;
            }
            root = Some(PathBuf::from(val));
            i += 1;
        } else {
            break;
        }
    }
    if argv.get(i).map(String::as_str) != Some("run") {
        return None;
    }
    i += 1;
    let mut json = false;
    while i < argv.len() {
        let a = argv[i].as_str();
        if a == "--json" {
            if json {
                return None;
            }
            json = true;
            i += 1;
        } else if a == "--root" {
            if root.is_some() {
                return None;
            }
            let val = argv.get(i + 1).filter(|v| !v.starts_with('-'))?;
            root = Some(PathBuf::from(val));
            i += 2;
        } else if let Some(val) = a.strip_prefix("--root=") {
            if root.is_some() {
                return None;
            }
            root = Some(PathBuf::from(val));
            i += 1;
        } else {
            break;
        }
    }
    let target = argv.get(i).filter(|t| !t.starts_with('-'))?.clone();
    i += 1;
    if argv.get(i).is_some_and(|a| a == "--") {
        i += 1;
    }
    Some(Cli { root, command: Cmd::Run { json, target, args: argv[i..].to_vec() } })
}

enum ArgvRoot {
    Absent,
    Present(PathBuf),
    MissingValue,
}

/// Extract an explicit `--root` value from raw argv (before `--`) for JSON argument-error reporting.
fn root_from_argv(argv: &[String]) -> ArgvRoot {
    let mut i = 1;
    while i < argv.len() {
        let a = argv[i].as_str();
        if a == "--" {
            break;
        }
        if a == "--root" {
            return match argv.get(i + 1) {
                Some(v) if !v.starts_with('-') => ArgvRoot::Present(PathBuf::from(v)),
                _ => ArgvRoot::MissingValue,
            };
        }
        if let Some(val) = a.strip_prefix("--root=") {
            return ArgvRoot::Present(PathBuf::from(val));
        }
        i += 1;
    }
    ArgvRoot::Absent
}

/// Reject `--root` on commands that do not operate on a model root (`prompt`, `guide`, `init`, `serve`).
fn reject_root(cmd_name: &str, json: bool) -> ExitCode {
    let e = CmdError::cannot_run("invalid-argument", format!("`adm {cmd_name}` does not take `--root`"));
    if json {
        let report = ErrorReport { root: None, anchor: None, error: e };
        let mut stdout = std::io::stdout().lock();
        let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    } else {
        eprintln!("error {} {}", e.code, e.message);
    }
    ExitCode::from(2)
}

/// An argument the command line cannot take. With `--json` it is an `invalid-argument` error document,
/// like every other error (`spec/04` 0.3, `D121`); otherwise clap's own message and usage.
fn argument_error(e: clap::Error, argv: &[String]) -> ExitCode {
    use clap::error::ErrorKind;
    let json = argv.iter().skip(1).take_while(|a| a.as_str() != "--").any(|a| a == "--json");
    if !json || matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand)
    {
        e.exit();
    }
    let text = e.render().to_string();
    let message = text
        .split("\n\n")
        .next()
        .unwrap_or_default()
        .trim_start_matches("error: ")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let (root, anchor) = match root_from_argv(argv) {
        ArgvRoot::MissingValue => (None, None),
        ArgvRoot::Present(p) => match find_root(Some(&p)) {
            Ok((r, a)) => (Some(r.to_string_lossy().into_owned()), Some(a)),
            Err(_) => (None, None),
        },
        ArgvRoot::Absent => match find_root(None) {
            Ok((r, a)) => (Some(r.to_string_lossy().into_owned()), Some(a)),
            Err(_) => (None, None),
        },
    };
    let report = ErrorReport { root, anchor, error: CmdError::cannot_run("invalid-argument", message) };
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    ExitCode::from(2)
}

/// `adm prompt [--json]`: fixed base working prompt, no model root needed.
fn prompt(json: bool) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let report = adm_core::guide::prompt();
    if json {
        let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    } else {
        let _ = write!(stdout, "{}", report.text);
    }
    ExitCode::SUCCESS
}

/// `adm guide [topic [part]] [--from <ver>] [--json]`: fixed text and upgrade metadata, no model root needed.
fn guide(topic: Option<&str>, part: Option<&str>, from: Option<&str>, json: bool) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    match adm_core::guide::report(topic, part, from) {
        Ok(report) => {
            if json {
                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            } else {
                let _ = write!(stdout, "{}", adm_core::guide::render_text(&report));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            let exit = match e.failure {
                Failure::CannotRun => 2,
                Failure::Failed => 1,
            };
            if json {
                let report = ErrorReport { root: None, anchor: None, error: e };
                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            } else if e.arrow {
                let _ = writeln!(stdout, "→ {}", e.message);
            } else {
                eprintln!("error {} {}", e.code, e.message);
            }
            ExitCode::from(exit)
        }
    }
}

/// `adm init [dir] [--json]`: create an empty `.adm/model.adm` if missing; leave existing files untouched.
fn init(dir: Option<&std::path::Path>, json: bool) -> ExitCode {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let result = std::env::current_dir()
        .map_err(|e| CmdError::cannot_run("io-error", format!("cannot read the working directory: {e}")))
        .and_then(|cwd| {
            let root = match dir {
                Some(d) => {
                    let expanded = adm_core::layout::expand_home(&d.to_string_lossy(), home.as_deref());
                    adm_core::layout::clean(&cwd.join(expanded))
                }
                None => cwd,
            };
            command::init::run(&root, home.as_deref())
        });
    let mut stdout = std::io::stdout().lock();
    match result {
        Ok(report) => {
            if json {
                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            } else {
                let _ = write!(stdout, "{}", render::init(&report));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            let exit = match e.failure {
                Failure::CannotRun => 2,
                Failure::Failed => 1,
            };
            if json {
                let report = ErrorReport { root: None, anchor: None, error: e };
                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            } else {
                eprintln!("error {} {}", e.code, e.message);
            }
            ExitCode::from(exit)
        }
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    let cli = match parse_run(&argv) {
        Some(cli) => cli,
        None => match Cli::try_parse_from(&argv) {
            Ok(cli) => cli,
            Err(e) => return argument_error(e, &argv),
        },
    };
    match &cli.command {
        Cmd::Serve => {
            if cli.root.is_some() {
                return reject_root("serve", false);
            }
            return ExitCode::from(serve::serve(std::env::var_os("HOME").map(PathBuf::from), std::env::var_os("PATH")));
        }
        Cmd::Prompt { json } => {
            if cli.root.is_some() {
                return reject_root("prompt", *json);
            }
            return prompt(*json);
        }
        Cmd::Guide { topic, part, from, json } => {
            if cli.root.is_some() {
                return reject_root("guide", *json);
            }
            return guide(topic.as_deref(), part.as_deref(), from.as_deref(), *json);
        }
        Cmd::Init { dir, json } => {
            if cli.root.is_some() {
                return reject_root("init", *json);
            }
            return init(dir.as_deref(), *json);
        }
        _ => {}
    }
    let json = json_flag(&cli.command);
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let found = find_root(cli.root.as_deref());
    let path = std::env::var_os("PATH");
    let result = found.clone().and_then(|(root, anchor)| run(&cli.command, &Context::new(root, anchor, home).with_path(path)));
    let mut stdout = std::io::stdout().lock();
    let code = match result {
        Ok(out) => {
            if json {
                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&out.json).unwrap_or_default());
            } else {
                if let (Ok((root, Anchor::Cwd)), false) = (&found, out.own_header) {
                    let _ = writeln!(stdout, "→ model root {} (found from cwd)", root.display());
                }
                match &out.raw {
                    Some(bytes) => {
                        let _ = stdout.write_all(bytes);
                    }
                    None => {
                        let _ = write!(stdout, "{}", out.text);
                    }
                }
            }
            out.exit
        }
        Err(e) => {
            let exit = match e.failure {
                Failure::CannotRun => 2,
                Failure::Failed => 1,
            };
            if json {
                let (root, anchor) = match &found {
                    Ok((r, a)) => (Some(r.to_string_lossy().into_owned()), Some(*a)),
                    Err(_) => (None, None),
                };
                let report = ErrorReport { root, anchor, error: e };
                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            } else if e.arrow {
                if let Ok((root, Anchor::Cwd)) = &found {
                    let _ = writeln!(stdout, "→ model root {} (found from cwd)", root.display());
                }
                let _ = writeln!(stdout, "→ {}", e.message);
            } else {
                eprintln!("error {} {}", e.code, e.message);
            }
            exit
        }
    };
    ExitCode::from(code)
}
