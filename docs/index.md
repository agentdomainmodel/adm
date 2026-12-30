# `adm` Documentation

Welcome to the official documentation for **`adm` (Agent Domain Model)** — `v0.3` (Pre-1.0).

`adm` is an open, local-first domain model engine designed for autonomous agents, humans, and host applications. This documentation is organized into two distinct layers following open-standard conventions:

- **Informative Documentation** (`getting-started.md`, `hosts/`, `guide/`): Explains concepts, agent-led host adoption, modeling judgment, workflows, and integration patterns with concrete examples and rationale.
- **Normative Specifications & Machine Contracts** ([`spec/`](spec/index.md), [`schemas/`](../schemas/), [`tests/conformance/`](../tests/conformance/)): Defines exact syntax, storage formats, CLI behavior, JSON-RPC wire protocols, diagnostic codes, and compatibility guarantees using RFC 2119 conventions.

---

## Reader Paths

Choose the path that matches your role:

| If you are… | Start here |
|---|---|
| **New to `adm`** | [Getting Started](getting-started.md) → [Host & Workspace Adoption Guides](hosts/index.md) → [Core Concepts](guide/core-concepts.md) |
| **Adopting `adm` in an existing folder, codebase, or coding agent** | [Host & Workspace Adoption Guides](hosts/index.md) ([Claude Code](hosts/claude-code.md) · [Codex](hosts/codex.md) · [Cursor](hosts/cursor.md) · [Antigravity](hosts/antigravity.md)) |
| **Designing or evolving a domain model** | [Core Concepts](guide/core-concepts.md) → [Modeling & Evolution Guide](guide/modeling.md) |
| **Building a host app, viewer, or provider plugin** | [Core Concepts](guide/core-concepts.md) → [Host & Provider Integration Guide](guide/integration.md) → [Protocol Spec](spec/protocol.md) · [`schemas/`](../schemas/) |
| **Implementing or verifying against exact `v0.3` rules** | [Normative Specification Index](spec/index.md) → [Language](spec/language.md) · [Storage](spec/storage-and-awareness.md) · [CLI](spec/cli.md) · [Diagnostics](spec/diagnostics.md) |
| **Reviewing releases, upgrades, or machine contract diffs** | [Versioning & Compatibility Spec](spec/versioning.md) · [`CHANGELOG.md`](../CHANGELOG.md) · `adm guide upgrade --from <version>` |

---

## Informative Documentation (Guides)

| Document | Audience | Scope |
|---|---|---|
| [Getting Started](getting-started.md) | Users, model authors, agent operators | Installation, 3-minute Quickstart, first model & instance, examples, and overview of connecting coding agents |
| [Host & Workspace Adoption Guides](hosts/index.md) | Users, coding agents | Official plugin setup ([Claude Code](hosts/claude-code.md), [Antigravity](hosts/antigravity.md)), agent-led adoption playbook (pre-adoption safety gate, three-layer separation, codebase boundaries, open-world protocol patterns), and manual guides for [Codex](hosts/codex.md) and [Cursor](hosts/cursor.md) |
| [Core Concepts](guide/core-concepts.md) | All readers | Complete `v0.3` 21-concept framework: closed/open worlds, Host & Harness, Work Closure, structural elements, rules, activities, verification, Progressive Context, Awareness, evolution, and Model Bundles |
| [Modeling & Evolution Guide](guide/modeling.md) | Model authors, domain designers | Practical modeling discipline: Work Closure audit, Entity identity, detail-slot pruning, Aggregate boundaries, 3-step medium selection, `ref` vs Awareness, bidirectional evolution, safe revision, and adopting external methodologies |
| [Host & Provider Integration Guide](guide/integration.md) | Host developers, plugin authors | Host & harness responsibilities, provider-neutral session injection, CLI `--json` vs `adm serve` (JSON-RPC 2.0), IR & JSON Schemas, 3-axis version alignment, agent-led semantic upgrade orchestration, release consumption, and security boundaries |

---

## Normative Specifications & Machine Contracts

### Normative Specification Suite ([`docs/spec/`](spec/index.md))

The normative specification defines `adm v0.3` using RFC 2119 (`MUST`/`SHOULD`/`MAY`) requirements, EBNF grammar, canonical data rules, wire contracts, and complete diagnostic catalogs:

| # | Document | Normative Scope |
|---|---|---|
| 1 | [Index & Conformance](spec/index.md) | RFC 2119 conventions, conformance levels, input safety limits, schema & fixture index |
| 2 | [Declaration Language](spec/language.md) | `.adm` lexical rules, EBNF grammar, scoping, types, `ref`, `where` semantics, rules, activities, and reserved keys |
| 3 | [Storage & Awareness](spec/storage-and-awareness.md) | Canonical formats (`yaml`, `markdown`, `jsonl`, `external`), `<id>/` attachments, symlink prohibition, atomic `import`, derived index, and `.admaware` |
| 4 | [CLI Contract](spec/cli.md) | All 15 CLI commands, `--root`, `--json`, exit codes, `search` (`--where`, `--in`, `--show`), size guards, `Note` catalog, and `run` execution limits |
| 5 | [Protocol & Machine Contracts](spec/protocol.md) | `adm serve` stdio JSON-RPC 2.0 wire protocol, `adm ir`, `adm schema`, and `schemas/*.json` mapping |
| 6 | [Diagnostics & Validation](spec/diagnostics.md) | 3-layer validation model, `deprecated-*` infrastructure, and complete catalog of all 44 diagnostic codes |
| 7 | [Versioning & Compatibility](spec/versioning.md) | 3-axis versioning (`adm_version`, `ir_version`, `protocol_version`), `0.x` to `1.0` freeze, optional `edition`, and `guide upgrade` Track 1 / Track 2 contract |

### Machine-Readable Companions

- **JSON Schemas ([`schemas/`](../schemas/))**: 13 canonical schemas governing `adm ir`, `adm serve`, and `--json` outputs (`brief`, `check`, `error`, `guide`, `impact`, `import`, `init`, `ir`, `model`, `prompt`, `read`, `run`, `search`).
- **Conformance Suite ([`tests/conformance/`](../tests/conformance/))**: Executable behavioral fixtures covering declaration parsing, storage formats, CLI commands, and protocol contracts.
- **Release & Contract History ([`CHANGELOG.md`](../CHANGELOG.md))**: Three-reader changelog (*Users & Model Authors*, *Agents & Model Upgrades*, *Hosts & Providers*).

- **Examples ([`examples/`](../examples/))**: Ready-to-run standalone domain models (`trip-planner`, `service-ops`) showcasing `yaml`, `markdown`, `jsonl`, `ref`, `Policy`, `Invariant`, `Specification`, `Method`/`Service`, and `.admaware`.
- **Governance & Security**: [`CONTRIBUTING.md`](../CONTRIBUTING.md) · [`SECURITY.md`](../SECURITY.md) · [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md) · [`LICENSE`](../LICENSE)

---

## Built-In Agent Surface

`adm` ships its agent-facing prompt and on-demand reference guides directly inside the binary (source in [`crates/adm-core/guide/`](../crates/adm-core/guide/)) so agent instructions never drift from the installed engine version:

- `adm prompt` — static base working rules for agent sessions
- `adm guide modeling` (`evolution`, `judgment`, `revision`, `syntax`, `scripts`) — on-demand modeling guides
- `adm guide upgrade [--from <version>]` — model-affecting version transition guide and structured upgrade metadata
