# Host & Provider Integration Guide

This guide is for engineers building **host applications** (such as multi-agent workspaces and web viewers), **official provider plugins** (for coding agents like Claude Code, Codex, or `agy`), and **developer tooling** on top of `adm v0.3`.

*(If you are adopting `adm` inside an existing workspace or standalone coding agent such as Claude Code, Codex, Cursor, or Antigravity, see the [Host & Workspace Adoption Guides](../hosts/index.md) instead.)*

---

## 1. Architectural Boundaries of `adm` Core

Understanding what `adm` core intentionally **excludes** keeps integrations clean and prevents fighting the engine:

- **Provider-neutral entry**: `adm` never creates, modifies, or tracks `AGENTS.md`, `CLAUDE.md`, or IDE/plugin config files. Session-start context injection is owned by hosts and provider plugins.
- **No write gate**: `adm` does not expose a generic write RPC or CLI mutation wrapper for built-in files. Agents, humans, and host editors modify plain-text files directly and validate afterward with `check`.
- **No file watcher or push notifications**: `adm serve` is a pure synchronous request–response protocol. File watching, debouncing, and UI refresh loops belong to the host; `adm serve` performs lightweight `stat` checks on every request so answers are always fresh.
- **No network self-update**: `adm` makes no network calls and has no `self-update` command. Dedicated hosts bundle a pinned binary aligned to a single contract version; standalone users update via package managers or official releases.
- **No automatic semantic rewriting**: `adm` never auto-edits `.adm/model.adm` or instances on engine upgrades. It exposes structured upgrade metadata and embedded guides so hosts and agents orchestrate upgrades safely.

---

## 2. Host & Harness Responsibilities (Designing Around `adm`)

`adm` closes the **domain model** (vocabulary, boundaries, standing rules, activities, and settled present state). Because `adm` intentionally leaves runtime execution and live workflow outside its core, any host or provider plugin wrapping `adm` fills four universal **Host & Harness** responsibilities:

1. **Session context assembly & continuity**: Inject `adm prompt` and `adm brief` at session start, resume, and compaction, followed by whatever open-world discovery signal the host uses—always reading text dynamically from the `adm` binary rather than copying rules into static host templates.
2. **Open-world operating mechanics**: Even with 100% Work Closure, live work requires an **Open World** along two positive axes:
   - **Flow & Handoff**: Cross-session progress, ownership/concurrency isolation, external or decision waiting states, handoffs, and temporary working artifacts that dissolve once closed.
   - **Exploration & Margin**: Pre-conceptual open questions, hypotheses, investigation notes, and rough drafts acting as a safety valve (keeping noise out of settled instances) and fertile soil (letting patterns crystallize before model promotion).
   - Hosts must keep the ephemeral open world distinct from **permanent real-world subjects** (codebases, canonical product docs, external systems represented by Entities), enforce **one-way dependency (`Open → Closed`)**, ensure confirmed facts settle into the model immediately, and provide cleanup/convergence so finished scaffolding does not rot.
3. **Thin, closed harness contract & runtime boundary**: Keep runtime-specific constraints (shell/sandbox limits, tool permissions, concurrency hygiene) and the open-world operating protocol out of `.adm/model.adm` and inside a thin, closed harness layer (`AGENTS.md`, `CLAUDE.md`, host rules). Keep host harness instructions strictly orthogonal to `adm prompt`—never duplicating core `adm` rules or letting the harness file become an unbounded prose memory pad.
4. **Engine lifecycle & human mediation**: Manage `adm` binary and contract version compatibility, optionally project `adm ir` and `adm schema` into human-facing UIs or editors, and orchestrate safe agent-led upgrades (`adm guide upgrade`, §6).

### Symmetric Realization: Dedicated Hosts vs. General-Host Plugins

Both host categories fulfill the same four responsibilities differently:

- **Dedicated hosts** (workspace apps, multi-agent runtimes, web viewers): Embed `adm` alongside native open-world mechanics (covering both in-flight flow/waiting and exploratory staging/cleanup), orthogonal host harness rules, and optional human UIs or host-specific extensions (such as scheduling, delegation, or secret management). Never mirror closed domain state in host databases or push host task IDs back into `.adm` declarations or instances.
- **General-purpose coding agent plugins** (Claude Code, Antigravity, Codex, Cursor, etc.): Pair two minimal pillars—(a) **deterministic session wiring** (native hooks injecting `adm prompt` + `adm brief` on startup, resume, and compaction, plus graceful binary/version checks) and (b) a **workspace adoption & harness-alignment skill** that diagnoses the workspace into Closed World, Reality, Open World, and Harness, migrates domain rules out of `CLAUDE.md`/`AGENTS.md`, and collaboratively designs the workspace's open-world protocol around its existing tools (GitHub Issues/PRs, Linear, branches, or a lightweight local area) without imposing a fixed task schema or duplicating `adm` core guides.

