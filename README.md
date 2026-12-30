<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/adm-logo-white.svg" />
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/adm-logo.svg" />
    <img alt="adm — Agent Domain Model" src=".github/assets/adm-logo.svg" width="144" />
  </picture>
</p>

# Git tracks your files. `adm` keeps their meaning consistent.

Coding agents thrive on compilers, types, and `git`. Long-running work in plain Markdown has none of them—rules collide, references rot, and context bloats with every session.

**`adm` (Agent Domain Model)** is a standalone, local-first domain model engine for autonomous agents. Declare the vocabulary, boundaries, natural-language rules, and relationships of your work in `.adm/model.adm`, keep only settled present state in plain files or external stores, and let deterministic checks and progressive context projection keep stateless sessions aligned.

- **Status**: `v0.3` (Pre-1.0 — core syntax, IR, and protocol contracts freeze at `1.0.0`)
- **Runtime**: Single native Rust binary (`adm`) and library crate (`adm-core`) · MIT License
- **Contracts**: 13 machine-readable [JSON Schemas](schemas/) · Executable [Conformance Suite](tests/conformance/)
- **Start here**: [Documentation](docs/index.md) · [Getting Started](docs/getting-started.md) · [Host Adoption Guides](docs/hosts/index.md) · [Host Integration](docs/guide/integration.md) · [Specification](docs/spec/index.md) · [Examples](examples/) · [Releases](https://github.com/agentdomainmodel/adm/releases)

---

## Why `adm`? — Prose Rots Silently. A Domain Model Holds.

Every stateless agent has to write things down to survive the next session, and nothing stops it from writing anywhere. In a workspace run on `AGENTS.md`, `MEMORY.md`, and scattered Markdown notes:

- **Rules collide and status blurs into append-only logs** — past history, guesses, active state, and corrections pile into the same prose.
- **Agents never stop on broken meaning** — when a service is renamed or a rule contradicts an earlier paragraph, there is no compiler error; the agent guesses and keeps going, and the next session trusts that guess as fact.
- **Context cost grows with workspace age** — every session burns more tokens before work even starts, until critical rules sit unread at line 890.

| Approach | Where it breaks down as work grows | With `adm` |
|---|---|---|
| **Flat prompts (`AGENTS.md`, `CLAUDE.md`)** | No referential integrity, no scope boundary; every rule loads on every session and drifts into contradictions. | **Progressive context (`brief` → `model` → `read`)** scales with the current task, not workspace age. |
| **Agent memory / RAG / knowledge graphs** | Stores fragments and retrieves by probability; empty without personal logs and cannot hold invariants across sessions. | **Closed domain model** separates settled vocabulary and rules from records—portable on its own as a Model Bundle. |
| **Database schemas & ORMs** | Push natural language into comments, stripping the rationale agents need to judge edge cases. | **Natural language is first-class** (`Policy` with `rule` + `rationale`, `Invariant`), backed by a machine-checked skeleton. |

---

## Same Workspace Feel as `git`. Different Axis.

If you know how `git` sits in a repository, you already know how `adm` sits in a workspace:

- **`.git/` ↔ `.adm/`** — drops into any folder with no platform lock-in.
- **No write gate** — there is no `git edit` and no `adm edit`; agents and humans edit plain files with whatever tools they already use.
- **On-demand CLI** — no mandatory background daemon; run when needed, or embed via [`adm serve`](docs/spec/protocol.md).
- **One source, many consumers** — read by autonomous agents, humans, editors, and host apps alike.

| Axis | `git` | `adm` |
|---|---|---|
| **World** | Deterministic programming | Semantic, long-running work |
| **Built for** | Humans who carry the system map in their head | Stateless agents that wake up blank and act on meaning |
| **Tracks** | Bytes over time (diffs, branches, merges, history) | Meaning across sessions (entities, boundaries, rules, live refs) |
| **Answers** | Which line changed between yesterday and today? | What is this thing, what rules apply, and what breaks if it changes? |

They sit on the same workspace without competing: **`git` keeps the history; `adm` keeps the meaning consistent.**

```text
┌──────────────────────────────────────────────────────────────────────┐
│  Agent Runtime & Harness    Claude Code · Codex · Cursor · Hosts     │
├──────────────────────────────────────────────────────────────────────┤
│  Tools & Procedures         MCP · Skills · Shell commands            │
├──────────────────────────────────────────────────────────────────────┤
│  Domain Layer — adm         Meaning · Boundaries · Rules · Checks    │
│   ┌────────────────────────────┐   ┌──────────────────────────────┐  │
│   │  Closed World              │ ◀ │  Open Workspace              │  │
│   │  Declared model & settled  │   │  Drafts, exploration, tasks, │  │
│   │  present state (checked)   │   │  host tools (unpoliced)      │  │
│   └────────────────────────────┘   └──────────────────────────────┘  │
├──────────────────────────────────────────────────────────────────────┤
│  Plain Files & Stores       YAML · Markdown · JSONL · External DBs   │
│                             (versioned by git)                       │
└──────────────────────────────────────────────────────────────────────┘
```

Dependencies point one way: the open workspace can reference the model, never the reverse. Delete all scratch notes and the closed model remains intact.

---

## A 60-Second Example (`examples/service-ops`)

Declare entities across plain-file media (`yaml`, `markdown`, `jsonl`), live cross-media references, and first-class natural-language rules in [`.adm/model.adm`](examples/service-ops/.adm/model.adm):

```adm
model ops (Service Operations) {
  summary Tracks production services, active incidents, and deployment records for an engineering team.

  policy RollbackBeforeDeepDebug (Stabilize production before deep investigation) {
    summary Mitigate user-facing SEV1/SEV2 incidents before spending time on root-cause debugging.
    rule When an active SEV1 or SEV2 incident correlates with a recent production deployment, evaluate rollback or traffic shift first and confirm customer recovery before deep code analysis.
    rationale Reducing blast radius and downtime takes priority over immediate root-cause certainty.
  }
}

entity Service (Production Service) {
  summary A deployable backend service with a clear owner and reliability tier.
  identity One independently deployed production service is one Service (libraries and shared databases without independent deployments are excluded).
  repository yaml

  owner (Owner Team) text required
  tier (Reliability Tier) choice required { tier-1 (Tier 1 Critical)  tier-2 (Tier 2 Standard) }
  runbook_url (Runbook URL) text required
}

entity Incident (Operational Incident) {
  summary A tracked production disruption requiring coordinated response and post-incident closure.
  identity One distinct customer-impacting disruption event is one Incident; duplicate alerts for the same outage merge into the existing Incident.
  repository markdown { body timeline }

  service (Affected Service) ref Service required
  severity (Severity) choice required { sev1 (SEV1 Critical)  sev2 (SEV2 High)  sev3 (SEV3 Moderate) }
  status (Status) choice required { investigating (Investigating)  mitigated (Mitigated)  resolved (Resolved) }
  opened_at (Opened Date) date required
  root_cause (Root Cause) text
  timeline (Incident Summary & Timeline) text required

  invariant A resolved Incident must record a non-empty root_cause.

  spec Open (Open Incident) {
    criteria Incidents not yet resolved.
    where { status != resolved }
  }
}
```

### Machine checks the skeleton; the agent judges the meaning

1. **Progressive context** — open only what the current task touches:

```sh
adm --root examples/service-ops brief                        # Top-level horizon, signposts, and model policies
adm --root examples/service-ops model Incident               # Full declaration, policies, refs, and template
adm --root examples/service-ops read Incident/inc-2026-104   # Settled present state of one record
adm --root examples/service-ops search Incident --spec Open  # Structured query with reliable zero-match reporting
```

2. **Two-part stop gate (`adm check`)** — catches broken structure deterministically (`exit 1`) **and** places natural-language invariants and neighbors right in front of the agent after an edit:

```text
# Break a cross-media reference in Markdown (Service/billing-api → Service/biling-api):
$ adm --root examples/service-ops check
error adm_instances/Incident/inc-2026-104.md:2:1 ref-missing `service` points at Service/biling-api, which does not exist
→ 1 error, 0 warnings

# Inspect a single record after editing — format passes, and `adm` puts the Invariant in view:
$ adm --root examples/service-ops check Incident/inc-2026-104
# Incident/inc-2026-104 · Incident (Operational Incident)
→ adm_instances/Incident/inc-2026-104.md
→ 0 errors, 0 warnings

## Invariants
.adm/model.adm:69
invariant A resolved Incident must record a non-empty root_cause.

## References
outgoing
- service → Service/billing-api · adm_instances/Service/billing-api.yaml
```

3. **Safe refactoring (`adm impact`)** — before renaming or splitting a concept, trace every declaration, cross-media record reference (`Deployment.jsonl` and `Incident/*.md`), and prose mention candidate:

```sh
adm --root examples/service-ops impact Service
```

---

## A Domain Model That Grows With the Work

In free Markdown, exceptions vanish into another paragraph. In a closed model, every mismatch asks *"is the record wrong, or has the work outgrown the model?"* Because there is no build or deploy step, the agent working inside the model is the agent that evolves it:

| Movement | Friction signal | What changes |
|---|---|---|
| **1. Open world → Model** | Same scratch checklist repeated across sessions | Crystallize settled work into an `Entity` or `Service`; leave drafts open |
| **2. Value → Entity** | Copied strings (e.g. service names, owners) drift across records | Promote to an `Entity` with identity and live `ref` |
| **3. Repeated steering → Rule** | You keep giving new sessions the same correction | Declare a `Policy` (`rule` + `rationale`) or named `Specification` |
| **4. Lossless media growth** | Notes deepen into long prose, or rows grow into thousands | Switch `yaml` ↔ `markdown` ↔ `jsonl` with IDs, refs, and rules intact |
| **5. Prose → Code, last** | An activity's inputs and outputs have stopped moving | Harden a prose `method` or `service` into a deterministic `run` command |

Growth is symmetric: drop unused fields, stale rules, and premature scripts back to plain prose so context stays lean.

---

## Install & Quickstart

### Install `adm`

**macOS & Linux** (verified prebuilt binary from GitHub Releases):

```sh
curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh
```

**Windows (PowerShell)**:

```powershell
irm https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.ps1 | iex
```

**Prebuilt archives & checksums**: Download directly from [GitHub Releases](https://github.com/agentdomainmodel/adm/releases) (`SHA256SUMS.txt` included for every release).

**Build from source (Rust)**:

```sh
cargo install --git https://github.com/agentdomainmodel/adm --locked adm
# Or from a local clone:
cargo install --path crates/adm --locked
```

### Hand It to Your Agent (Recommended)

`adm` is built for agents—let your coding agent install it, set a safe checkpoint, wire session context, and design `.adm/model.adm` with you.

- **Claude Code & Antigravity (Official Plugin)**: Install the official [`adm` plugin](https://github.com/agentdomainmodel/plugin) for automatic `SessionStart` injection (`adm prompt` + `adm brief`) and the built-in `adopt-adm` workspace adoption skill:
  - Claude Code: `/plugin install adm --marketplace agentdomainmodel/plugin` (or `claude plugin marketplace add agentdomainmodel/plugin && claude plugin install adm@adm`)
  - Antigravity: `agy plugin install https://github.com/agentdomainmodel/plugin`
- **Codex, Cursor, or any coding agent with a shell**: Paste this adoption prompt directly:

> Adopt `adm` (Agent Domain Model) in this workspace following `https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md`.
> 1. Check `git status` before changing any file (commit/stash and branch first, or agree on a backup in a non-git folder).
> 2. Install `adm` if missing (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh`, or `install.ps1` on Windows), then read `adm prompt` and `adm guide modeling`.
> 3. Separate Closed World (`.adm/model.adm` + instances), Reality (never duplicating code/git/CI facts), Open World (agreeing on flow/handoff and exploration around my existing workflow with one-way `open → closed` dependency), and a thin closed harness file (`CLAUDE.md`/`AGENTS.md`).
> 4. Propose the model backbone, instruction-file split, and open-world protocol for my approval before writing, verify with `adm check`, and ask before removing superseded originals.

For host-specific plugin setups, prompts, hooks, and existing-workspace migration rules, see **[Host & Workspace Adoption Guides](docs/hosts/index.md)**:
[Claude Code](docs/hosts/claude-code.md) · [Antigravity](docs/hosts/antigravity.md) · [Codex](docs/hosts/codex.md) · [Cursor](docs/hosts/cursor.md)

### Or Start Manually & Try the Bundled Examples

```sh
mkdir my-work && cd my-work
adm init
```

`adm init` creates only an empty `.adm/model.adm` and touches nothing else in the folder.

To explore complete models immediately with zero setup, run `adm` against [`examples/service-ops`](examples/service-ops/) or [`examples/trip-planner`](examples/trip-planner/):

```sh
adm --root examples/service-ops brief
adm --root examples/service-ops check
adm --root examples/service-ops impact Service
adm --root examples/trip-planner brief
```

### Connecting a Coding Agent

`adm` stays **provider-neutral**: it never edits `AGENTS.md`, `CLAUDE.md`, or runtime configuration files. Instead, the binary ships the canonical agent prompt and guides as built-in commands:

- `adm prompt` — static base working rules injected at session start
- `adm brief` — dynamic depth-0 map of the current domain model
- `adm guide modeling` / `adm guide upgrade` — on-demand guides loaded only when designing, revising, or upgrading a model

Host apps and provider plugins inject `adm prompt` and `adm brief` at session start. Without a plugin, use the copy-paste prompts, hook configs, and harness templates in **[Host & Workspace Adoption Guides](docs/hosts/index.md)** ([Claude Code](docs/hosts/claude-code.md) · [Codex](docs/hosts/codex.md) · [Cursor](docs/hosts/cursor.md) · [Antigravity](docs/hosts/antigravity.md)).

---

## Documentation

Documentation separates **Informative Guides** (concepts, modeling discipline, host integration) from **Normative Specifications** (syntax, semantics, protocols, diagnostics, and versioning):

- **[Documentation Home](docs/index.md)** — full index and reader paths
- **[Getting Started](docs/getting-started.md)** — installation, 3-minute Quickstart, first model, and example walkthroughs
- **[Host & Workspace Adoption Guides](docs/hosts/index.md)** — official plugin setup ([Claude Code](docs/hosts/claude-code.md), [Antigravity](docs/hosts/antigravity.md)), agent-led adoption playbook (safety gate, three-layer separation, codebase boundaries, open-world protocol patterns), and manual guides for [Codex](docs/hosts/codex.md) and [Cursor](docs/hosts/cursor.md)
- **[Core Concepts](docs/guide/core-concepts.md)** — the 21-concept architecture of `adm` (`v0.3`)
- **[Modeling & Evolution Guide](docs/guide/modeling.md)** — Work Closure, boundaries, media selection, safe revision, and adopting external methodologies
- **[Host & Provider Integration Guide](docs/guide/integration.md)** — session injection, `adm serve` JSON-RPC, schemas, and semantic upgrades
- **[Normative Specification Suite](docs/spec/index.md)** — RFC 2119 specifications for the [Language](docs/spec/language.md), [Storage & Awareness](docs/spec/storage-and-awareness.md), [CLI](docs/spec/cli.md), [Protocol](docs/spec/protocol.md), [Diagnostics](docs/spec/diagnostics.md), and [Versioning](docs/spec/versioning.md)
- **Machine Contracts**: [`schemas/`](schemas/) (13 JSON Schemas) · [`tests/conformance/`](tests/conformance/) · [`CHANGELOG.md`](CHANGELOG.md)

---

## Repository Layout & Verification

```text
crates/adm-core/       # Core parser, IR, index, validation, query engine, embedded guides (guide/)
crates/adm/            # CLI binary and stdio JSON-RPC server (`adm serve`)
docs/                  # Official English documentation (guides and normative specifications)
examples/              # Self-contained sample domain models runnable immediately with `adm`
schemas/               # Canonical JSON Schema definitions for CLI --json, IR, and adm serve
tests/conformance/     # Language, storage, CLI, and protocol conformance fixtures
install.sh             # Verified macOS/Linux installer script (GitHub Releases + SHA-256)
install.ps1            # Verified Windows PowerShell installer script (GitHub Releases + SHA-256)
```

Run the full verification suite:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Optional release-mode performance benchmark suite:

```sh
cargo test --release -p adm --test perf -- --ignored --nocapture
```

---

## Contributing, Security & License

- **Contributing & Proposals**: See [`CONTRIBUTING.md`](CONTRIBUTING.md) for core design principles and the lightweight proposal process for syntax/contract changes.
- **Security**: See [`SECURITY.md`](SECURITY.md) for trust boundaries (`run`/`op` execution, symlink prohibition, input limits) and private vulnerability reporting.
- **Community**: Governed by the [Code of Conduct](CODE_OF_CONDUCT.md).
- **License**: [MIT License](LICENSE).
