# `adm` Diagnostics & 3-Layer Validation Specification

- **Document**: `docs/spec/diagnostics.md`
- **Target Baseline**: `adm v0.2.0` (44 Stable Diagnostic Codes)
- **Related Specs**: [Index](index.md) · [Declaration Language](language.md) · [Storage & Awareness](storage-and-awareness.md) · [CLI Contract](cli.md) · [Versioning](versioning.md)

This document specifies `adm`'s 3-layer validation architecture, diagnostic structure and ordering, full vs. single-instance `adm check` behavior, `.admaware` warning handling, the `deprecated-*` warning infrastructure, and the complete normative catalog of all **44** stable diagnostic codes.

---

## 1. Diagnostic Structure and Ordering

Every diagnostic emitted by `adm` (`Diagnostic` in [`schemas/check.json`](../../schemas/check.json), [`schemas/brief.json`](../../schemas/brief.json), [`schemas/import.json`](../../schemas/import.json)) has the following fields:

| Field | Type | Normative Definition |
|---|---|---|
| `severity` | `"error"` \| `"warning"` | `"error"` fails `adm check` (exit `1`) and `adm import` (exit `1`); `"warning"` never fails exit status. |
| `code` | string | Stable kebab-case identifier from §4 (or `deprecated-*` per §3). Scripts and hosts filter on `code`. |
| `file` | string | File path relative to `<model-root>` using `/` (or `op get <Entity>/<id>` for external payloads, or `<input-label>` for `adm import`). |
| `line` | integer (u32) | 1-based line number. |
| `column` | integer (u32), optional | 1-based character column number when applicable (omitted from JSON when absent). |
| `message` | string | Human- and agent-actionable English explanation naming cause and corrective direction. |

- **Text format**: `<severity> <file>:<line>[:<column>] <code> <message>`
- **Deterministic sorting**: Diagnostics MUST be sorted lexicographically by `(file, line, column.unwrap_or(0), code, message)`.

---

## 2. Three-Layer Validation Model

`adm check` validates a model strictly in three ordered layers, plus optional external reference checks and `.admaware` awareness checks:

### Layer 1: Declarations (`.adm/model.adm`)
1. If `.adm/model.adm` is blank/comments-only, `adm check` emits `Note::NoModelDeclared`, 0 diagnostics, and exits `0`.
2. If `.adm/model.adm` fails UTF-8 decoding or parsing, `adm check` emits a single `syntax-error`, appends `Note::InstanceChecksSkipped`, and stops (exit `1`).
3. Otherwise, Layer 1 runs all static checks: `v0.1` removed-construct transition errors, slot presence/cardinality/conflict, root-only items, naming scopes, reserved `id`, `ref` targets and SCC cycles, repository `path`/`body`/`id`/`op get`, `skill` frontmatter, `run` executable lookup, and `spec where` condition validation.
4. **Gating rule**: If Layer 1 produces **any `error`**, Layers 2 and 3 MUST NOT run; `adm check` appends `Note::InstanceChecksSkipped` (and in full-model check still evaluates `.admaware` warnings). Layer 1 **warnings** (`text-leading-quote`, `activity-description-long`, `deprecated-*`) do NOT block Layers 2 and 3.

### Layer 2: Closed Places (Full Check Only)
Runs only on full `adm check` (omitted on single-instance `adm check <Entity>/<id>`):
- Inspects `adm_instances/`, every `yaml`/`markdown` Entity place, every `jsonl` file and attachment base folder, and `.adm/import-*` staging leftovers.
- Reports `undeclared-entry` (error), `orphan-attachment` (warning), `stale-import` (warning), and `parse-error` (if a closed folder itself cannot be read).