---

## 3. Session Context Injection (`prompt`, `brief`, `guide`)

`adm` separates agent-facing text into three orthogonal surfaces shipped inside the binary:

| Surface | Model root required? | Dynamic? | Integration role |
|---|---|---|---|
| `prompt` | No | Static per `adm` version | Inject once at session start as the agent's base working rules |
| `brief` | Yes | Dynamic per model | Inject at session start right after `prompt` (depth-0 map, Model Policies, `## Awareness`) |
| `guide` | No | Static per `adm` version | Opened on demand by the agent (`modeling`, `upgrade`); also queried by hosts for upgrade metadata |

### Recommended Session-Start Flow

1. **Inject `adm prompt` + `adm brief`** (for example, via a provider `SessionStart` hook or host system prompt assembly).
   - If the host adds open-world context (such as open tasks, schedules, or multi-agent directory), append it *after* `adm prompt` and `adm brief`.
   - Avoid duplicating static `adm prompt` text inside your plugin or host source code—read it directly from the installed `adm` binary so rules never drift across versions.
2. **Do not pre-load `adm guide modeling` or `adm guide upgrade`** into every session. `adm prompt` already carries the exact triggers telling the agent when to open each on-demand guide.
3. **Deduplicating host + plugin injection**: If a user runs a global provider plugin inside a dedicated host that already injects `adm prompt` and `adm brief`, handle deduplication at the host/plugin layer (for example, via an environment marker). `adm` core stays unaware of runtime harnesses.

---

## 4. CLI (`--json`) vs. `adm serve` (JSON-RPC 2.0)

Every core capability is exposed symmetrically across three interfaces:

- **CLI text output**: Optimized for humans and agents reading terminal output directly.
- **CLI `--json`**: Structured JSON conforming to [`schemas/`](../../schemas/). Ideal for one-shot scripts, hooks, and provider plugins.
- **`adm serve`**: Long-lived stdio JSON-RPC 2.0 server using `Content-Length` framing (identical to LSP). Ideal for desktop apps, web viewers, and multi-agent daemons querying multiple model roots repeatedly.

### `adm serve` Handshake and Methods

Start `adm serve` with stdio pipes and send an `initialize` request:

```http
Content-Length: 59

{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
```

