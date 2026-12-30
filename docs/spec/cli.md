# `adm` Command-Line Interface (CLI) Specification

- **Document**: `docs/spec/cli.md`
- **Target Baseline**: `adm v0.3`
- **Related Specs**: [Index](index.md) · [Declaration Language](language.md) · [Storage & Awareness](storage-and-awareness.md) · [Protocol](protocol.md) · [Diagnostics](diagnostics.md)

This document specifies the normative CLI contract for all 15 `adm` commands, model root resolution, exit codes, JSON output mode, query semantics, output size guards, the unified `Note` catalog, and `adm run` execution behavior.

---

## 1. Global Invocation and Root Resolution

```text
adm [--root <PATH>] <COMMAND> [OPTIONS] [ARGS...]
adm --version | -V
adm --help | -h
```

### 1.1 Command Classification (15 Commands)

| Category | Commands | Accepts `--root`? | Requires `.adm/model.adm`? |
|---|---|---|---|
| **Rootless / Standalone** (4) | `init`, `guide`, `prompt`, `serve` | **MUST reject** (`invalid-argument`, exit `2`; omitted from subcommand `--help`) | No (`init` takes optional `[DIR]` positional arg; `serve` takes per-request `root`) |
| **Model-Targeting** (11) | `brief`, `model`, `read`, `search`, `run`, `check`, `impact`, `export`, `import`, `ir`, `schema` | **Yes** (before or after subcommand; duplicate `--root` MUST fail with `invalid-argument`) | Yes |

Top-level `adm --help` groups all 15 commands into four sections:
- **Model & Guidance**: `init`, `brief`, `model`, `guide`
- **Instances & Activities**: `read`, `search`, `run`
- **Verification & Impact**: `check`, `impact`
- **Data & Host Integration**: `export`, `import`, `ir`, `schema`, `prompt`, `serve`

### 1.2 Model Root Resolution Precedence

For all 11 model-targeting commands, the model root and its `anchor` MUST be resolved in strictly this order:

1. **Explicit flag (`--root <PATH>`)** → `anchor: "explicit"`.
   - Empty value (`--root ""`) MUST fail with `invalid-argument` (exit `2`).
   - Leading `~` / `~/` expands against `$HOME`; relative paths resolve against `cwd` and are lexically cleaned.
   - If `<PATH>/.adm/` is missing or not a directory, MUST fail with `no-model-root` (exit `2`).
2. **Environment variable (`ADM_ROOT`)** (when non-empty) → `anchor: "adm_root"`.
   - Same `~` expansion, `cwd` resolution, and `.adm/` existence check (`no-model-root`, exit `2`).
3. **Upward directory search from `cwd`** → `anchor: "cwd"`.
   - Walks `cwd` and its ancestors in order, stopping at the first directory containing `.adm/`.
   - If checking an ancestor's `.adm` fails with an I/O error other than NotFound/NotADirectory (e.g., permission denied), MUST stop and return `io-error` (exit `2`) rather than climbing past it.
   - If no ancestor contains `.adm/`, MUST fail with `no-model-root` (exit `2`).

**Text-mode `cwd` banner**: When `anchor == "cwd"` and `--json` is NOT set, commands that do not print their own root header (`check`, `model`, `read`, `search`, `impact`, `export --out`, and arrow-result errors) MUST print a first line to `stdout`:

```text
→ model root <absolute-path> (found from cwd)
```

Commands with their own root header (`brief`, `ir`, `schema`, `export` to stdout, `run`) MUST NOT prepend this line.

### 1.3 Derived Index Cache Directory (`ADM_CACHE_DIR`)