### Layer 3: Instances and Referential Integrity
- **Full `adm check`**:
  - Collects all cached Layer 3 parse, structure, ID, key, required-field, type, choice, and `ref` syntax errors across every file-medium Entity.
  - Verifies every local file-to-file `ref` target exists (`ref-missing`). If the target Entity's place has unreadable data that makes existence uncertain, `ref-missing` MUST be suppressed and `Note::UnreadablePlaces` MUST be reported instead.
  - With `--check-external`: runs `op get` once per distinct referenced `external` `<Entity>/<id>` (1-hop limit). Validates the returned payload if the external Entity declares fields, and checks local file `ref`s inside that payload (never recursively invoking `op get` on external-to-external refs).
  - Appends `.admaware` warnings (always `warning` severity).
- **Single-instance `adm check <Entity>/<id>`**:
  - Checks that specific instance (file medium or `external` via `op get`), reports its Layer 3 diagnostics (including `jsonl` duplicate `id` conflicts for that `id`), its Aggregate `invariants` (verbatim source for semantic verification by the agent), its `outgoing` and `incoming` references, and any applicable unverified `Note`s (`UnreadablePlaces`, `InvalidValues`, `ExternalIncomingNotIndexed`).
  - Honors `--check-external` (1-hop: when the checked target is a file instance, verifies its outgoing `external` refs; when the checked target is itself `external`, does NOT recurse into further external refs).
  - Outgoing refs blocked by an unreadable target place report `RefStatus::Unreadable` and suppress `ref-missing`.
  - Excludes `.admaware` warnings and Layer 1 warnings.

---

## 3. Deprecation Warning Infrastructure (`deprecated-*`)

`adm` reserves the code prefix `deprecated-` (`DEPRECATED_PREFIX = "deprecated-"`) for future syntax or semantic grace-window warnings:
- Every `deprecated-*` diagnostic MUST have severity `warning` (never fails `adm check` exit code).
- When `adm check` emits one or more `deprecated-*` warnings, it MUST append `Note::DeprecatedDeclarations` (`→ deprecated declarations found · run adm guide upgrade`).
- When `adm brief` encounters `deprecated-*` warnings in Layer 1, it MUST set `deprecation_warnings` to their count and print an upgrade signpost line in text mode.
- In `v0.2.0` (pre-1.0), removed `v0.1` constructs emit direct `removed-*` errors rather than `deprecated-*` warnings; zero active `deprecated-*` codes are emitted in `v0.2.0`.

---

## 4. Complete Catalog of All 44 Stable Diagnostic Codes

All 44 codes below are pinned in `crates/adm-core/src/diag.rs` (`codes::ALL`) and verified by `crates/adm/tests/codes.rs`.

### 4.1 Layer 1 — Declarations (18 Codes)

