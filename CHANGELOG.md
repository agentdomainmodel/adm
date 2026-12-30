# Changelog

All notable changes to `adm` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/), organized into three reader sections per release:

1. **Users & Model Authors** — CLI behavior, declaration language, validation, and user-facing changes.
2. **Agents & Model Upgrades** — embedded prompt (`adm prompt`) and guide updates, `adm guide upgrade` milestones, and Track 1 (meaning-preserving) vs Track 2 (meaning-changing) guidance.
3. **Hosts & Providers (Machine Contract)** — `adm_version`, `ir_version`, `protocol_version`, JSON Schema (`schemas/*.json`) diffs, and `adm serve` contract changes.

---

## [Unreleased]

## [0.3.7] - 2026-12-31

### Users & Model Authors
- Simplified the conceptual and workspace adoption boundary in `docs/guide/core-concepts.md`, `docs/guide/integration.md`, `docs/hosts/` (`index.md`, `claude-code.md`, `antigravity.md`, `codex.md`, `cursor.md`), `docs/getting-started.md`, `docs/index.md`, and `README.md`: made **Closed World & Model Isolation** and **Open World** cleanly MECE, dropped the separate "Reality / Subject" 4th realm taxonomy in favor of the three-layer workspace topology (Closed World, Open World, and Closed Harness Contract) plus practical codebase coexistence and non-duplication guidance, and clarified that ongoing or waiting subjects tracked across sessions belong in closed Entities rather than temporary open-world flow scaffolding.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.6` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.
- Refined `adm prompt` (`rules.md`) and `adm guide modeling evolution` (`evolution.md`) to remove the overbroad "represent permanent real-world subjects through Entities and Repositories" directive and sharpen the line between temporary open-world flow/handoff scaffolding and ongoing subjects tracked in closed Entities.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.6` → `0.3.7`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: unchanged (`"11"`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.

## [0.3.6] - 2026-12-30

### Users & Model Authors
- Moved `adm`'s derived SQLite index out of `<model-root>/.adm/index.db` into the OS standard user cache directory (`~/Library/Caches/adm` on macOS, `$XDG_CACHE_HOME/adm` or `~/.cache/adm` on Linux/Unix, `%LOCALAPPDATA%\adm` on Windows; overridable via `ADM_CACHE_DIR`), and removed automatic `.adm/.gitignore` generation.
- Guaranteed that all read and check commands (`check`, `brief`, `model`, `read`, `search`, `impact`, `export`) and `.admaware` cross-model evaluations never create or modify files inside any model root—keeping git working trees and shared bundle directories completely clean.
- Declaration-only models (0 built-in file instances and no existing cache file) run purely in memory without creating an on-disk cache file; unwritable cache directories (such as strict sandboxes) continue to fall back transparently to in-memory SQLite.
- Existing `.adm/index.db` (plus `-wal`/`-shm`) and `.adm/.gitignore` files from earlier versions are ignored non-destructively and can be deleted safely at any time.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.5` reports `no model-affecting transitions`). Any leftover `.adm/index.db*` and `.adm/.gitignore` files inside existing models are no longer used and may be removed cleanly if desired.
- **Track 2 (Meaning-changing)**: None.
- Updated `adm prompt` (`rules.md`) and `adm guide modeling` (`syntax`, `evolution`, `scripts`) to reflect that `.adm/` holds only versioned model assets and that the derived index lives outside the model root in the user cache directory.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.5` → `0.3.6`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: `"10"` → `"11"` (external user-cache layout with `root_path` stored in `meta`; internal cache rebuilds transparently)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.
- **Environment & Embedding**: Both CLI commands and `adm serve` honor `ADM_CACHE_DIR` (falling back to the OS user cache directory); `adm-core` exposes `LoadOptions::cache_dir` / `Context::with_cache_dir` (defaulting to in-memory when `None`).

## [0.3.5] - 2026-12-30

### Users & Model Authors
- Expanded `docs/guide/core-concepts.md` to 21 concepts by defining **Open World** (two positive axes: *Flow & Handoff* and *Exploration & Margin*) and **Host & Harness** (four universal operating responsibilities) alongside a refined **Closed World & Model Isolation** boundary that separates permanent real-world subjects from ephemeral open-world scaffolding.
- Reframed `docs/hosts/` (`index.md`, `claude-code.md`, `antigravity.md`, `codex.md`, `cursor.md`), `README.md`, `docs/getting-started.md`, and `docs/index.md` around the four-realm workspace topology, workspace-native open-world protocol patterns (issue tracker/git-driven, lightweight local area, or existing notes/journal), and the official standalone `adm` plugin (`https://github.com/agentdomainmodel/plugin`) as the primary onboarding path for Claude Code and Antigravity (with copy-paste prompts and manual hook recipes retained as fallbacks).

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.4` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.
- Refined the host-neutral conceptual boundary in `adm prompt` (`rules.md`), `adm guide modeling`, and `adm guide modeling evolution` to distinguish the closed model, permanent real-world subjects, the open world's two live axes (in-flight work and exploration), and host/harness conventions.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.4` → `0.3.5`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.
- **Integration guide**: Added `docs/guide/integration.md` §2 (*Host & Harness Responsibilities*) defining the four universal operating responsibilities around `adm` and their symmetric realization across dedicated hosts and general-purpose coding-agent plugins.

## [0.3.4] - 2026-12-29

### Users & Model Authors
- Documented the canonical release artifact contract and autonomous host update loop in `docs/guide/integration.md` (§6) and `docs/spec/versioning.md` (§4), and linked [Host Integration](docs/guide/integration.md) directly from the top of `README.md` alongside standalone [Host Adoption Guides](docs/hosts/index.md).
- Combined the macOS `aarch64` and `x86_64` release build jobs in `.github/workflows/release.yml` onto a single runner job for faster release publishing.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.3` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.3` → `0.3.4`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.
- **Release consumption reference**: Dedicated hosts and provider plugins can now follow `docs/guide/integration.md` §6 as the canonical reference for GitHub Release asset naming (7 platform archives, `SHA256SUMS.txt`, `adm-vX.Y.Z-schemas.tar.gz`) and three-reader release note triage.

## [0.3.3] - 2026-12-29

### Users & Model Authors
- Added the canonical agent-led adoption playbook and per-host setup guides in `docs/hosts/` (`index.md`, `claude-code.md`, `codex.md`, `cursor.md`, `antigravity.md`) covering pre-adoption safety checkpoints, three-layer workspace separation (closed domain model, closed harness contract, open workspace), software codebase boundaries, and single-source adoption prompts. Streamlined `README.md`, `docs/getting-started.md`, `docs/index.md`, and `docs/guide/integration.md` to link cleanly to `docs/hosts/`.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.2` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.
- Clarified in `adm prompt` and `adm guide modeling judgment` (§1, §8) that "settled present only" forbids appending change logs inside a standing Entity's fields rather than modeling domain events, history, or measurement runs as their own Entities (often `jsonl`), and reinforced the one-way dependency boundary (closed declarations and instances must not depend on ephemeral open-world notes or workspace files).

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.2` → `0.3.3`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.

## [0.3.2] - 2026-12-28

### Users & Model Authors
- Built prebuilt Linux GNU release archives (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`) with `cargo-zigbuild` targeting `glibc 2.28` so binaries run across Debian 10+, Ubuntu 20.04+, RHEL/Rocky 8+, and Amazon Linux 2023 instead of requiring glibc 2.39.
- Added fully static Linux `musl` release archives (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, with bundled SQLite) for Alpine Linux and minimal container environments, plus automated container smoke tests (Debian 12, Ubuntu 22.04, Alpine) in the release workflow.
- Updated `install.sh` to auto-detect `musl` vs `glibc` on Linux (overridable via `ADM_LIBC=gnu|musl`) and documented the new Linux targets in `docs/getting-started.md`.
- Updated canonical repository, release, and installer URLs to `https://github.com/agentdomainmodel/adm` after transferring the repository to the `agentdomainmodel` GitHub organization.
- Fixed the version-pinning install command in `docs/getting-started.md`: `ADM_VERSION` and `ADM_INSTALL_DIR` were set on `curl` instead of the installer, so both were silently ignored.
- Removed Model Bundle packaging specifications and `adm guide modeling bundle` from `adm` core so the engine stays bundle-agnostic (bundle distribution standards and authoring/adoption skills now live in `adm hub`). Updated `docs/guide/core-concepts.md` and `docs/guide/modeling.md` accordingly.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.1` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.
- Removed the embedded `adm guide modeling bundle` sub-guide; `adm guide modeling evolution` §5 now retains the standalone four-bucket deconstruction principle for adopting external methodologies without referencing a hub or bundle format.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.1` → `0.3.2`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.

## [0.3.1] - 2026-12-28

### Users & Model Authors
- Added open-standard repository files (`LICENSE` MIT, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`) and package metadata in `Cargo.toml`.
- Added SHA-256-verified prebuilt installer scripts (`install.sh` for macOS/Linux and `install.ps1` for Windows) targeting GitHub Releases.
- Added two standalone example domain models in `examples/` (`trip-planner` and `service-ops`) covering `yaml`, `markdown`, `jsonl`, child `Entity`, `ref`, `Invariant`, `Policy`, `Specification`, `Method`, and `Service`.
- Synchronized official English documentation (`README.md`, `docs/index.md`, `docs/getting-started.md`, `docs/guide/`, and `docs/spec/`) to `v0.3`, added *Model Bundle* to Core Concepts and the Modeling Guide, and added copy-paste coding agent setup recipes (including Claude Code `SessionStart` hook).

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.3` models (`adm guide upgrade --from 0.3.0` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.3.0` → `0.3.1`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.3`)
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.

## [0.3.0] - 2026-12-28

### Users & Model Authors
- Grouped top-level `adm --help` into four clear sections (*Model & Guidance*, *Instances & Activities*, *Verification & Impact*, *Data & Host Integration*), aligned `adm brief` help text to mention awareness, and added consistent `--json` option descriptions across commands.
- Removed `--root <PATH>` from subcommand `--help` on rootless commands (`init`, `guide`, `prompt`, `serve`) so `--help` matches runtime validation, while preserving both `adm --root <PATH> <CMD>` and `adm <CMD> --root <PATH>` on all 11 model-targeting commands (and rejecting duplicate `--root`).
- **Breaking (pre-1.0 CLI surface)**: Split `adm ir --instance-schema <ENTITY>` into a dedicated `adm schema <ENTITY> [--json]` command so `adm ir` always prints `IrReport` and `adm schema` always prints the Entity's Draft 2020-12 JSON Schema.
- **Breaking (pre-1.0 CLI surface)**: Made `<TARGET>` required on `adm model <TARGET>` (exit `2` with a `for the model map, run adm brief` hint when omitted) instead of returning `kind: "none"`.
- Structured `adm guide` with `modeling [PART]` and `upgrade [--from <SEMVER>]` subcommands so `--from` only appears on `adm guide upgrade --help` while preserving all existing invocations and `not-found` behavior for unknown topics.
- Added the sixth on-demand modeling sub-guide `adm guide modeling bundle` covering the Model Bundle standard (self-contained English-default `adm` model root, separate `bundle.yaml` manifest, `adapters/`, and the three-way companion data split across `external`, durable `adm_instances/`, and `examples/`), the four-stage authoring workflow, the five-stage adoption workflow, and semantic upstream update syncing.
- Updated `adm guide modeling` and `adm guide modeling evolution` §5 to route bundle authoring, adoption, and external methodology vetting directly to `adm guide modeling bundle`.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.2` models (`adm guide upgrade --from 0.2.1` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.
- Updated `adm guide modeling scripts` to reference `adm schema <Entity>` instead of `adm ir --instance-schema <Entity>`.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.2.1` → `0.3.0`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: `0.2` → `0.3`
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **`adm serve`**:
  - **Breaking (`0.3`)**: Split `ir({ root, instance_schema })` into a dedicated `schema({ root, entity })` method (added `"schema"` to `initialize.methods` for 14 command methods total; `ir` now accepts `{ root }` only and always returns `IrReport`).
  - **Breaking (`0.3`)**: Made `target` required (non-empty string) on `model` (missing or empty `target` now returns `-32602` `invalid-argument`).
- **JSON Schemas (`schemas/*.json`)**:
  - **Breaking (`0.3`)**: Removed the `"none"` variant from `ModelKind` in `schemas/model.json`.

## [0.2.1] - 2026-12-27

### Users & Model Authors
- Added `· run adm model <Entity>` next-step hints (naming the Entity directly when a single Entity is searched, or `<Entity>` across multiple Entities) to `adm search` schema-mismatch errors (unknown field paths on `--where`, `--values`, `--in`, `--show`, and unknown `choice` options on `--where`) so agents inspect declarations instead of guessing fields or falling back to raw filesystem scans.
- Replaced the legacy Korean `v0.1` concepts draft (`docs/concepts/`) and brief README with official English `v0.2.0` documentation (Part 1 — Informative Guides): rewritten `README.md`, documentation portal (`docs/index.md`), hands-on `docs/getting-started.md`, `docs/guide/core-concepts.md`, `docs/guide/modeling.md`, and `docs/guide/integration.md`.
- Added the Part 2 Normative Specification suite (`docs/spec/` — 7 RFC 2119 documents covering `index`, `language`, `storage-and-awareness`, `cli`, `protocol`, `diagnostics`, and `versioning`), aligned 1:1 with `v0.2.0` implementation, all 13 `schemas/*.json`, all 44 diagnostic codes, and `tests/conformance/`.

### Agents & Model Upgrades
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.2` models (`adm guide upgrade --from 0.2.0` reports `no model-affecting transitions`).
- **Track 2 (Meaning-changing)**: None.

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.2.0` → `0.2.1`
  - `ir_version`: unchanged (`0.2.0`)
  - `protocol_version`: unchanged (`0.2`)
  - SQLite index `FORMAT_VERSION`: unchanged (`10`)
- **JSON Schemas (`schemas/*.json`)**: Unchanged.

## [0.2.0] - 2026-12-27

### Users & Model Authors
- Removed `AGENTS.md` marker-block management and revision tracking from `adm` core so the engine stays provider-neutral and never modifies project instruction files.
- Simplified `adm init [dir] [--json]` into a pure model-root initializer that creates only an empty `.adm/model.adm` when missing and leaves existing files untouched.
- Added `adm prompt [--json]` to print the embedded base agent working prompt (`rules.md`) without requiring a model root.
- Removed `rules` from `adm guide` (keeping on-demand `modeling` and `upgrade` guides only) and removed `--with-rules` from `adm brief`.
- Added `adm guide [topic] [part] [--from <version>] --json` to query embedded guides and filter model-affecting upgrade transitions by baseline SemVer version.
- Corrected `adm guide modeling syntax` to reflect `adm init` as a way to establish a model root.
- **Breaking (`0.2`)**: Removed `upstream`, top-level `use`, entity-level `use <Policy>`, cross-model `ref <alias>.<Entity>`, `## Upstream` brief sections, and top-level shared `policy` declarations. `Policy` now has two scopes only (`model` block for model-wide policies and `entity` block for single-Entity policies), and instance addresses are strictly `<Entity>/<id>`.
- Added one-pass layer-1 transition diagnostics (`error` level, all pointing at `adm guide upgrade`): `removed-upstream`, `removed-use`, `removed-shared-policy`, and `removed-cross-model-ref`, replacing the 8 removed upstream/shared-policy codes (`upstream-invalid`, `upstream-unavailable`, `use-target-unknown`, `use-block-invalid`, `ref-target-not-used`, `ref-unchecked`, `policy-unknown`, `policy-unused`).
- Unified `adm model <Entity>.<member>` (child `Entity`, nested field, `choice` option, `Policy`, `Spec`, `method`, `op`) to return a `Redirect` pointing to the owning root `Entity` instead of an error.
- Added global `--root <PATH>` to every model-targeting CLI command (precedence `--root` > `ADM_ROOT` > `cwd` upward search, `anchor: "explicit"`, symmetric with `adm serve`'s `root`; rejected with `invalid-argument` on `prompt`, `guide`, `init`, and `serve`).
- Added model-root `.admaware` awareness lists (`<model-path> <Entity | Entity/id>`, blank/`#` lines, quoted paths with spaces, relative/absolute/`~` resolution) and the `## Awareness` section in `adm brief` (showing a 2-line `→ none` hint when empty, source-model grouping with `adm --root <path> model/read` hints when present, never exposing source `Model Policies` or `policies`/`methods`, and degrading gracefully on unreadable targets/models).
- Added warning-only `.admaware` diagnostics in full `adm check` (exit code `0`, excluded from single-instance `adm check <Entity>/<id>`): `awareness-syntax`, `awareness-model-invalid`, `awareness-target-invalid`, and `awareness-duplicate`.
- **Breaking (`0.2`)**: Unified `where` (`adm search --where` and `spec where`) on a container-existence premise across all nested structures (`group`, `choice` branches, `many` structs, and child `Entity`): if an enclosing container is absent or a different `choice` branch is selected, sub-path conditions evaluate to `false` (including `absent` and `!=`), while open-slot `!=` still includes empty values and `many` scalar `!=` stays `¬∃`.
- Fixed `date many !=` with mixed/incomparable offsets to remain unmatched and increment `skipped` instead of false-matching (unless another element is definitely equal).
- **Breaking (`0.2`)**: Renamed `adm search --field` to `--in` (and rejected `--in` without `--pattern` with `invalid-argument`).
- Added repeatable `adm search --show <path>` scalar/`id`/`<Child>.id` projection (mutually exclusive with `--count` and `--values`, omitted for Entities that do not declare the path, collapsing newlines and truncating >120 chars with `…` in text while keeping full typed JSON values).
- Added `id` and `<Child>.id` support (`=` and `!=` only) to `--where` and `spec where`, operator-spacing hints for missing spaces around `--where` operators, a `Note::PatternEscapedOr` hint when `--pattern` contains `\|` and returns 0 matches, and hidden CLI `-i` acceptance (conflicting with `--case-sensitive`).
- Scoped `reserved-key` for `id` strictly to direct fields of root/child `Entity` blocks and child `Entity` names (preventing `adm export` from clobbering the instance `id`), while allowing `id` inside `group` and `choice` sub-fields.
- Fixed data-loss defects across markdown, symlinks, `jsonl`, numbers, `many` `group`, and `adm import`:
  - Markdown `##` headings containing inline markup, escapes, or entities (`## **a** 단, 환불 불가`, `## **a**`, Setext escapes) and link reference definitions before the first `##` section now report `markdown-structure` errors instead of silently dropping text.
  - Symbolic links at custom `repository` `path` locations (including `adm_instances/`, symlinked ancestors, `jsonl` files, `yaml`/`markdown` folders, and single card files) now fail `adm check` (`undeclared-entry`), block `adm export` (`export-blocked`), are never followed by `adm read`/`adm search`, and are never replaced by `adm import`.
  - Fixed UTF-8 BOM handling on the first line of `jsonl` files for `adm read`, single-instance `adm check`, and `adm import`.
  - Numbers that cannot round-trip without rounding (`9007199254740993`, `9007199254740993.0`, `9007199254740992.5`, `1e-400`, etc.) and `many` `group` elements whose sub-fields are all empty now report `type-mismatch` errors instead of silently changing or disappearing.
  - Hardened `adm import`: preserves existing `jsonl` file permissions (e.g. `0600`) using `0700` staging directories, rolls back partially placed files on commit error, detects concurrent `jsonl` appends/creations without overwriting, serializes concurrent imports per model, and detects leftover `.adm/import-*` directories from interrupted runs (warning `stale-import` on `adm check`, exit 2 error blocking `adm import` until inspected and removed).
- Unified unverified/skipped reporting across all read and validation commands:
  - Added common `Note` variants (`UnreadablePlaces`, `InvalidValues`, `IncomparableDates`, and `ExternalOutgoingNotListed`), added `notes` to `adm brief`, and unified `adm search`'s former `not_indexed` and `skipped` outputs into `notes`.
  - Unreadable folders, symlinked places/files, unparsed cards, and unreadable `jsonl` lines now surface `Note::UnreadablePlaces` across `brief`, `model`, `search`, `impact`, and single-instance `check`, block `adm export` with `export-blocked`, prevent `adm read`/`adm check <Entity>/<id>` from claiming `not-found`, and suppress false `ref-missing` errors (using `RefStatus::Unreadable` in single `check` and `parse-error` in `adm import`).
  - Instances with invalid field values (e.g. `type-mismatch`, `ref-invalid`, invalid `group`/`choice`/`many` elements, duplicate/misplaced markdown sections) no longer false-match `--where` `absent`/`!=` or get dropped by index candidate narrowing; they stay unmatched and report `Note::InvalidValues` across `search` (`--where`, `--values`, `--pattern`, `--ref-to`, `--related-to`), `impact`, and single-instance `check` incoming refs, while valid matches on unrelated fields remain unaffected.
  - `adm search --related-to <Entity>/<id>` now reports `Note::ExternalOutgoingNotListed` when an unfiltered search omits outgoing references to `external` Entities (leaving `ExternalOutgoingUnknown` for when the `--related-to` target itself is `external`).
  - Aligned single-instance `adm check <Entity>/<id>` with full `adm check`: honors `--check-external` (1-hop), reports `jsonl` duplicate `id` errors (also reflected in `adm read`'s problem count), and checks local file `ref`s returned inside `op get` payloads on both full and single `--check-external` without recursively following external-to-external references.
- Switched `adm impact` declaration and prose-candidate scanning from raw text heuristics to the parsed AST/IR:
  - Handles multi-space `ref` declarations, `where` values containing ` (` or trailing `{`, fields named `use`/`upstream`, full dotted child-Entity `where` paths (`Day.Stop exists`), `ref`-typed instance addresses in `where` values (without misclassifying `id`/`<Child>.id` or `text` conditions), and prose slots starting with `(` while preventing cross-Entity `body`/`where` false positives and deduplicating normalized `SKILL.md` paths.
  - Stopped reporting false `0 instances` lists for `external` Entities, child Entities, fields, and `choice` options—reporting `Note::ExternalNotSearched` (and `Note::ExternalIncomingNotIndexed` on root `Entity` targets referenced by `external` Entities) instead—while surfacing `Note::UnreadablePlaces` for unparsed instances across all targets.
  - Fixed multiline field values in `adm impact` text list output (`AddressLine::detail`) to fold line breaks onto one line and truncate >120 chars with `…` (keeping full raw values in JSON).
- Hardened core validation, rendering, execution, and index performance:
  - Added `ref` field `where` value validation (must be a valid `<Entity>/<id>` address targeting one of the field's declared target Entities) for both `spec where` (`where-invalid`) and `adm search --where` (`invalid-argument`).
  - Fixed `adm read <Entity>/<id> <inside>` to accept odd-segment nested child-kind paths (such as `Day/day-1/Stop`) for both built-in and `external` Entities, so every `next: adm read … --offset …` pagination hint succeeds.
  - Fixed `jsonc` rendering of `jsonl`/`external` instances so string values containing ` // →` are never corrupted by collapsed-child comment comma insertion.
  - Added a captured `stderr` cap (1 MiB, UTF-8 boundary-safe truncation notice, bounded drain per poll tick so continuous `stderr` cannot starve `stdout` or bypass timeouts) for captured `run`/`op get` executions.
  - Eliminated O(N²) FTS5 delete scans during incremental `jsonl` reindexing (aligning `fts.rowid` with `instances.rowid`, adding `field_values_path`, and switching bulk `yaml` edits to a single-pass rebuild) and made `.adm` parser column tracking O(1) on long single-line declarations.
  - Cleaned removed internal `docs/spec` references from Rust comments, CLI `--help` (`adm run --help`), and generated `schemas/*.json` descriptions.

### Agents & Model Upgrades
- Separated static session-start base rules (`adm prompt`) from dynamic model maps (`adm brief`) and on-demand reference guides (`adm guide modeling` / `adm guide upgrade`), preventing agents from re-opening base rules mid-session. Provider-specific session entry (`AGENTS.md` / `SessionStart` hooks) moves to official provider plugins and dedicated hosts.
- `adm guide upgrade --from <version>` now filters and renders model-affecting transitions from a single structured source of truth (`UPGRADE_MILESTONES`), reporting `no model-affecting transitions` when a version range has no model impact.
- **Track 2 (Meaning-changing, `0.2.0` milestone in `adm guide upgrade`)**: Models using `upstream`, `use`, top-level shared `policy`, or cross-model `ref` now fail `adm check` with explicit `removed-*` transition diagnostics (`removed-upstream`, `removed-use`, `removed-shared-policy`, `removed-cross-model-ref`); existing `spec where` conditions on nested optional `group`, `choice` branches, `many` structs, or child `Entity` paths using `absent` or `!=` now require the enclosing container/branch to exist; `adm search --field` / `adm serve` `search.field` moved to `--in` / `in`; `ref` `where` values validate `<Entity>/<id>` and target Entity (`where-invalid`); and child `Entity` names named `id` fail with `reserved-key`. Run `adm guide upgrade --from 0.1.0` and follow `adm guide modeling revision` (or `adm guide modeling evolution` when rethinking boundaries).
- Agents can now read other models symmetrically via `adm --root <path>` and keep read-only cross-model visibility in `.admaware`, surfaced under `## Awareness` in `adm brief` without pulling in the source model's policies or methods.
- Models that previously declared a child `Entity` named `id` now fail layer-1 declaration checks with `reserved-key`, while `group` and `choice` sub-fields named `id` are now valid. Leftover `.adm/import-*` folders now surface as `stale-import` warnings on `adm check` and block `adm import` until cleaned up.
- Agents can now rely on uniform `→ ...` `Note` lines across `brief`, `model`, `search`, `impact`, and single `check` whenever unreadable places, invalid field values, mixed date offsets, or unlisted external outgoing refs make a result incomplete, instead of mistaking broken/unreadable data for 0 matches or `incoming → none`.
- Rewrote the embedded base prompt (`adm prompt` / `rules.md`) and all modeling guides (`modeling.md`, `modeling/evolution.md`, `modeling/judgment.md`, `modeling/syntax.md`, `modeling/scripts.md`) for `v0.2.0` as a cohesive 5-part architecture, and added `adm guide modeling revision` (`modeling/revision.md`, mirrored in `adm serve`'s `guide` method):
  - Centers modeling and reviews on **Work Closure** (4 diagnostic questions, 3 faces of unclosed work, and bold-on-backbone / strict-on-detail-slots discipline), adds tiered mid-work evolution signals and conscious user-agreed `id` rename boundaries to `rules.md`, strengthens detail-slot self-pruning with one-line behavior-delta justification in `judgment.md`, and separates retroactive meaning revision, `Expand → Reconstruct Meaning → Contract`, honest legacy-record handling, and lossless built-in media switches into `modeling/revision.md`.
  - Aligns all guides with the `v0.2.0` surface (`.admaware` / `## Awareness` / `--root`, 2-tier `Policy`, intra-model `ref`, `where` container-existence premise, `adm search --in`/`--show`, scoped `id` reserved key, common unverified `Note`s, 1 MiB captured `stderr` cap, and all 44 diagnostic codes).

### Hosts & Providers (Machine Contract)
- **Versions**:
  - `adm_version`: `0.1.0` → `0.2.0`
  - `ir_version`: `0.1.0` → `0.2.0`
  - `protocol_version`: `0.1` → `0.2`
  - SQLite index `FORMAT_VERSION`: `7` → `10` (dropped `refs.to_upstream` in `8`; added `unreadable_places` and `invalid_values` tables in `9`; aligned `fts.rowid` with `instances.rowid` and added `field_values_path` index in `10`; existing `.adm/index.db` caches rebuild automatically).
- **`adm serve`**:
  - **Breaking (`0.2`)**: Removed the `"watch": false` field from `initialize` responses and removed the special `watch`/`unwatch` error branch (they now return the standard `-32601` `method not found: <method>` error, keeping `adm serve` a pure stateless request/response protocol).
  - Reject unknown parameter keys on every `adm serve` method with `-32602` (`invalid-argument`), preventing typos such as `dryRun` on `import` or removed params like `with_rules`/`field` from silently running with defaults.
  - Added `prompt` (no `root` required, 1:1 with `adm prompt --json`) and `init` (`{ root }`, 1:1 with `adm init --json`) to `initialize.methods`.
  - Added `guide` (no `root` required, 1:1 with `adm guide --json`) to `initialize.methods`. Calling `guide({ topic: "upgrade", from })` returns structured `upgrade` metadata (`impact`: `none` | `meaning_preserving` | `meaning_changing`, `milestones[]` with `version`, `track`, `summary`, `diagnostic_codes`) alongside the guide text, and rejects invalid SemVer or downgrade ranges with `-32602` (`invalid-argument`).
  - Removed `with_rules` from `brief` params. Hosts and plugins injecting session context should call `prompt` and `brief` separately.
  - Rejected empty `root: ""` with `-32602` (`invalid-argument`) on `init` and model-targeting methods, matching CLI `--root ""`.
  - Renamed `search` param `field` to `in` (requiring `pattern`) and added repeatable `show` (string or string array, mutually exclusive with `count`/`values`).
- **JSON Schemas (`schemas/*.json`)**:
  - **Breaking (`0.2`)**: Removed `not_indexed` and `skipped` fields from `schemas/search.json` (`SearchReport`), added `notes` to `schemas/brief.json` (`BriefReport`), added `unreadable` to `RefStatus` in `schemas/check.json`, and added `unreadable_places`, `invalid_values`, `incomparable_dates`, and `external_outgoing_not_listed` variants to shared `Note` (`brief.json`, `check.json`, `impact.json`, `import.json`, `model.json`, `search.json`).
  - Added optional `shown` (`Shown[]` with `{ path, value }`) to `Hit` in `schemas/search.json`, and added `pattern_escaped_or` to shared `Note` (`check.json`, `impact.json`, `import.json`, `model.json`, `search.json`).
  - Removed `agents_block`, `rules`, and `AgentsBlock` from `schemas/brief.json` (`BriefReport`).
  - Added `awareness` (`AwarenessModel[]` / `AwarenessTarget` / `AwarenessTargetKind`), optional `awareness_warnings` (omitted when `0`), and optional `awareness_error` to `schemas/brief.json` (`BriefReport`).
  - Added `schemas/prompt.json` (`PromptReport`), `schemas/init.json` (`InitReport`, `InitStatus`), and `schemas/guide.json` (`GuideReport`, `UpgradeInfo`, `UpgradeMilestone`, `UpgradeImpact`, `UpgradeTrack`).
  - Removed upstream and shared-policy structures across `ir.json` (`IrModel.upstreams`, `Element::Policy/Use`, `PolicyScope::Shared`, `Policy.applied_to`, `Entity.uses/applied_policies`, `IrReport.upstream_problems`), `brief.json` (`BriefReport.upstreams`, `BriefUpstream`, `MapNote`, `MapKind::UseEntity/UseService`, `MapItem.upstream/note`), `model.json` (`ModelKind::Upstream`, `Latent*`, `AppliedPolicy`, `DeclFrom`, `RunsIn`, `OutRef.resolved`, `PolicyReach` upstream/shared variants, and upstream-only fields; added `ModelReport.run`), `check.json` (`RefStatus::Unavailable/Unchecked`, `RefLine.reason`), `impact.json` (`ImpactKind::Upstream*`, `ListKind::UpstreamRefs`), and shared `Note` (`UpstreamSkipped`, `UpstreamUnreadable`, `DownstreamUnknown`, and `IndexUnavailable.alias`).
  - Fixed `adm ir --instance-schema`: stopped escaping `-` in `ref` target regex patterns (ensuring JavaScript `u`-mode / ECMA-262 compatibility) and allowed arbitrary JSON objects (`type: "object"` without `additionalProperties: false`) for fieldless `external` Entities whose `op get` output passes through as-is.
  - Cleaned removed internal `spec/*` citations from generated `schemas/*.json` descriptions.

## [0.1.0] - 2026-12-23

### Users & Model Authors
- Added `adm guide upgrade`, an embedded guide for upgrading existing models cleanly without automatic semantic rewrites.
- Added `deprecated-*` warning infrastructure: `adm check` and `adm brief` now emit a minimal upgrade signpost (`→ ... · run adm guide upgrade`) only when deprecation warnings are present, without failing validation exit codes.
- Added GitHub Actions CI and tag-driven release workflows (`.github/workflows/ci.yml`, `.github/workflows/release.yml`) for cross-platform release archives, SHA-256 checksums, and tagged JSON Schema bundles.

### Agents & Model Upgrades
- `AGENTS_BLOCK_REVISION`: unchanged (`r1`).
- **Track 1 (Meaning-preserving)**: No edits required for existing `0.1` models. Ensure `adm init` (`r1`) and `adm check` (0 errors) are clean.
- **Track 2 (Meaning-changing)**: None.

### Hosts & Providers (Machine Contract)
- **Versions**: Aligned pre-1.0 machine contract versions to `0.x` before `1.0` freeze:
  - `adm_version`: `0.1.0`
  - `ir_version`: `1.0.0` → `0.1.0`
  - `protocol_version`: `1.0` → `0.1`
- **JSON Schemas (`schemas/*.json`)**:
  - Added `deprecated_declarations` variant to `Note` (`check.json`, `model.json`, `search.json`, `impact.json`, `import.json`).
  - Added optional `deprecation_warnings` integer field to `BriefReport` (`brief.json`, omitted when `0`).
- **Conformance**: Updated `adm serve`, `adm ir`, and `adm guide` conformance fixtures and schema validation checks.