`adm` stores derived SQLite indexes outside model roots under the user cache directory so read and check commands never mutate any model directory ([Storage & Awareness §7](storage-and-awareness.md#7-derived-index-user-cache-directory)). Setting a non-empty `ADM_CACHE_DIR` environment variable overrides the default OS cache root (`~/Library/Caches/adm` on macOS, `$XDG_CACHE_HOME/adm` or `~/.cache/adm` on Linux/Unix, `%LOCALAPPDATA%\adm` on Windows) for both CLI commands and `adm serve`.

---

## 2. Exit Codes, Error Format, and `--json`

### 2.1 Exit Codes

| Exit Code | Meaning | Typical Cases |
|---|---|---|
| `0` | Success | Command completed with no blocking errors (warnings alone stay `0`). |
| `1` | Command ran and failed (`Failure::Failed`) | `check` found ≥1 errors; `import` validation failed; `not-found`; `export-blocked`; `agent-activity`; `spec-without-where`; `run-failed`; `parse-error` on `read`/single `check`; `adm serve` framing/UTF-8 read error. |
| `2` | Command could not run (`Failure::CannotRun`) | `invalid-argument` (including clap usage errors and `--root` on rootless commands); `no-model-root`; `no-model-declared`; `declaration-errors`; `syntax-error` (including `brief` with a syntax error); `io-error`; `index-error`; `external` (on `export`/`import`); `stale-import` (on `import`). |
| Child exit code | Pass-through (`adm run`) | `adm run` exits with the executed command's exit code (non-representable codes map to `1`). |

### 2.2 Stable `CmdError` Codes

| Code | Failure Class (Exit) | Description |
|---|---|---|
| `invalid-argument` | `cannot_run` (`2`) | Invalid CLI flags, unknown Entity/activity, invalid `--where`/`--pattern`/`--sort`/`--from`, empty `--root`, `--root` on rootless command. |
| `no-model-root` | `cannot_run` (`2`) | No `.adm/` directory found via `--root`, `ADM_ROOT`, or upward `cwd` search. |
| `no-model-declared` | `cannot_run` (`2`) | `.adm/model.adm` is blank/comments-only (undeclared) when running a strict command. |
| `syntax-error` | `cannot_run` (`2`) | `.adm/model.adm` failed UTF-8 decoding or parsing. |
| `declaration-errors` | `cannot_run` (`2`) | Strict instance command (`read`, `search`, `export`, `import`) blocked by Layer 1 declaration errors. |
| `io-error` | `cannot_run` (`2`) | Filesystem read/write/lock error, concurrent `jsonl` modification during `import`, or unreadable `cwd`. |
| `index-error` | `cannot_run` (`2`) | Derived SQLite index failure. |
| `external` | `cannot_run` (`2`) | `export` or `import` invoked on an `external` Entity. |
| `stale-import` | `cannot_run` (`2`) | `.adm/import-*` directory exists from an interrupted import. |
| `not-found` | `failed` (`1`, arrow) | Target element, instance, child path, or guide topic/part does not exist. |
| `parse-error` | `failed` (`1`, arrow) | Target instance file cannot be parsed or is blocked by unreadable places (`read`, single `check`). |
| `agent-activity` | `failed` (`1`, arrow) | Target `run` activity or `op get` is prose-only or a Skill (performed by agent, not engine). |
| `spec-without-where` | `failed` (`1`, arrow) | `search --spec` targeted a Specification that declares only prose `criteria` (no `where`). |
| `export-blocked` | `failed` (`1`) | `export` refused due to symlinks, unreadable places, or Layer 3 format errors. |
| `run-failed` | `failed` (`1`) | Child process failed to start, timed out, exceeded `max_stdout`, or `op get` violated its contract. |
| `internal` | `failed` (`1`) | Unexpected internal serialization/version error. |

### 2.3 Text vs. `--json` Output Channels

- **Text mode (default)**:
  - Normal reports and `arrow` results (`→ <message>`) write to `stdout`.
  - Non-arrow errors write `error <code> <message>` to `stderr`.
  - Argument parsing errors write usage diagnostics to `stderr` (exit `2`).
- **JSON mode (`--json`)**:
  - Supported on all commands except `export` (which already outputs canonical JSONL) and `serve` (which speaks JSON-RPC).
  - Every successful output writes a single pretty-printed JSON document to `stdout` conforming to its corresponding schema in [`schemas/`](../../schemas/).
  - Every error—**including** CLI argument parsing errors when `--json` is present before `--`—writes a single `ErrorReport` (`schemas/error.json`) to `stdout` (`{"root"?, "anchor"?, "error": {"code", "message"}}`) and exits with `1` or `2`.

---

## 3. Command Specifications (All 15 Commands)

### 3.1 `adm prompt [--json]`
Prints the embedded base agent working prompt (`rules.md`) shipped with the binary. Requires no model root. `--json` conforms to [`schemas/prompt.json`](../../schemas/prompt.json) (`{ adm_version, text }`).

### 3.2 `adm guide [modeling [PART] | upgrade [--from <SEMVER>]] [--json]`
Prints the guide index (no subcommand), a guide (`modeling`, `upgrade`), or a modeling sub-part (`evolution`, `judgment`, `revision`, `syntax`, `scripts`).
- `--from <SEMVER>` is a subcommand option on `adm guide upgrade` only; rejects invalid SemVer or `from > current` with `invalid-argument` (exit `2`).
- Unrecognized guide names (such as legacy `adm guide rules`) fail with `not-found` (exit `1`).
- `--json` conforms to [`schemas/guide.json`](../../schemas/guide.json). See [Versioning §5](versioning.md#5-adm-guide-upgrade-contract).

### 3.3 `adm init [DIR] [--json]`
Initializes `DIR` (default: `cwd`) as a model root by creating `.adm/` and an empty `.adm/model.adm` if missing.
- MUST NOT modify an existing `.adm/model.adm` and MUST NOT create or modify `AGENTS.md` or other provider files.
- Reports `status`: `"created"` | `"undeclared"` | `"declared"`.
- `--json` conforms to [`schemas/init.json`](../../schemas/init.json).

### 3.4 `adm brief [--json]`
Prints the session entry map: model header & summary, `## Map` (top-level Entities and Services in declaration order, with file counts and `→ policies:` / `→ methods:` title signposts), `## Model Policies` (verbatim source), and `## Awareness` (`.admaware` grouped by source model, or a 2-line `→ none` hint when empty).
- Undeclared model: sets `model_declared: false`, exits `0`.
- Syntax error: sets `syntax_error`, exits **`2`**.
- Layer 1 errors: sets `declaration_errors > 0` and `instance_data_skipped: true`, omits counts, exits `0`.
- Unreadable places in file entities: appends `Note::UnreadablePlaces`.
- Deprecation warnings (`deprecated-*`): sets `deprecation_warnings > 0` and surfaces a 1-line upgrade signpost in text output.
- `--json` conforms to [`schemas/brief.json`](../../schemas/brief.json).

### 3.5 `adm model <TARGET> [--json]`
Displays one model element in full (`<TARGET>` is required; omitting `<TARGET>` fails with `invalid-argument`, exit `2`, with a hint pointing to `adm brief`):
- `<Entity>` (root): verbatim declaration, `## References` (`outgoing`/`incoming`), `## Methods` (`skill`/`run`), `## Repository` (resolved place, count, `op` call modes), and `## Instance Template`.
- `<Policy>` (model-wide): verbatim declaration with `reach: { kind: "model_wide" }`.
- `<Service>`: verbatim declaration plus `skill` or `run` metadata.
- **Redirect**: If `TARGET` is a child `entity` name, an Entity-level `policy` name, or `<Entity>.<member>` (child Entity, field path, choice option, Policy, Spec, method, or op), returns `kind: "redirect"` with `inside: [<root-Entity>, ...]`.
- Unknown `TARGET`: `not-found` (exit `1`).
- `--json` conforms to [`schemas/model.json`](../../schemas/model.json).

### 3.6 `adm read <ADDRESS> [INSIDE] [--depth <N|all>] [--offset <N>] [--limit <N>] [--all] [--json]`
Displays one root instance `<Entity>/<id>` (or a sub-target `INSIDE`) in its Aggregate view unit. Requires 0 declaration errors.
- `INSIDE` selection:
  - Omitted: root instance.
  - Even `/`-separated segments (e.g., `Day/day-1`, `Day/day-1/Stop/namba`): that child instance.
  - Odd `/`-separated segments (e.g., `Day`, `Day/day-1/Stop`): that child Entity kind inside the root or parent child instance.
- `--depth`: Non-negative integer or `all` (default: `1`). Deeper child instances are folded into `collapsed` with field/child counts and an `adm read` expansion command.
- `--offset` (default `0`) and `--limit`: Paginate the outermost shown child kinds; pagination metadata populates `truncated`.
- **Size guards** (lifted by `--all`):
  - `CHILD_GUARD = 50` child instances per kind per layer (when `--limit` is omitted).
  - `OUTPUT_GUARD = 32,768` bytes (`32 KiB`) for text rendering.
- If the target file cannot be parsed or is blocked by an unreadable place/symlink, MUST fail with `parse-error` (exit `1`) rather than `not-found`.
- For `external` Entities: invokes `op get <id>` (if `run`), or returns `agent-activity` (if `skill`/prose).
- `--json` conforms to [`schemas/read.json`](../../schemas/read.json).

### 3.7 `adm search [ENTITIES...] [OPTIONS]`
Searches file-medium instances across the model. Requires 0 declaration errors.
- **Entity scope**: Defaults to all file-medium root Entities. Naming an `external` Entity emits `Note::ExternalNotSearched`; naming a child Entity or unknown name fails with `invalid-argument` (exit `2`).
- **`--where <COND>`** (repeatable, AND): `<path> <op> <value>` or `<path> exists|absent`. Follows [Declaration Language §7](language.md#7-path-resolution-and-where-semantics) (including `id` and `<Child>.id` with `=`/`!=`). Entities not declaring a path or incompatible with a value are filtered out; if NO searched Entity declares the path or ALL declaring Entities reject the condition, fails with `invalid-argument` (exit `2`).
- **`--spec [<Entity>.]<Spec>`**: Appends the Specification's `where` conditions (restricting Entities to `<Entity>` if none were specified). If the Spec has no `where`, fails with `spec-without-where` (exit `1`).
- **`--pattern <REGEX>`** / **`--case-sensitive`** / **`-i`** (hidden no-op, conflicts with `--case-sensitive`): Rust `regex` matched over `id` and every canonical leaf value (case-insensitive by default). If `total == 0` and the pattern contains an unescaped `\|`, appends `Note::PatternEscapedOr`.
- **`--in <PATH>`**: Restricts `--pattern` to a single scalar/ref/choice field path or `id`. MUST fail with `invalid-argument` if `--pattern` is not provided, or if `<PATH>` is a `group`, child `entity`, or undeclared in all active Entities.
- **`--show <PATH>`** (repeatable): Projects scalar/`id`/`<Child>.id` values onto each `Hit` (`shown: [{ path, value }]`). Deduplicates paths preserving order. Mutually exclusive with `--count` and `--values` (`invalid-argument`). Paths crossing a `many` field or child Entity project as a JSON array (or `null` if empty); single paths project as their native JSON type (or `null` if absent). In text mode, newlines fold to spaces and strings > `120` chars truncate with `…`; JSON keeps full native values.
- **`--ref-to <Entity>/<id>`**: Matches instances holding a `ref` pointing to `<Entity>/<id>`.
- **`--related-to <Entity>/<id>`**: Matches instances pointing to OR pointed to by `<Entity>/<id>`. Emits `Note::ExternalOutgoingUnknown` if the target itself is `external`, or `Note::ExternalOutgoingNotListed` if an unfiltered search omits outgoing refs to `external` Entities.
- **`--values <PATH>`** / **`--count`**: Aggregations (mutually exclusive with each other and with `--show`). `--values` counts distinct leaf values of `<PATH>` sorted by count descending, then value ascending.
- **`--sort <updated|id|relevance>`**: Default is `relevance` when `--pattern` is set, otherwise `updated` (newest `mtime_ms` first, then highest `jsonl` line number first, then ascending `address`).
- **`--offset <N>`** (default `0`), **`--limit <N>`**, **`--all`**: Default result guard `GUARD = 20` when neither `--limit` nor `--all` is given.
- **Unverified reporting**: Automatically attaches `Note::UnreadablePlaces`, `Note::InvalidValues`, and `Note::IncomparableDates` whenever unreadable places, invalid field values, or mixed date offsets prevent complete evaluation.
- `--json` conforms to [`schemas/search.json`](../../schemas/search.json).

### 3.8 `adm check [ADDRESS] [--check-external] [--all] [--json]`
Runs the 3-layer validation suite (full model) or single-instance check (`<Entity>/<id>`).
- Full details of all 3 layers, `.admaware` warnings, `--check-external` (1-hop), and all 44 diagnostic codes are specified in [Diagnostics & Validation](diagnostics.md).
- Text guard: `GUARD = 200` diagnostics before `--all`.
- Exits `1` if `errors > 0`, `0` otherwise.
- `--json` conforms to [`schemas/check.json`](../../schemas/check.json).

### 3.9 `adm impact <TARGET> [--all] [--json]`
Computes the structural declaration impact, affected instances, and prose/Skill candidate mentions before renaming, splitting, or removing `TARGET`.
- Valid `TARGET` forms: `<Entity>`, `<Entity>.<Child[.Child...]>`, `<Entity>.<field-path>`, `<Entity>.<choice>.<option>`, `<Entity>.<Policy|Spec|method|op>`, `<Policy>` (model-wide), `<Service>`, or `<Entity>/<id>`.
- Structural `declarations` and prose `candidates` are derived strictly from the parsed AST/IR and normalized `SKILL.md` files (never raw-line regex heuristics).
- Text guard: `GUARD = 20` addresses per list before `--all`; inline values fold line breaks and truncate at `120` chars with `…`.
- `--json` conforms to [`schemas/impact.json`](../../schemas/impact.json).

### 3.10 `adm export <ENTITY> [--out <FILE>]`
Exports all instances of a file-medium root Entity as canonical JSONL sorted by `id` (to `stdout` or `--out <FILE>`). See [Storage & Awareness §6.1](storage-and-awareness.md#61-adm-export).

### 3.11 `adm import <ENTITY> [FILE] [--dry-run] [--json]`
Validates canonical JSONL from `FILE` (or `stdin` when omitted or `-`) and atomically writes all instances into `<ENTITY>`'s medium. See [Storage & Awareness §6.2](storage-and-awareness.md#62-adm-import).
- `--json` conforms to [`schemas/import.json`](../../schemas/import.json).

### 3.12 `adm run [--json] <TARGET> [--] [ARGS...]`
Executes a declared `run` activity: `<Entity>.<op>`, `<Entity>.<method>`, or `<Service>`.
- **Argument boundary**: Any flag for `adm` (`--root`, `--json`) MUST appear before `<TARGET>`. Everything after `<TARGET>` (skipping one optional `--` immediately after `<TARGET>`) is passed verbatim to the child process without flag parsing by `adm`.
- **Shell-free execution**: The declared `run` string is split on spaces/tabs with `'...'` and `"..."` grouping (no shell, no variable expansion, no globbing, no pipes). If token 0 contains `/`, it is resolved relative to `<model-root>`. Working directory and `ADM_ROOT` are set to `<model-root>`, and `[ARGS...]` are appended verbatim.
- **Streaming mode (default, without `--json`)**: Inherits `stdin`, `stdout`, and `stderr` with **no** timeout and **no** output size cap; exits with the child's exit code.
- **Captured mode (`--json`, and `adm serve` `run`)**:
  - `stdin` is `/dev/null`; `stdout` and `stderr` are piped; child runs in its own process group (on Unix).
  - Enforces `timeout = 30s` (kills entire process group on expiry → `run-failed`), `max_stdout = 1 MiB` (kills process group if exceeded → `run-failed`), and `max_stderr = 1 MiB` (continues draining in bounded `256 KiB` chunks per poll tick so continuous stderr cannot starve stdout or bypass timeout; keeps first `1 MiB` trimmed cleanly on a UTF-8 codepoint boundary and appends `\n… (stderr truncated at 1048576 bytes)`).
  - Once the direct child exits and pipes are drained once more, `adm` returns without waiting for background descendants holding pipes open.
  - Non-UTF-8 bytes in captured `stdout` / `stderr` are lossily decoded in the JSON `RunReport` (`schemas/run.json`).
- If the target activity has `skill` or prose `description` only (no `run`), fails with `agent-activity` (exit `1`).

### 3.13 `adm ir [--json]`
Prints the standard model Intermediate Representation (`schemas/ir.json`) as pretty-printed JSON. Output is already JSON; `--json` also formats errors as JSON `ErrorReport`. See [Protocol §4.1](protocol.md#41-irreport-schemasirjson).

### 3.14 `adm schema <ENTITY> [--json]`
Prints the Draft 2020-12 JSON Schema of `<ENTITY>`'s canonical instance object as pretty-printed JSON. Output is already JSON; `--json` also formats errors as JSON `ErrorReport`. See [Protocol §4.2](protocol.md#42-entity-instance-schema-adm-schema).

### 3.15 `adm serve`
Starts the stateless stdio JSON-RPC 2.0 server (`Content-Length` framing). Rejects `--root`. See [Protocol & Machine Contracts](protocol.md).

---

## 4. Unified `Note` Catalog

Whenever a command's result is partial, skipped, or unverified, it MUST emit structured `Note` entries in JSON (`notes: [...]`, tagged by `"kind"` in `snake_case`) and corresponding `→ ...` lines in text output. Consumers MUST NEVER interpret a result carrying unverified `Note`s as "0 matches", "none", or "clean".

| `kind` | Payload Fields | Emitted By | Normative Meaning |
|---|---|---|---|
| `instance_checks_skipped` | *(none)* | `check` | Layer 1 syntax or declaration errors prevented Layer 2/3 checks from running. |
| `no_model_declared` | *(none)* | `check` | `.adm/model.adm` is blank/comments-only; nothing to check yet. |
| `instance_data_skipped` | *(none)* | `model`, `impact` | Layer 1 declaration errors prevented reading instance counts/lists. |
| `external_incoming_not_indexed` | `entity` | `check` (single), `search`, `impact` | References originating from `external` Entity `entity` are not indexed. |
| `external_outgoing_unknown` | `entity` | `search` (`--related-to`) | Target `entity` is `external`, so its outgoing references are unknown. |
| `index_unavailable` | `message` | `model` | Instance index could not be read (`message` gives reason). |
| `skill_unreadable` | `path`, `message` | `impact` | A referenced `SKILL.md` could not be read; its text mentions are omitted. |
| `external_not_searched` | `entity` | `search`, `impact` | `external` Entity `entity` is not searched by `adm` (use its Repository ops). |
| `external_outgoing_not_listed` | `entity` | `search` (`--related-to`) | Outgoing references to `external` Entity `entity` were omitted from unfiltered results. |
| `unreadable_places` | `count` | `brief`, `model`, `check`, `search`, `impact` | `count` files, folders, symlinks, or `jsonl` lines could not be read/parsed and were skipped. |
| `invalid_values` | `count` | `check` (single), `search`, `impact` | `count` instances had invalid field values affecting a queried or referenced path and were skipped. |
| `incomparable_dates` | `count` | `search` | `count` instances were left unmatched because a date comparison mixed local and offset date-times. |
| `old_files_remain` | `place`, `single_file` | `import` | Legacy files of a previous medium remain at `place` after a medium change. |
| `deprecated_declarations` | *(none)* | `check` | One or more `deprecated-*` warnings were emitted; signals `adm guide upgrade`. |
| `pattern_escaped_or` | *(none)* | `search` | `--pattern` contained `\|` and returned 0 matches (regex alternation is unescaped `|`). |