| # | Code | Severity | Trigger Condition |
|---|---|---|---|
| 1 | `syntax-error` | `error` | Invalid UTF-8 in `.adm/model.adm`, lexical/grammar violation, unclosed `{` or `"""`, dedent violation in `"""`, multi-line `summary`, second `model` block, or nesting > `MAX_DEPTH` (`128`). |
| 2 | `text-leading-quote` | `warning` | Single-line declaration text slot starts with `"` or `:` (quotes/colons are literal, not syntax). |
| 3 | `activity-description-long` | `warning` | An `op`, `method`, or `service` `description` spans more than 10 source lines (signals extracting a Skill package). |
| 4 | `slot-missing` | `error` | Required slot omitted: `model`/`entity`/`policy` `summary`; `entity` `identity`; root `entity` `repository`; `policy` `rule`/`rationale`; `spec` `criteria`; empty `where` block; `group` with no sub-fields; `choice` with no options; `markdown` `body`; `external` `id` or `op get`; activity with none of `description`/`run`/`skill`. |
| 5 | `slot-duplicate` | `error` | Single-occurrence slot repeated (`summary`, `identity`, `repository`, `path`, `body`, `id`, `rule`, `rationale`, `criteria`, `where`, `description`, `run`, `skill`, or duplicate `many`/`required` field modifier). |
| 6 | `slot-conflict` | `error` | Activity declares `skill` together with `run` or `description`. |
| 7 | `root-only-item` | `error` | Child `entity` declares `repository`, `invariant`, `policy`, `spec`, or `method`. |
| 8 | `name-duplicate` | `error` | Duplicate identifier in model top-level scope, case-insensitive collision among file-medium root Entities, duplicate member inside an `entity` (fields, child Entities, policies, specs, methods, ops), duplicate sub-field in `group`/option, duplicate option in `choice`, or duplicate target in `ref`. |
| 9 | `reserved-key` | `error` | Direct field or direct child `entity` inside any `entity` is named `id`. (Allowed inside `group` and `choice` option sub-fields.) |
| 10 | `ref-target-unknown` | `error` | `ref` target does not name any declared root `entity` in the current model. |
| 11 | `ref-target-not-root` | `error` | `ref` target names a child `entity` inside an Aggregate rather than an Aggregate root. |
| 12 | `ref-cycle` | `error` | Type-level `ref` graph across 2 or more distinct root Entities forms a cycle (one error per strongly connected component; self-references are allowed). |
| 13 | `path-invalid` | `error` | `repository` `path` is absolute (`/` or `~`), leaves model root (`..`), resolves to root itself, enters `.adm/` (case-insensitive), or for `jsonl` does not end with `.jsonl`. |
| 14 | `path-overlap` | `error` | Resolved instance places of two distinct root Entities (including a `jsonl` attachment base folder) are equal or nested (case-insensitive). |
| 15 | `body-invalid` | `error` | `repository markdown` `body` lists a duplicate key, an undeclared root field, or a field that is not single-valued `text`. |
| 16 | `skill-invalid` | `error` | `skill` path is invalid relative path, `<path>/SKILL.md` is missing/unreadable/non-UTF-8, frontmatter lacks `name` or `description`, or frontmatter `name` differs from the skill's folder name. |
| 17 | `run-command-missing` | `error` | `run` command fails tokenization (empty/unclosed quote), relative program containing `/` does not exist under `<model-root>`, bare program not found on caller's `PATH`, or lookup I/O error. |
| 18 | `where-invalid` | `error` | `spec where` condition has an unresolved path, incompatible operator for target type, invalid literal (`number`/`date`/`choice`/`ref`), or `ref` target Entity not declared on that `ref` field. |

### 4.2 Layer 1 — Removed `v0.1` Transition Diagnostics (4 Codes)

All four transition diagnostics are Layer 1 `error`s pointing to `adm guide upgrade`:

| # | Code | Severity | Trigger Condition |
|---|---|---|---|
| 19 | `removed-upstream` | `error` | `upstream ...` inside `model` block (removed in `0.2`; use `.admaware` + `--root`). |
| 20 | `removed-use` | `error` | Top-level `use ...` or entity-level `use <Policy>` (removed in `0.2`). |
| 21 | `removed-shared-policy` | `error` | Top-level `policy ... { ... }` outside `model` / `entity` (removed in `0.2`; move to `model` or `entity`). |
| 22 | `removed-cross-model-ref` | `error` | Dotted `ref <alias>.<Entity>` target (removed in `0.2`; store external address as `text` or model a local Entity). |

### 4.3 Layer 2 — Closed Places (3 Codes)

| # | Code | Severity | Trigger Condition |
|---|---|---|---|
| 23 | `undeclared-entry` | `error` | Unauthorized entry in a closed place: any symbolic link in/along a closed place, non-UTF-8 filename, non-meta hidden file, undeclared file/folder in `adm_instances/`, wrong extension (e.g., `.yml`) or non-kebab-case folder in `yaml`/`markdown` place, or non-directory/invalid-id entry in a `jsonl` attachment base. |
| 24 | `orphan-attachment` | `warning` | Valid `<id>/` attachment directory exists in a `yaml`/`markdown` place or `jsonl` attachment base with no matching instance `<id>`. |
| 25 | `stale-import` | `warning` | Leftover `.adm/import-*` staging directory remains from an interrupted `adm import` (also blocks subsequent `adm import` runs with error code `stale-import` until inspected and removed). |

### 4.4 Layer 3 — Instances & Import Validation (13 Codes)

