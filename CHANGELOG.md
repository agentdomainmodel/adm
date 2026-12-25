# Changelog

All notable changes to `adm` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/), organized into three reader sections per release:

1. **Users & Model Authors** — CLI behavior, declaration language, validation, and user-facing changes.
2. **Agents & Model Upgrades** — embedded prompt (`adm prompt`) and guide updates, `adm guide upgrade` milestones, and Track 1 (meaning-preserving) vs Track 2 (meaning-changing) guidance.
3. **Hosts & Providers (Machine Contract)** — `adm_version`, `ir_version`, `protocol_version`, JSON Schema (`schemas/*.json`) diffs, and `adm serve` contract changes.

---

## [Unreleased]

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

### Agents & Model Upgrades
- Separated static session-start base rules (`adm prompt`) from dynamic model maps (`adm brief`) and on-demand reference guides (`adm guide modeling` / `adm guide upgrade`), preventing agents from re-opening base rules mid-session.
- Existing `0.1` `.adm/model.adm` declarations and instances require no edits (Track 1 / Track 2 model impact: none). Provider-specific session entry (`AGENTS.md` / `SessionStart` hooks) moves to official provider plugins and dedicated hosts.
- `adm guide upgrade --from <version>` now filters and renders model-affecting transitions from a single structured source of truth (`UPGRADE_MILESTONES`), reporting `no model-affecting transitions` when a version range has no model impact.
- **Track 2 (Meaning-changing, in progress for `0.2.0`)**: Models using `upstream`, `use`, top-level shared `policy`, or cross-model `ref` now fail `adm check` with explicit `removed-*` transition diagnostics directing agents to `adm guide upgrade` (full `0.2.0` Track 2 milestone and guide text land in Slice 8).
- Agents can now read other models symmetrically via `adm --root <path>` and keep read-only cross-model visibility in `.admaware`, surfaced under `## Awareness` in `adm brief` without pulling in the source model's policies or methods.
- **Track 2 (Meaning-changing, in progress for `0.2.0`)**: Existing `spec where` conditions on sub-paths of optional `group` or `choice` branches using `absent` or `!=` now require the enclosing container/branch to exist, and CLI/host callers using `--field` must switch to `--in` (covered in Slice 8's `0.2.0` upgrade milestone and guide).

### Hosts & Providers (Machine Contract)
- **Versions (`0.2` development cycle)**:
  - `ir_version`: `0.1.0` → `0.2.0`
  - `protocol_version`: `0.1` → `0.2`
  - SQLite index `FORMAT_VERSION`: `7` → `8` (dropped `refs.to_upstream`; existing `.adm/index.db` caches rebuild automatically).
- **`adm serve`**:
  - Added `prompt` (no `root` required, 1:1 with `adm prompt --json`) and `init` (`{ root }`, 1:1 with `adm init --json`) to `initialize.methods`.
  - Added `guide` (no `root` required, 1:1 with `adm guide --json`) to `initialize.methods`. Calling `guide({ topic: "upgrade", from })` returns structured `upgrade` metadata (`impact`: `none` | `meaning_preserving` | `meaning_changing`, `milestones[]` with `version`, `track`, `summary`, `diagnostic_codes`) alongside the guide text, and rejects invalid SemVer or downgrade ranges with `-32602` (`invalid-argument`).
  - Removed `with_rules` from `brief` params. Hosts and plugins injecting session context should call `prompt` and `brief` separately.
  - Rejected empty `root: ""` with `-32602` (`invalid-argument`) on `init` and model-targeting methods, matching CLI `--root ""`.
  - Renamed `search` param `field` to `in` (requiring `pattern`) and added repeatable `show` (string or string array, mutually exclusive with `count`/`values`).
- **JSON Schemas (`schemas/*.json`)**:
  - Added optional `shown` (`Shown[]` with `{ path, value }`) to `Hit` in `schemas/search.json`, and added `pattern_escaped_or` to shared `Note` (`check.json`, `impact.json`, `import.json`, `model.json`, `search.json`).
  - Removed `agents_block`, `rules`, and `AgentsBlock` from `schemas/brief.json` (`BriefReport`).
  - Added `awareness` (`AwarenessModel[]` / `AwarenessTarget` / `AwarenessTargetKind`), optional `awareness_warnings` (omitted when `0`), and optional `awareness_error` to `schemas/brief.json` (`BriefReport`).
  - Added `schemas/prompt.json` (`PromptReport`), `schemas/init.json` (`InitReport`, `InitStatus`), and `schemas/guide.json` (`GuideReport`, `UpgradeInfo`, `UpgradeMilestone`, `UpgradeImpact`, `UpgradeTrack`).
  - Removed upstream and shared-policy structures across `ir.json` (`IrModel.upstreams`, `Element::Policy/Use`, `PolicyScope::Shared`, `Policy.applied_to`, `Entity.uses/applied_policies`, `IrReport.upstream_problems`), `brief.json` (`BriefReport.upstreams`, `BriefUpstream`, `MapNote`, `MapKind::UseEntity/UseService`, `MapItem.upstream/note`), `model.json` (`ModelKind::Upstream`, `Latent*`, `AppliedPolicy`, `DeclFrom`, `RunsIn`, `OutRef.resolved`, `PolicyReach` upstream/shared variants, and upstream-only fields; added `ModelReport.run`), `check.json` (`RefStatus::Unavailable/Unchecked`, `RefLine.reason`), `impact.json` (`ImpactKind::Upstream*`, `ListKind::UpstreamRefs`), and shared `Note` (`UpstreamSkipped`, `UpstreamUnreadable`, `DownstreamUnknown`, and `IndexUnavailable.alias`).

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
