# Writing Scripts for `adm` Models

Use these rules when writing or editing scripts that support an `adm` model: `.adm/scripts/` `run` scripts (`op`, `method`, or `service`), `.adm/skills/.../scripts/` step helpers, instance-specific scripts, or ad-hoc model helper scripts. Do **not** apply these rules to external software repositories that are the subject of your work—follow those projects' own conventions instead.

---

## 1. When to Script and Where to Put It

- **Code comes last**: Extract mechanical steps (parsing, extraction, aggregation, external DB/API queries, format conversion) into scripts only after inputs and outputs stabilize. Keep shifting judgment and exploration in prose.
- **Place by lifespan and role**:
  - One-off script for the current session → `/tmp` or inline execution (leave nothing in the workspace).
  - Standalone `run` command script (`op`, `method`, or `service`) → `.adm/scripts/` (invoked via `adm run <target>`).
  - Multi-step `skill` procedure helper (`op`, `method`, or `service`) → `.adm/skills/<skill-name>/scripts/`.
  - Instance-specific script → sibling attachment folder `<id>/` beside that instance.

---

## 2. `adm` CLI and `run` Contracts

- **Read `adm` through machine outputs, never by scraping text**:
  - Single instance: `adm read <address> --json` (exact typed canonical JSON under `data`).
  - Filtered list / scalar projection / reverse refs / counts: `adm search … --json` (supports `--where`, `--spec`, `--pattern` + `--in`, `--show`, `--ref-to`, `--related-to`, `--values`, `--count`; pass `--all` when you need every match). Always check the report's `notes` array for unverified/skipped warnings (`unreadable_places`, `invalid_values`, `incomparable_dates`, `external_outgoing_not_listed`) rather than treating incomplete results as authoritative.
  - Cross-model reads: pass `--root <path>` to target another model root explicitly (symmetric with `adm serve`'s `root`).
  - Full Entity dump: `adm export <Entity>` (canonical JSONL, one instance per line with top-level `"id"`).
  - Model IR / Entity JSON Schema: `adm ir` or `adm schema <Entity>`.
  - Validation: `adm check --json` or `adm check <address> --json`.
  - Bulk validated write into a built-in medium: pipe canonical JSONL into `adm import <Entity>` (test with `--dry-run` first).
  - **Never open `adm`'s derived SQLite index cache directly.** It is a pure derived cache stored outside the model root whose internal schema may change.
- **Activity `run` execution rules (`op`, `method`, `service`)**:
  - `adm` executes `run <command>` **without a shell** (whitespace-split with `'...'`/`"..."` quoting only—no pipes, globs, or `$VAR` expansion). Put any multi-step logic inside the script file.
  - Working directory and `ADM_ROOT` are set automatically to this model's root, so calling `adm` inside the script targets the same model without extra flags.
  - Inherited environment variables are passed through as-is.
  - Direct CLI `adm run <target> [args…]` streams `stdout`/`stderr` and returns the exit code without time or size limits. Engine-captured calls (`op get` via `adm read`/`adm check`, `adm run --json`, and `adm serve` `run`) enforce the default execution guards (**30 seconds** timeout, **1 MiB** `stdout` limit, **1 MiB** captured `stderr` cap).
- **`op get` contract (`repository external`)**:
  - Print a single canonical JSON object to `stdout` matching the Entity's declared fields and child Entities. Top-level `"id"` is optional; if present, it must match the requested `<id>`.
  - When the requested `<id>` does **not** exist, print `null` to `stdout` and exit **`0`**.
  - On actual failure (network, auth, DB error), print a concise cause to `stderr` and exit non-zero.
  - For a self-managed SQLite DB stored inside the model root, place the `.db` file **outside `adm_instances/`** (e.g., `data/store.db`) and have `op get` return the full Aggregate as canonical JSON.

---

## 3. Self-Containment and Model Alignment

- **Make scripts complete end-to-end**: Accept minimal arguments (an instance address `<Entity>/<id>` or input file path) and read needed fields via `adm` CLI rather than forcing the caller to extract fields onto the command line.
- **Never hardcode per-instance values**: Read budgets, deadlines, thresholds, and URLs from instances via `adm read --json` or accept them as arguments.
- **Keep domain rules in `.adm/model.adm`**: Any `Policy` or `Specification` rule encoded in a script (e.g., "sum only `confirmed` bookings", "flag over-budget > 110%") must have its source of truth declared in `.adm/model.adm`. Update the script whenever the declaration changes.

---

## 4. Runtime and Dependency Hygiene

`adm` does not bundle a scripting runtime—it invokes whatever executables are already available on the machine. Keep the workspace clean and scripts reproducible in a single command:

1. **Prefer existing runtimes and standard libraries**: For HTTP, JSON/CSV/text processing, SQLite, or `adm` CLI composition, use standard libraries of runtimes already installed (`python3`, `node`, `bun`, POSIX tools) with zero external dependencies.
2. **Isolate third-party dependencies when needed**: Avoid scattering `.venv/` or `node_modules/` directories inside `.adm/skills/` or the model root. Prefer isolated single-file execution when the user's environment supports it (for example, Python PEP 723 `# /// script` inline metadata with `uv run`, or single-file `bun` scripts).
3. **Never install global packages or new runtimes without user consent**: Do not install global packages (`pip install`, `npm i -g`), new language runtime versions, or system binaries (`ffmpeg`, `poppler`, etc.) without explaining why and getting explicit user approval first.

---

## 5. Safety, Output Shape, and Secret Separation

- **Lightest tool first**: Do not pull in a headless browser or heavy framework when plain HTTP or text parsing suffices.
- **Thin, structured `stdout`; diagnostics on `stderr`**: Keep `stdout` compact so it does not fill the agent's context window. Save bulky payloads to a file and print the path plus a summary. Send progress, debug logs, and errors to `stderr`.
- **Timeouts and explicit failures**: Set timeouts on network and subprocess calls. On failure, write a one-line cause to `stderr` and exit non-zero—never return an empty result silently.
- **Separate secrets from code, model, and outputs**: `adm` passes the session's environment variables to `run` commands and does not manage secrets itself. Read API keys, tokens, and passwords from environment variables (or OS keychain / external credential files)—never put secret values in scripts, `.adm/model.adm`, instances, `SKILL.md`, CLI arguments, `stdout`, or `stderr`. If a required variable is missing, exit non-zero with a clear `stderr` message naming the variable so the user or host can supply it.
- **Separate reads from writes and support `--dry-run`**: Keep read-only lookup scripts (such as `op get` and query `op`s) free of side effects and separate from state-changing scripts (persistence `op`s, `method`s, and `service`s that write, delete, send, or pay), and add `--dry-run` to hard-to-reverse actions where practical.

---

## 6. Paired Documentation

Document every persistent script in its owning `description` (for `run` activities) or `SKILL.md` (for `skill` helpers) so future sessions can invoke it without reading the source:

1. Exact command and arguments (e.g., `python3 scripts/parse-confirmation.py <email-file>`).
2. Required environment variable names or credential sources (never values).
3. Output format and failure handling.
4. Any model `Policy` or `Specification` names encoded in the script so future model revisions stay in sync.
