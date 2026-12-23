# Changelog

All notable changes to `adm` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/), organized into three reader sections per release:

1. **Users & Model Authors** — CLI behavior, declaration language, validation, and user-facing changes.
2. **Agents & Model Upgrades** — `AGENTS.md` block revisions, `adm guide upgrade` milestones, and Track 1 (meaning-preserving) vs Track 2 (meaning-changing) guidance.
3. **Hosts & Providers (Machine Contract)** — `adm_version`, `ir_version`, `protocol_version`, JSON Schema (`schemas/*.json`) diffs, and `adm serve` contract changes.

---

## [Unreleased]

### Users & Model Authors
- Added `adm guide [topic] [part] [--from <version>] --json` to query embedded guides and filter model-affecting upgrade transitions by baseline SemVer version.

### Agents & Model Upgrades
- `adm guide upgrade --from <version>` now filters and renders model-affecting transitions from a single structured source of truth (`UPGRADE_MILESTONES`), reporting `no model-affecting transitions` when a version range has no model impact.

### Hosts & Providers (Machine Contract)
- **`adm serve`**: Added the `guide` method (no `root` required, 1:1 with `adm guide --json`) to `initialize.methods`. Calling `guide({ topic: "upgrade", from })` returns structured `upgrade` metadata (`impact`: `none` | `meaning_preserving` | `meaning_changing`, `milestones[]` with `version`, `track`, `summary`, `diagnostic_codes`) alongside the guide text, and rejects invalid SemVer or downgrade ranges with `-32602` (`invalid-argument`).
- **JSON Schemas (`schemas/*.json`)**: Added `schemas/guide.json` (`GuideReport`, `UpgradeInfo`, `UpgradeMilestone`, `UpgradeImpact`, `UpgradeTrack`).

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
