# `adm` Normative Specification — Index & Conformance

- **Specification Series**: `adm` (Agent Domain Model) Official Documentation, Part 2 (Normative)
- **Target Baseline**: `adm v0.2.0` (Pre-1.0)
- **Contract Versions**: `adm_version = "0.2.0"`, `ir_version = "0.2.0"`, `protocol_version = "0.2"`

This specification defines the normative requirements for **`adm` (Agent Domain Model)**: its declaration language, storage media, cross-model awareness format, command-line contract, JSON-RPC wire protocol, diagnostic catalog, and versioning policy.

For conceptual introductions, modeling discipline, and integration tutorials, see Part 1 (Informative): [Documentation Home](../index.md), [Getting Started](../getting-started.md), [Core Concepts](../guide/core-concepts.md), [Modeling & Evolution Guide](../guide/modeling.md), and [Host & Provider Integration Guide](../guide/integration.md).

---

## 1. Normative Conventions

The key words **"MUST"**, **"MUST NOT"**, **"REQUIRED"**, **"SHALL"**, **"SHALL NOT"**, **"SHOULD"**, **"SHOULD NOT"**, **"RECOMMENDED"**, **"NOT RECOMMENDED"**, **"MAY"**, and **"OPTIONAL"** in this specification suite are to be interpreted as described in [BCP 14](https://www.rfc-editor.org/info/bcp14) ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119), [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)) when, and only when, they appear in all capitals, as shown here.

### 1.1 Normative vs. Informative Content

- Sections and tables in `docs/spec/` are **normative** unless explicitly labeled *(Informative)* or presented as non-normative notes/examples.
- The machine-readable JSON Schemas in [`schemas/`](../../schemas/) and executable fixtures in [`tests/conformance/`](../../tests/conformance/) are **normative companions** to this specification. Where prose and a schema/conformance fixture disagree, the discrepancy is a defect to be resolved so all three remain aligned.
- Part 1 documentation (`README.md`, `docs/index.md`, `docs/getting-started.md`, `docs/guide/`) is **informative**.

### 1.2 Notation

- **Grammar**: Productions use ISO/IEC 14977-style EBNF with literal strings in double quotes (`"entity"`), optional elements in brackets (`[ ... ]`), repetition in braces (`{ ... }`), alternation with `|`, and character classes in `[a-z]`.
- **Paths**: Model-relative paths use forward slashes (`/`) on all platforms in declarations, diagnostics, IR, and JSON outputs.
- **Line & Column Numbers**: Source positions are **1-based** line numbers and **1-based** Unicode scalar value (character) column numbers unless otherwise noted.

---

## 2. Specification Modules

This specification is organized into seven normative documents:

| # | Document | Normative Scope |
|---|---|---|
| 1 | [Index & Conformance](index.md) *(this document)* | RFC 2119 conventions, conformance profiles, input safety limits, and index of `schemas/` and `tests/conformance/` |
| 2 | [Declaration Language](language.md) | `.adm` lexical rules, line-oriented grammar, scopes, types, `ref`, `where` evaluation semantics, rules, activities, and reserved keys |
| 3 | [Storage & Awareness](storage-and-awareness.md) | Canonical data model, built-in media (`yaml`, `markdown`, `jsonl`), `external` stores, `<id>/` attachments, symlink prohibition, atomic `import`, derived index, and `.admaware` |
| 4 | [CLI Contract](cli.md) | All 14 CLI commands, root resolution (`--root` / `ADM_ROOT` / `cwd`), `--json`, exit codes, `search` (`--where`, `--in`, `--show`), size guards, `Note` catalog, and `run` execution/stderr limits |
| 5 | [Protocol & Machine Contracts](protocol.md) | `adm serve` stdio JSON-RPC 2.0 wire framing, lifecycle and command methods, error codes, `adm ir`, `--instance-schema`, and `schemas/*.json` mapping |
| 6 | [Diagnostics & Validation](diagnostics.md) | 3-layer validation architecture, single-instance vs. full check, `.admaware` warnings, `deprecated-*` infrastructure, and all 44 stable diagnostic codes |
| 7 | [Versioning & Compatibility](versioning.md) | 3-axis versioning (`adm_version`, `ir_version`, `protocol_version`), `0.x` to `1.0` freeze, post-1.0 additive rules, optional `edition`, and `guide upgrade` Track 1 / Track 2 contract |

---

## 3. Conformance Levels

An implementation claiming conformance with `adm v0.2.0` MUST declare which conformance level(s) it satisfies:

### Level 1: Core Language & Storage Engine (`Core`)

A `Core` implementation MUST conform to:
- [Declaration Language](language.md) (UTF-8 decoding, line-oriented parser, Layer 1 static checks, IR construction, `where` evaluation semantics).
- [Storage & Awareness](storage-and-awareness.md) (closed-place enforcement, symlink rejection, `yaml` / `markdown` / `jsonl` / `external` canonicalization, atomic `import`, `.admaware` evaluation).
- [Diagnostics & Validation](diagnostics.md) (3-layer check semantics and all 44 stable diagnostic codes with their normative severities).
- [Input Safety Limits](#4-global-input-safety-limits) below.

### Level 2: CLI Implementation (`CLI`)

A `CLI` implementation MUST conform to `Core` and:
- [CLI Contract](cli.md) (all 14 subcommands, root resolution order, exit codes `0`/`1`/`2`, `--json` outputs conforming to `schemas/*.json`, `Note` emission, size guards, and `run` execution guards).
- [Versioning & Compatibility](versioning.md) (`adm --version`, `adm prompt`, `adm guide upgrade [--from <version>]`).

### Level 3: Host Protocol Server (`Server`)

A `Server` implementation MUST conform to `Core` and:
- [Protocol & Machine Contracts](protocol.md) (`adm serve` `Content-Length` framing, JSON-RPC 2.0 single-object dispatch, `initialize`/`shutdown`/`exit`, all 13 command methods, strict unknown-parameter rejection, and exact alignment with `schemas/*.json`).

### Level 4: Full `adm` Engine (`Full`)

A `Full` implementation (such as the reference Rust implementation in `crates/adm-core` and `crates/adm`) MUST conform to `Core`, `CLI`, and `Server`, and MUST pass every test in [`tests/conformance/`](../../tests/conformance/) and [`schemas/`](../../schemas/) validation.

### Consumer Conformance (`Host` / `Plugin`)

A host application or provider plugin consuming `adm` conforms when it:
- Verifies `protocol_version`, `ir_version`, and `adm_version` from `initialize` (or CLI `--json`),
- Ignores unknown JSON fields added within a compatible major version,
- Surfaces unverified/incomplete `Note` entries rather than treating incomplete results as empty or clean, and
- Respects the write boundary for `## Awareness` targets and does not auto-rewrite semantic model declarations.

---

## 4. Global Input Safety Limits

To prevent pathological inputs from exhausting memory, overflowing the stack, or hanging an engine process, conforming implementations MUST enforce the following input safety limits (distinct from domain modeling depth, which is unconstrained within these bounds):

| Limit | Normative Value | Scope | Failure Behavior |
|---|---|---|---|
| `MAX_DEPTH` | `128` nesting levels | `.adm` block nesting; YAML sequence/mapping nesting (including alias expansion); JSON array/object nesting | `.adm`: `syntax-error`; YAML/JSON instances: `parse-error` |
| `MAX_ALIAS_NODES` | `100,000` nodes per file | Total nodes unfolded via YAML aliases in a single document | `parse-error` |
| `MAX_MESSAGE_BYTES` | `67,108,864` bytes (`64 MiB`) | Single `adm serve` JSON-RPC message body (`Content-Length`) | JSON-RPC `-32700` parse error and server exit `1` |
| `run` / `op get` timeout | `30` seconds | Captured execution (`adm run --json`, `adm serve` `run`, `op get`) | Terminates process group; returns `run-failed` or `external-get-failed` |
| `run` / `op get` `max_stdout` | `1,048,576` bytes (`1 MiB`) | Captured execution `stdout` | Terminates process group; returns `run-failed` or `external-get-failed` |
| `run` / `op get` `max_stderr` | `1,048,576` bytes (`1 MiB`) | Captured execution `stderr` | Continues draining without blocking child; keeps first `1 MiB` (UTF-8 boundary-safe) and appends truncation marker |

---

## 5. Index of Machine Contracts (`schemas/`)

All 13 canonical JSON Schema files in [`schemas/`](../../schemas/) are generated from the normative Rust report types (`crates/adm-core/src/schema.rs`) and verified by `cargo test -p adm --test schemas`:

| Schema File | Root Type | Governs |
|---|---|---|
| [`schemas/ir.json`](../../schemas/ir.json) | `IrReport` | `adm ir [--json]`, `adm serve` `ir` (without `instance_schema`) |
| [`schemas/brief.json`](../../schemas/brief.json) | `BriefReport` | `adm brief --json`, `adm serve` `brief` |
| [`schemas/model.json`](../../schemas/model.json) | `ModelReport` | `adm model --json`, `adm serve` `model` |
| [`schemas/read.json`](../../schemas/read.json) | `ReadReport` | `adm read --json`, `adm serve` `read` |
| [`schemas/search.json`](../../schemas/search.json) | `SearchReport` | `adm search --json`, `adm serve` `search` |
| [`schemas/check.json`](../../schemas/check.json) | `CheckReport` | `adm check --json`, `adm serve` `check` |
| [`schemas/impact.json`](../../schemas/impact.json) | `ImpactReport` | `adm impact --json`, `adm serve` `impact` |
| [`schemas/import.json`](../../schemas/import.json) | `ImportReport` | `adm import --json`, `adm serve` `import` |
| [`schemas/run.json`](../../schemas/run.json) | `RunReport` | `adm run --json`, `adm serve` `run` |
| [`schemas/init.json`](../../schemas/init.json) | `InitReport` | `adm init --json`, `adm serve` `init` |
| [`schemas/prompt.json`](../../schemas/prompt.json) | `PromptReport` | `adm prompt --json`, `adm serve` `prompt` |
| [`schemas/guide.json`](../../schemas/guide.json) | `GuideReport` | `adm guide --json`, `adm serve` `guide` |
| [`schemas/error.json`](../../schemas/error.json) | `ErrorReport` | All CLI `--json` error exits (`1` and `2`) |

In addition, `adm ir --instance-schema <Entity>` (and `adm serve` `ir` with `instance_schema`) dynamically emits a JSON Schema (Draft 2020-12) describing that Entity's canonical instance object. See [Protocol & Machine Contracts §4.2](protocol.md#42-entity-instance-schema-adm-ir---instance-schema).

---

## 6. Index of Conformance Fixtures (`tests/conformance/`)

The executable conformance suite lives under [`tests/conformance/`](../../tests/conformance/) and is executed by `cargo test -p adm --test conformance` alongside targeted contract tests in `crates/adm/tests/`:

| Directory / Test Suite | Specification Area | Representative Coverage |
|---|---|---|
| [`tests/conformance/cli/`](../../tests/conformance/cli/) | CLI version & basics | `version` (`adm --version`) |
| [`tests/conformance/spec01/`](../../tests/conformance/spec01/) | [Declaration Language](language.md) | Identifiers, `id` scope, `ref` & cycle SCCs, 2-tier policies, `spec where`, activities, repositories, `v0.1` `removed-*` transitions, UTF-8/BOM, syntax errors, slot counts |
| [`tests/conformance/spec02/`](../../tests/conformance/spec02/) | [Storage & Awareness](storage-and-awareness.md) | Closed places, `.adm/` rejection, hidden/meta files, instance names, YAML/Markdown/JSONL lossless parsing, plain-value hints, canonical JSONL |
| [`tests/conformance/spec03/`](../../tests/conformance/spec03/) | [Diagnostics & Validation](diagnostics.md) | Declaration error gating, unreadable places, unverified contract, 3-layer check, single-instance check |
| [`tests/conformance/spec04/`](../../tests/conformance/spec04/) | [CLI Contract](cli.md) & [Storage & Awareness](storage-and-awareness.md) | `--root`/`ADM_ROOT`/`cwd`, size guards, input safety limits, `brief`, `guide`, `init`, `.admaware` & warnings, `model` redirect, `read` depth/pagination, `search` (`--where`, `--in`, `--show`, mixed dates, evidence), `impact`, atomic `import`/`export` & `stale-import`, `run`, `--instance-schema` |
| [`tests/conformance/spec05/`](../../tests/conformance/spec05/) | [Protocol & Machine Contracts](protocol.md) | `adm serve` framing, `initialize`, command dispatch, error responses |
| [`tests/conformance/real/`](../../tests/conformance/real/) | End-to-end real models | Multi-entity reference models (`home`, `self-dev`) across `brief`, `model`, `read`, `search`, `check`, `impact`, `export`, `import`, `ir`, `run`, `serve` |
| `crates/adm/tests/*.rs` | Targeted contract invariants | `codes.rs` (44 diagnostic codes), `schemas.rs` (13 schemas), `serve.rs`, `closed.rs`, `freshness.rs`, `limits.rs`, `op_bytes.rs`, `ref_cycles.rs`, `run_path.rs`, `symmetric_activities.rs`, `transfer.rs`, `unreadable.rs`, `slice7_regressions.rs` |
