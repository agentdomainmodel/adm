# `adm` Documentation

Welcome to the official documentation for **`adm` (Agent Domain Model)** — `v0.2.0` (Pre-1.0).

`adm` is an open, local-first domain model engine designed for autonomous agents, humans, and host applications. This documentation is organized into two distinct layers following open-standard conventions:

- **Informative Documentation** (`getting-started.md`, `guide/`): Explains concepts, modeling judgment, workflows, and integration patterns with concrete examples and rationale.
- **Normative Specifications & Machine Contracts** (`schemas/`, `tests/conformance/`, and the planned `spec/` suite): Defines exact syntax, storage formats, CLI behavior, JSON-RPC wire protocols, diagnostic codes, and compatibility guarantees.

---

## Reader Paths

Choose the path that matches your role:

| If you are… | Start here |
|---|---|
| **New to `adm`** | [Getting Started](getting-started.md) → [Core Concepts](guide/core-concepts.md) |
| **Designing or evolving a domain model** | [Core Concepts](guide/core-concepts.md) → [Modeling & Evolution Guide](guide/modeling.md) |
| **Building a host app, viewer, or provider plugin** | [Core Concepts](guide/core-concepts.md) → [Host & Provider Integration Guide](guide/integration.md) → [`schemas/`](../schemas/) |
| **Reviewing releases, upgrades, or machine contract diffs** | [`CHANGELOG.md`](../CHANGELOG.md) · `adm guide upgrade --from <version>` |

---

## Informative Documentation (Guides)

| Document | Audience | Scope |
|---|---|---|
| [Getting Started](getting-started.md) | Users, model authors, agent operators | Installation, 3-minute Quickstart, first model & instance, connecting coding agents (`adm prompt` + `adm brief`) |
| [Core Concepts](guide/core-concepts.md) | All readers | Complete `v0.2.0` conceptual framework: closed/open worlds, Work Closure, structural elements, rules, activities, verification, Progressive Context, Awareness, and evolution |
| [Modeling & Evolution Guide](guide/modeling.md) | Model authors, domain designers | Practical modeling discipline: Work Closure audit, Entity identity, detail-slot pruning, Aggregate boundaries, 3-step medium selection, `ref` vs Awareness, bidirectional evolution, and safe revision |
| [Host & Provider Integration Guide](guide/integration.md) | Host developers, plugin authors | Provider-neutral session injection, CLI `--json` vs `adm serve` (JSON-RPC 2.0), IR & JSON Schemas, 3-axis version alignment, agent-led semantic upgrade orchestration, and security boundaries |

---

## Normative Specifications & Machine Contracts

The authoritative machine contracts shipped with `v0.2.0` live directly in this repository:

- **JSON Schemas ([`schemas/`](../schemas/))**: 13 canonical schemas governing `adm ir`, `adm serve`, and `--json` outputs (`brief`, `check`, `error`, `guide`, `impact`, `import`, `init`, `ir`, `model`, `prompt`, `read`, `run`, `search`).
- **Conformance Suite ([`tests/conformance/`](../tests/conformance/))**: Executable behavioral fixtures covering declaration parsing, storage formats, CLI commands, and protocol contracts.
- **Release & Contract History ([`CHANGELOG.md`](../CHANGELOG.md))**: Three-reader changelog (*Users & Model Authors*, *Agents & Model Upgrades*, *Hosts & Providers*).

### Planned Normative Specification Suite (`docs/spec/`)

The full prose normative specification suite (RFC 2119 terminology, EBNF grammar, full diagnostic table, and wire contract prose) is tracked as the next documentation phase with seven focused modules:

1. `spec/index.md` — Normative conventions (`MUST`/`SHOULD`/`MAY`), conformance levels, schema & fixture index
2. `spec/language.md` — `.adm` declaration language grammar, scoping, types, `ref`, `where`, rules, and activities
3. `spec/storage-and-awareness.md` — Canonical formats (`yaml`, `markdown`, `jsonl`, `external`), `<id>/` attachments, symlink prohibition, atomic `import`, and `.admaware`
4. `spec/cli.md` — Contract for all 14 CLI commands, `--root`, `--json`, exit codes, `search`, and unified `Note` semantics
5. `spec/protocol.md` — `adm serve` stdio JSON-RPC 2.0 wire protocol, `adm ir`, and `schemas/*.json` mapping
6. `spec/diagnostics.md` — 3-layer validation model and complete catalog of all 44 diagnostic codes
7. `spec/versioning.md` — 3-axis versioning (`adm_version`, `ir_version`, `protocol_version`), `0.x` to `1.0` freeze, optional `edition`, and `guide upgrade` contract

---

## Built-In Agent Surface

`adm` ships its agent-facing prompt and on-demand reference guides directly inside the binary (source in [`crates/adm-core/guide/`](../crates/adm-core/guide/)) so agent instructions never drift from the installed engine version:

- `adm prompt` — static base working rules for agent sessions
- `adm guide modeling` (`evolution`, `judgment`, `revision`, `syntax`, `scripts`) — on-demand modeling guides
- `adm guide upgrade [--from <version>]` — model-affecting version transition guide and structured upgrade metadata
