//! `adm`: the command line surface. Finds the own model, picks text or JSON, sets the exit code.

use adm_core::command::{self, Anchor, CmdError, Context, ErrorReport, Failure};
use adm_core::render;
use clap::{Args, Parser, Subcommand};
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

mod serve;

const TOP_HELP: &str = "\
Agent domain model engine

Usage: adm [OPTIONS] <COMMAND>

Model & Guidance:
  init     Initialize a folder as an adm model root
  brief    Print the session brief: map, model-wide policies, and awareness
  model    Show one model element: Entity, Policy, or Service
  guide    Print an on-demand guide (`modeling`, `upgrade`)

Instances & Activities:
  read     Show one instance in its Aggregate view unit
  search   Find instances by conditions, patterns, and references
  run      Run a declared `run` activity (`op`, `method`, `service`)

Verification & Impact:
  check    Check declarations, closed places, and instances
  impact   Show what follows a change to an element before making it

Data & Host Integration:
  export   Write every instance of an Entity as canonical JSONL
  import   Check canonical JSONL and write it into the Entity's medium
  ir       Print the standard model data (IR) as JSON
  schema   Print the JSON Schema for one Entity's canonical instance form
  prompt   Print the base agent working prompt shipped with adm
  serve    Serve JSON-RPC 2.0 over stdio for host programs

Options:
      --root <PATH>  Model root directory for model-targeting commands (overrides ADM_ROOT and cwd search)
  -h, --help         Print help
  -V, --version      Print version

Run `adm <COMMAND> --help` for options on a specific command.";

#[derive(Args)]
struct RootArg {
    /// Model root directory (overrides ADM_ROOT and cwd search; symmetric with `adm serve`'s `root`)
    #[arg(long, value_name = "PATH")]
    root: Option<PathBuf>,
}

#[derive(Parser)]
#[command(
    name = "adm",
    version = adm_core::VERSION,
    about = "Agent domain model engine",
    disable_help_subcommand = true,
    override_help = TOP_HELP
)]
struct Cli {
    /// Model root directory for model-targeting commands (overrides ADM_ROOT and cwd search)
    #[arg(long, value_name = "PATH")]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum GuideCmd {
    /// Design, review, evolve, revise, and script a model
    Modeling {
        /// A part of the modeling guide (`evolution`, `judgment`, `revision`, `syntax`, `scripts`)
        part: Option<String>,
    },
    /// Upgrade an existing model to a newer adm version
    Upgrade {
        /// Baseline `adm` SemVer version to filter model-affecting transitions
        #[arg(long, value_name = "SEMVER")]
        from: Option<String>,
    },
    #[command(external_subcommand)]
    Other(Vec<String>),
}