Response (`protocol_version = "0.3"`):

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "protocol_version": "0.3",
    "ir_version": "0.2.0",
    "adm_version": "0.3.5",
    "methods": [
      "brief",
      "model",
      "read",
      "search",
      "check",
      "impact",
      "export",
      "import",
      "run",
      "ir",
      "schema",
      "guide",
      "prompt",
      "init"
    ]
  }
}
```

Key protocol guarantees in `v0.3`:

- **Stateless per request**: Model-targeting methods accept an explicit `root` parameter (symmetric with CLI `--root <path>`). `prompt` and `guide` do not take `root`. An empty `root: ""` is rejected with `-32602` (`invalid-argument`).
- **Strict parameter validation**: Unknown parameter keys on any method are rejected with `-32602` (`invalid-argument`) so typos or removed `v0.1` keys (`with_rules`, `field`) never silently fall back to defaults.
- **No `watch`/`unwatch`**: Unsupported methods return standard JSON-RPC `-32601` (`method not found`).
- **Fresh on every call**: A single `adm serve` process can serve any number of model roots; internal SQLite caches (stored outside each model root in the user cache directory, overridable via `ADM_CACHE_DIR`) revalidate automatically against filesystem state without writing inside model roots.

---

## 5. Machine Contracts, IR, and Version Alignment

### Three Orthogonal Version Axes

`adm` separates compatibility across three independent version axes returned by `initialize` (and embedded in JSON outputs):

1. **`adm_version`** (`0.3.x`): Overall engine release version (CLI, embedded guides, features).
2. **`ir_version`** (`0.2.0`): Schema version of the standard Intermediate Representation (`adm ir`).
3. **`protocol_version`** (`0.3`): `adm serve` JSON-RPC contract version.

Before `1.0.0`, all three remain `0.x` to signal pre-1.0 evolution. At `1.0.0`, all three freeze simultaneously: within the same major version, JSON outputs only add new optional fields (consumers must ignore unknown fields), and new `adm serve` methods are advertised through `initialize.methods`.

### Recommended Host Compatibility Pattern

- **Dedicated hosts** (like `agent-home`): Pin and bundle one `adm` binary aligned to a single contract version rather than supporting multiple `adm` versions simultaneously. Validate `protocol_version` and `ir_version` on `initialize`.
- **External plugins / CLI wrappers**: Check `initialize` (or `adm --version` / JSON report versions) at startup and verify compatibility against your minimum supported version range.

### Standard Model Data (`adm ir`) and JSON Schemas

Use `adm ir` (or `serve` method `ir`) to drive visual work maps, entity browsers, forms, and schema-driven editors without writing a `.adm` parser:

- `adm ir`: Returns the full parsed model structure (Entities, fields, types, choices, references, rules, activities, repositories, and declaration source spans).
- `adm schema <Entity>`: Emits an ECMA-262-compatible JSON Schema for validating or rendering forms for an Entity's instances.
- [`schemas/`](../../schemas/): Contains all 13 canonical JSON Schema files (`brief.json`, `check.json`, `error.json`, `guide.json`, `impact.json`, `import.json`, `init.json`, `ir.json`, `model.json`, `prompt.json`, `read.json`, `run.json`, `search.json`) validated continuously by `cargo test -p adm --test schemas`.

### Handling Unified Unverified `Note`s

Never present an incomplete query or check result as "0 matches" or "all clean." Across `brief`, `model`, `search`, `impact`, `import`, and `check`, `adm` emits structured `notes` whenever results are partial or unverified—such as `unreadable_places`, `invalid_values`, `incomparable_dates`, `external_outgoing_not_listed`, `external_not_searched`, or `deprecated_declarations`. Surface these notes visibly in host UIs and diagnostics.

---

## 6. Orchestrating Agent-Led Semantic Model Upgrades

Because `.adm` models carry domain meaning in natural language, hosts and plugins—not `adm` core—orchestrate model upgrades when a newer `adm` binary ships.

### Standard Host Upgrade Flow

1. **Track baseline version in host state**: Store `last_adm_version` per workspace/model in the host's own state store (not inside the user's model files).
2. **Query transitions when `adm_version` advances**: Call `guide({ topic: "upgrade", from: last_adm_version })` via `adm serve` (or `adm guide upgrade --from <last_adm_version> --json`).
   The response includes a structured `upgrade` object alongside the full guide text:
   ```json
   {
     "from": "0.1.0",
     "impact": "meaning_changing",
     "milestones": [
       {
         "version": "0.2.0",
         "track": "meaning_changing",
         "summary": "Independent models (.admaware + --root replacing upstream/use/cross-model ref), 2-tier Policy scope, container-existence where semantics, and --field -> --in",
         "diagnostic_codes": [
           "removed-upstream",
           "removed-use",
           "removed-shared-policy",
           "removed-cross-model-ref",
           "reserved-key",
           "where-invalid"
         ]
       }
     ]
   }
   ```
3. **Branch on `impact` and `diagnostic_codes`**:
   - **`impact: "none"`**: No model-affecting transitions. Advance `last_adm_version` silently without interrupting users or agents.
   - **`impact: "meaning_preserving"` (Track 1)**: If every milestone specifies `diagnostic_codes`, run `check` first and target only models that actually emit those diagnostics. An agent can perform meaning-preserving syntax/deprecation cleanup autonomously (stopping to ask the user if any domain ambiguity surfaces).
   - **`impact: "meaning_changing"` (Track 2)**: Do not auto-edit. Create a user-visible upgrade task or prompt instructing an agent to read `adm guide upgrade --from <prev>` and align with the user before migrating via `adm guide modeling revision`. Note that milestones with an empty `diagnostic_codes` array indicate semantic changes not fully detectable by `check`, so all existing models should be reviewed.
4. **Surface lightweight CLI/UI signposts**: `brief` reports `deprecation_warnings` and `awareness_warnings` (omitted when `0`) so hosts can show subtle upgrade/warning badges without crowding the agent's context.

---

## 7. Consuming Official Releases & Tracking Contract Changes

Dedicated hosts and provider plugins track and consume `adm` releases autonomously from [GitHub Releases](https://github.com/agentdomainmodel/adm/releases) (annotated SemVer tags `vX.Y.Z`) without requiring custom handoff notifications.

### Self-Sufficient Release Artifacts

Every `vX.Y.Z` GitHub Release publishes four canonical artifacts:

1. **Prebuilt platform binaries (7 targets)**:
   - macOS: `adm-vX.Y.Z-aarch64-apple-darwin.tar.gz`, `adm-vX.Y.Z-x86_64-apple-darwin.tar.gz`
   - Linux GNU (`glibc 2.28+`): `adm-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz`, `adm-vX.Y.Z-aarch64-unknown-linux-gnu.tar.gz`
   - Linux static `musl` (bundled SQLite, for Alpine and minimal containers): `adm-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz`, `adm-vX.Y.Z-aarch64-unknown-linux-musl.tar.gz`
   - Windows: `adm-vX.Y.Z-x86_64-pc-windows-msvc.zip`
2. **Unified checksum manifest (`SHA256SUMS.txt`)**: SHA-256 checksums for every binary archive and the schema bundle. Always verify downloaded artifacts against `SHA256SUMS.txt` before bundling or installing.
3. **Tag-pinned JSON Schema bundle (`adm-vX.Y.Z-schemas.tar.gz`)**: Extracts `schemas/*.json` — all 13 canonical JSON Schemas matching that exact release tag for CLI `--json`, `adm ir`, and `adm serve`.
4. **Three-reader release notes** (published verbatim from `CHANGELOG.md` `## [X.Y.Z]`):
   - **`Users & Model Authors`**: User-facing, CLI, documentation, and host-UI-relevant changes.
   - **`Agents & Model Upgrades`**: Embedded `adm prompt` / `adm guide` changes and whether `adm guide upgrade --from <prev>` has Track 1 or Track 2 transitions.
   - **`Hosts & Providers (Machine Contract)`**: Exact version axis changes (`adm_version`, `ir_version`, `protocol_version`, plus internal index `FORMAT_VERSION`), the list of changed `schemas/*.json` files (or `Unchanged`), `adm serve` changes, and host migration notes.

### Autonomous Host Update Loop

1. **Detect & triage**: Watch [GitHub Releases](https://github.com/agentdomainmodel/adm/releases) (or `CHANGELOG.md`) for a new `vX.Y.Z` tag and read the **`Hosts & Providers (Machine Contract)`** and **`Agents & Model Upgrades`** sections first.
2. **Align contracts & schemas**: Whenever `protocol_version`, `ir_version`, or any `schemas/*.json` file changes, download and diff `adm-vX.Y.Z-schemas.tar.gz` alongside the tag-pinned normative specs ([`docs/spec/protocol.md`](../spec/protocol.md), [`docs/spec/versioning.md`](../spec/versioning.md), [`docs/spec/diagnostics.md`](../spec/diagnostics.md)) and update host bindings and compatibility checks.
3. **Verify & pin binary**: Download the target platform archive(s), verify SHA-256 hashes against `SHA256SUMS.txt`, update the bundled binary pin, and verify `adm serve` `initialize` returns the expected `adm_version`, `ir_version`, and `protocol_version`.
4. **Orchestrate workspace upgrades**: On host startup for existing workspaces, pass each workspace's stored `last_adm_version` to `guide({ topic: "upgrade", from })` and branch on `impact` and `diagnostic_codes` (§6).

---

## 8. Security & Execution Boundaries

Hosts integrating `adm` should account for four built-in engine boundaries:

- **Local execution of `run` and `external` `op`**: Declared `run` commands and `external` repository `op` commands execute local processes directly (without invoking a shell—whitespace-split arguments only, no shell expansion or pipes). Treat untrusted `.adm` models like untrusted repositories (`Makefile`, `package.json` scripts) and apply host-level sandboxing or approval policies before executing `adm run` or `adm check --check-external`.
- **Captured `stderr` cap**: Captured `run` and `op get` processes cap `stderr` at 1 MiB (UTF-8 boundary-safe truncation) with bounded draining so noisy commands cannot exhaust memory or starve `stdout`.
- **Symbolic link rejection**: `adm` never follows symbolic links inside closed places (`adm_instances/`, custom `repository` `path` directories/files, or symlinked ancestors). Symlinks fail `adm check` (`undeclared-entry`), block `adm export`, are skipped with `unreadable_places` in read/search, and are never overwritten by `adm import`.
- **Atomic `import` & stale recovery**: `adm import` uses `0700` staging directories, preserves existing `jsonl` file permissions, detects concurrent writes, and rolls back on failure. Interrupted runs leave `.adm/import-*` directories that raise a `stale-import` warning on `adm check` and block subsequent imports until inspected and removed.