| # | Code | Severity | Trigger Condition |
|---|---|---|---|
| 26 | `parse-error` | `error` | Unreadable folder/file, invalid UTF-8 in instance file/line, malformed YAML/JSON, multi-document YAML, unclosed markdown frontmatter, non-object JSONL line, nesting > `MAX_DEPTH` (`128`), YAML alias unfolding > `MAX_ALIAS_NODES` (`100,000`), or `import` blocked by unreadable target place. |
| 27 | `duplicate-key` | `error` | Duplicate mapping/object key in YAML instance, markdown frontmatter, or JSONL/JSON object. |
| 28 | `markdown-structure` | `error` | Markdown instance contains top-level H1, text/blocks/link-defs before first `##`, a `body` field placed in frontmatter, a `## <key>` heading not declared in `body` (including headings with inline markup/escapes), or duplicate `## <key>` sections. |
| 29 | `id-invalid` | `error` | Instance filename stem (`yaml`/`markdown`), child `entity` map key, JSONL `"id"` (missing, non-string, or invalid format), `import` `"id"`, or `op get` returned `"id"` not matching the requested `<id>`. |
| 30 | `id-duplicate` | `error` | Same `id` appears on multiple lines of a `jsonl` file or `adm import` input batch. |
| 31 | `id-exists` | `error` | `adm import`: target `<Entity>/<id>` already exists on disk (import never overwrites). |
| 32 | `medium-unfit` | `error` | `adm import`: canonical instance cannot round-trip unchanged through its target medium (e.g., `markdown` `body` text containing `#`/`##` headings, Setext underlines, or leading whitespace/blank lines). |
| 33 | `undeclared-key` | `error` | Key in an instance map, `group`, or `choice` option sub-field map is not declared in `.adm/model.adm`. |
| 34 | `required-missing` | `error` | A `required` field of an Entity, populated `group`, or chosen `choice` option is absent or normalizes to empty. |
| 35 | `type-mismatch` | `error` | Value violates its declared type: non-map instance/child-kind/option-payload, quoted YAML number, invalid/inexact number (integer > `2^53` or rounding float), invalid ISO 8601 date, non-list for `many`, empty element in `many`, multi-key map for `choice`, or wrong JSON/YAML node kind. |
| 36 | `choice-unknown` | `error` | `choice` value names an option key not declared on that field. |
| 37 | `ref-invalid` | `error` | `ref` value is not a valid `<Entity>/<id>` address or targets an Entity not listed in the field's declared targets. |
| 38 | `ref-missing` | `error` | `ref` target `<Entity>/<id>` does not exist (file medium, `import` batch, or `op get` returning `null` under `--check-external`). Suppressed when blocked by unreadable places. |

### 4.5 External Stores (2 Codes)

| # | Code | Severity | Trigger Condition |
|---|---|---|---|
| 39 | `external-get-failed` | `error` | `op get` failed to start, timed out (`30s`), exceeded `max_stdout` (`1 MiB`), exited non-zero, or emitted non-UTF-8 / invalid JSON / non-object JSON (during `adm check --check-external` or single `adm check` on an external instance). |
| 40 | `external-get-skipped` | `warning` | `op get` is prose-only or a Skill (not `run`), so `adm check` cannot verify external references or the external instance automatically. |

### 4.6 `.admaware` Awareness List (4 Codes — Always Warnings)

| # | Code | Severity | Trigger Condition |
|---|---|---|---|
| 41 | `awareness-syntax` | `warning` | `.admaware` is a directory, unreadable, dangling symlink, non-UTF-8, or contains a malformed line (unclosed quote, empty path, missing/extra tokens, or invalid target syntax). |
| 42 | `awareness-model-invalid` | `warning` | Source model path in `.admaware` has no `.adm/model.adm`, is undeclared, has a syntax error, has Layer 1 declaration errors, or its index cannot be read. |
| 43 | `awareness-target-invalid` | `warning` | `.admaware` lists the current model itself, names a Service / child Entity / unknown Entity in the source model, names a missing file instance, or cannot read source instance data. |
| 44 | `awareness-duplicate` | `warning` | Same `(canonical_model_root, target)` appears more than once in `.admaware`. |