#[derive(Subcommand)]
enum Cmd {
    // --- Model & Guidance ---
    /// Initialize a folder as an adm model root with an empty .adm/model.adm
    Init {
        /// The folder to initialize (default: the working directory)
        dir: Option<PathBuf>,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Print the session brief: map, model-wide policies, and awareness
    Brief {
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Show one element of the model: an Entity, a model-wide Policy, or a Service
    #[command(after_help = "For the model map, run `adm brief`.")]
    Model {
        /// `<Entity>`, `<Policy>`, `<Service>`, or `<Entity>.<member>` (redirects to the root Entity)
        target: String,
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Print an on-demand guide that ships with adm: `adm guide` lists them
    Guide {
        /// Output machine-readable JSON
        #[arg(long, global = true)]
        json: bool,
        #[command(subcommand)]
        topic: Option<GuideCmd>,
    },

    // --- Instances & Activities ---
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
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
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
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Run a declared `run` activity: `adm run [--json] <target> [--] [args…]`
    ///
    /// Everything after `<target>` goes to the command as it is; one `--` right after the target
    /// only marks the end of adm's own arguments.
    Run {
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON (captured mode with timeout and output caps)
        #[arg(long)]
        json: bool,
        /// `<Entity>.<op|method>` or `<service>`
        target: String,
        /// Passed to the command as they are
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    // --- Verification & Impact ---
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
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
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
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },

    // --- Data & Host Integration ---
    /// Write every instance of an Entity as canonical JSONL
    Export {
        entity: String,
        /// Write to this file instead of standard output
        #[arg(long)]
        out: Option<PathBuf>,
        #[command(flatten)]
        root: RootArg,
    },
    /// Check canonical JSONL against the declaration and write it into the Entity's medium
    Import {
        entity: String,
        /// Input file, or `-` (default) for standard input
        file: Option<String>,
        /// Only check
        #[arg(long)]
        dry_run: bool,
        #[command(flatten)]
        root: RootArg,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Print the standard model data (IR) as JSON
    Ir {
        #[command(flatten)]
        root: RootArg,
        /// Format errors as JSON too (output is already JSON)
        #[arg(long)]
        json: bool,
    },
    /// Print the JSON Schema for one Entity's canonical instance form
    Schema {
        /// Root Entity name
        entity: String,
        #[command(flatten)]
        root: RootArg,
        /// Format errors as JSON too (output is already JSON)
        #[arg(long)]
        json: bool,
    },
    /// Print the base agent working prompt shipped with adm (no model root needed)
    Prompt {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Serve JSON-RPC 2.0 over standard input and output (Content-Length framing) for host programs
    Serve,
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
/// is not "none": the error names it and why.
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
            let r = command::modelview::run(ctx, target)?;
            Ok(outcome(&r, render::model(&r), false))
        }
        Cmd::Run { json: true, target, args, .. } => {
            let r = command::run::run(ctx, target, args, true)?;
            let mut o = outcome(&r, String::new(), false);
            o.exit = u8::try_from(r.exit_code).unwrap_or(1);
            o.own_header = true;
            Ok(o)
        }
        Cmd::Run { json: false, target, args, .. } => {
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
        Cmd::Export { entity, out, .. } => {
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
        Cmd::Ir { .. } => {
            let r = command::ir::run(ctx)?;
            let text = serde_json::to_string_pretty(&r).unwrap_or_default() + "\n";
            let mut o = outcome(&r, text, false);
            o.own_header = true;
            Ok(o)
        }
        Cmd::Schema { entity, .. } => {
            let v = command::ir::instance_schema(ctx, entity)?;
            let text = serde_json::to_string_pretty(&v).unwrap_or_default() + "\n";
            Ok(Outcome { text, raw: None, json: v, exit: 0, own_header: true })
        }
    }
}

fn cmd_root(cmd: &Cmd) -> Option<&std::path::Path> {
    match cmd {
        Cmd::Brief { root, .. }
        | Cmd::Model { root, .. }
        | Cmd::Read { root, .. }
        | Cmd::Search { root, .. }
        | Cmd::Run { root, .. }
        | Cmd::Check { root, .. }
        | Cmd::Impact { root, .. }
        | Cmd::Export { root, .. }
        | Cmd::Import { root, .. }
        | Cmd::Ir { root, .. }
        | Cmd::Schema { root, .. } => root.root.as_deref(),
        Cmd::Init { .. } | Cmd::Guide { .. } | Cmd::Prompt { .. } | Cmd::Serve => None,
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
        | Cmd::Ir { json, .. }
        | Cmd::Schema { json, .. } => *json,
    }
}

/// `adm [--root <path>] run [--root <path>] [--json] <target> [--] [args…]`:
/// nothing after `<target>` is an adm flag. `None` when the line is not a `run` call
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
    Some(Cli { root: None, command: Cmd::Run { root: RootArg { root }, json, target, args: argv[i..].to_vec() } })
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

fn is_model_missing_target(e: &clap::Error, argv: &[String]) -> bool {
    if e.kind() != clap::error::ErrorKind::MissingRequiredArgument {
        return false;
    }
    let mut i = 1;
    while i < argv.len() {
        let a = argv[i].as_str();
        if a == "--root" {
            i += 2;
        } else if a.starts_with("--root=") {
            i += 1;
        } else {
            return a == "model" && e.to_string().contains("<TARGET>");
        }
    }
    false
}

/// An argument the command line cannot take. With `--json` it is an `invalid-argument` error document,
/// like every other error; otherwise clap's own message and usage.
fn argument_error(e: clap::Error, argv: &[String]) -> ExitCode {
    use clap::error::ErrorKind;
    let json = argv.iter().skip(1).take_while(|a| a.as_str() != "--").any(|a| a == "--json");
    let model_hint = is_model_missing_target(&e, argv);
    if !json || matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand)
    {
        if model_hint && !json {
            let mut stderr = std::io::stderr().lock();
            let _ = write!(stderr, "{}", e.render());
            let _ = writeln!(stderr, "\nhint: for the model map, run `adm brief`");
            return ExitCode::from(2);
        }
        e.exit();
    }
    let text = e.render().to_string();
    let mut message = text
        .split("\n\n")
        .next()
        .unwrap_or_default()
        .trim_start_matches("error: ")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if model_hint {
        message.push_str(" · for the model map, run adm brief");
    }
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

/// Resolve the user cache root for derived SQLite indexes (`$ADM_CACHE_DIR` > OS standard cache dir).
fn resolve_cache_dir(home: Option<&std::path::Path>) -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os("ADM_CACHE_DIR")
        && !raw.is_empty()
    {
        let expanded = adm_core::layout::expand_home(&raw.to_string_lossy(), home);
        return Some(if expanded.is_absolute() {
            adm_core::layout::clean(&expanded)
        } else if let Ok(cwd) = std::env::current_dir() {
            adm_core::layout::clean(&cwd.join(expanded))
        } else {
            expanded
        });
    }
    #[cfg(target_os = "macos")]
    {
        home.map(|h| h.join("Library/Caches/adm"))
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(|v| PathBuf::from(v).join("adm")).or_else(|| {
            std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()).map(|v| PathBuf::from(v).join("AppData").join("Local").join("adm"))
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_CACHE_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .map(|p| p.join("adm"))
            .or_else(|| home.map(|h| h.join(".cache/adm")))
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
            let home = std::env::var_os("HOME").map(PathBuf::from);
            let cache_dir = resolve_cache_dir(home.as_deref());
            return ExitCode::from(serve::serve(home, std::env::var_os("PATH"), cache_dir));
        }
        Cmd::Prompt { json } => {
            if cli.root.is_some() {
                return reject_root("prompt", *json);
            }
            return prompt(*json);
        }
        Cmd::Guide { json, topic } => {
            if cli.root.is_some() {
                return reject_root("guide", *json);
            }
            match topic {
                None => return guide(None, None, None, *json),
                Some(GuideCmd::Modeling { part }) => return guide(Some("modeling"), part.as_deref(), None, *json),
                Some(GuideCmd::Upgrade { from }) => return guide(Some("upgrade"), None, from.as_deref(), *json),
                Some(GuideCmd::Other(args)) => {
                    let mut is_json = *json;
                    let mut positional: Vec<&str> = Vec::new();
                    let mut i = 0;
                    while i < args.len() {
                        let a = args[i].as_str();
                        if a == "--json" {
                            is_json = true;
                        } else if a == "--root" || a.starts_with("--root=") {
                            return reject_root("guide", is_json || args.iter().any(|x| x == "--json"));
                        } else if a.starts_with('-') {
                            let e = CmdError::cannot_run("invalid-argument", format!("unexpected argument `{a}` for `adm guide`"));
                            if is_json || args.iter().any(|x| x == "--json") {
                                let report = ErrorReport { root: None, anchor: None, error: e };
                                let mut stdout = std::io::stdout().lock();
                                let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
                            } else {
                                eprintln!("error {} {}", e.code, e.message);
                            }
                            return ExitCode::from(2);
                        } else {
                            positional.push(a);
                        }
                        i += 1;
                    }
                    let t = positional.first().copied();
                    let p = positional.get(1).copied();
                    return guide(t, p, None, is_json);
                }
            }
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
    let sub_root = cmd_root(&cli.command);
    if cli.root.is_some() && sub_root.is_some() {
        let e = CmdError::cannot_run("invalid-argument", "`--root` cannot be provided more than once");
        if json {
            let report = ErrorReport { root: None, anchor: None, error: e };
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{}", serde_json::to_string_pretty(&report).unwrap_or_default());
        } else {
            eprintln!("error {} {}", e.code, e.message);
        }
        return ExitCode::from(2);
    }
    let explicit_root = cli.root.as_deref().or(sub_root);
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let cache_dir = resolve_cache_dir(home.as_deref());
    let found = find_root(explicit_root);
    let path = std::env::var_os("PATH");
    let result = found
        .clone()
        .and_then(|(root, anchor)| run(&cli.command, &Context::new(root, anchor, home).with_path(path).with_cache_dir(cache_dir)));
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
