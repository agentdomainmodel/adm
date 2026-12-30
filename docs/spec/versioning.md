# `adm` Versioning, Compatibility & Upgrade Specification

- **Document**: `docs/spec/versioning.md`
- **Target Baseline**: `adm v0.3`
- **Related Specs**: [Index](index.md) · [Protocol & Machine Contracts](protocol.md) · [Diagnostics](diagnostics.md) · [CLI Contract](cli.md)

This document specifies `adm`'s 3-axis versioning model, pre-1.0 vs. post-1.0 compatibility guarantees, the optional `edition` evolution path, and the machine-readable `adm guide upgrade` contract (Track 1 / Track 2).

---

## 1. Three Orthogonal Version Axes

`adm` separates compatibility across three independent version axes rather than coupling every contract change to a single version number:

| Axis | Format | Current (`v0.3`) Value | Source of Truth | Governs |
|---|---|---|---|---|
| `adm_version` | SemVer 2.0.0 (`MAJOR.MINOR.PATCH[-pre][+build]`) | `"0.3.x"` | Workspace `Cargo.toml` (`adm_core::VERSION`) | Engine release, CLI surface, embedded `prompt` and `guide` texts, `upgrade` milestones. |
| `ir_version` | SemVer 2.0.0 (`MAJOR.MINOR.PATCH`) | `"0.2.0"` | `crates/adm-core/src/model/ir.rs` (`IR_VERSION`) | Standard model Intermediate Representation (`adm ir`, `schemas/ir.json`). |
| `protocol_version` | `MAJOR.MINOR` | `"0.3"` | `crates/adm/src/serve.rs` (`PROTOCOL_VERSION`) | `adm serve` stdio JSON-RPC 2.0 framing, lifecycle, method signatures, and error codes. |

All three axes are exposed together in the `adm serve` `initialize` response:

```json
{
  "protocol_version": "0.3",
  "ir_version": "0.2.0",
  "adm_version": "0.3.5",
  "methods": ["brief", "model", "read", "search", "check", "impact", "export", "import", "run", "ir", "schema", "guide", "prompt", "init"]
}
```

In addition, the internal derived SQLite cache (stored outside the model root in the user cache directory) carries a private integer `FORMAT_VERSION` (`"11"` in `v0.3`). `FORMAT_VERSION` is NOT a public compatibility contract; bumping it triggers transparent automatic rebuilds of the cache.

---

## 2. Pre-1.0 (`0.x`) Policy and Simultaneous `1.0` Freeze

### 2.1 Pre-1.0 (`0.x`) Evolution
- Until `adm 1.0.0` is released, **`adm_version`, `ir_version`, and `protocol_version` MUST all remain `0.x`** to accurately communicate that core contracts are not yet frozen.
- During `0.x`:
  - Minor releases (`0.1` → `0.2`, `0.2` → `0.3`, ...) MAY introduce breaking changes to `.adm` syntax, evaluation semantics, IR/JSON schemas, or `adm serve` methods to eliminate asymmetries before `1.0`.
  - Every model-affecting breaking change MUST be accompanied by:
    1. Explicit Layer 1 diagnostics where mechanically detectable (e.g., `removed-*` in `0.2.0`),
    2. A structured milestone entry in `UPGRADE_MILESTONES` (`adm guide upgrade`), and
    3. A three-reader changelog entry in `CHANGELOG.md` (*Users & Model Authors*, *Agents & Model Upgrades*, *Hosts & Providers*).
  - Patch releases (`0.2.x`) MUST remain backward-compatible for declarations, IR, JSON schemas, and `adm serve`.

### 2.2 Simultaneous `1.0` Freeze and Post-1.0 Rules
When `adm 1.0.0` is released, `adm_version` (`1.0.0`), `ir_version` (`1.0.0`), and `protocol_version` (`1.0`) freeze simultaneously. From `1.0.0` onward:

1. **Declaration language (`.adm/model.adm`)**:
   - Minor releases (`1.x`) MUST be **strictly additive**: only new optional keywords, optional slots, or optional commands may be added. Every valid `1.0` model MUST remain valid with identical semantics across all `1.x` releases.
   - Removing or changing existing syntax MUST NOT occur without a prior deprecation grace period using `deprecated-*` warnings in `adm check` (`Note::DeprecatedDeclarations`).
2. **IR and CLI `--json` schemas (`ir_version`, `schemas/*.json`)**:
   - Within the same major version, existing property names, types, enum variants, and semantics MUST be preserved; only new optional fields or additive enum variants (documented in `CHANGELOG.md`) may be introduced.
   - Conforming consumers MUST ignore unknown JSON fields.
3. **Protocol (`protocol_version`)**:
   - Within the same major version, existing method signatures and error codes MUST remain compatible; new methods are advertised via `initialize.methods`.

---

## 3. Declaration Files and Optional `edition`

- `.adm/model.adm` MUST NOT require an engine version header line (such as `adm_version 0.2.0`). Binding declaration files to engine release versions creates churn on every patch/minor upgrade.
- In `1.0`, omitting any edition header selects Generation 1 (`1.0` semantics).
- If an unavoidable generational syntax or default-semantics change is ever required after `1.0`, it MUST be introduced via an **opt-in `edition` slot** inside the `model` block so that existing unannotated models continue to be interpreted under Generation 1 indefinitely.

---

## 4. Host & Provider Compatibility Rules

1. **Dedicated hosts** (such as multi-agent runtimes bundling `adm`) SHOULD pin and bundle a single `adm` binary aligned to one contract version rather than supporting multiple incompatible `adm` versions simultaneously, verifying `protocol_version` and `ir_version` on `initialize`.
2. **External plugins / CLI wrappers** SHOULD inspect `initialize` (or `adm --version` / JSON reports) at startup and verify compatibility against their minimum supported version range.
3. **No engine self-update**: `adm` core MUST NOT make network requests or perform self-updates.
4. **No engine auto-rewrite**: `adm` core MUST NOT automatically edit `.adm/model.adm` or instance files during upgrades, nor store host upgrade tracking (`last_adm_version`) inside model directories.
5. **Self-sufficient release surface**: Hosts and plugins SHOULD consume releases autonomously from [GitHub Releases](https://github.com/agentdomainmodel/adm/releases) using the four tag-pinned artifacts (`adm-vX.Y.Z-<target>.tar.gz`/`.zip`, `SHA256SUMS.txt`, `adm-vX.Y.Z-schemas.tar.gz`, and the three-reader release notes). See [Host & Provider Integration Guide §7](../guide/integration.md).

---

## 5. `adm guide upgrade` Contract

Because `.adm` models embed domain meaning in natural language, semantic upgrades are orchestrated by hosts/plugins and executed by agents with users, driven by one single source of truth (`UPGRADE_MILESTONES`) exposed identically via `adm guide upgrade [--from <SEMVER>] [--json]` and `adm serve` `guide({ topic: "upgrade", from })`.

### 5.1 Two Upgrade Tracks

| Track (`UpgradeTrack`) | JSON Value | Meaning | Required Orchestration Behavior |
|---|---|---|---|
| **Track 1: Meaning-preserving** | `"meaning_preserving"` | Syntax or deprecation cleanup where existing instance meaning, boundaries, and classification stay identical. | Host MAY narrow affected models using `diagnostic_codes` (when non-empty). An agent MAY apply cleanup autonomously after verification, but MUST halt the entire model edit and ask the user if any item shows semantic ambiguity. |
| **Track 2: Meaning-changing** | `"meaning_changing"` | Concept boundary changes, removed constructs requiring redesign, altered `where`/evaluation semantics, or instance reclassification. | MUST NOT be auto-edited. Host/agent MUST present affected elements and options to the user, obtain domain agreement, and migrate step by step via `adm guide modeling revision` (and `evolution` if boundaries change). |

### 5.2 Range Filtering and Strict SemVer 2.0.0 Semantics

When `from` (`--from <SEMVER>`) is provided on `guide upgrade`:
1. `from` MUST parse as strict SemVer 2.0.0 (`MAJOR.MINOR.PATCH[-prerelease][+build]`, no leading `v`, no leading zeros on numeric identifiers). Invalid SemVer MUST fail with `invalid-argument` (CLI exit `2`, JSON-RPC `-32602`).
2. **Downgrades rejected**: If `from > current_adm_version` (using SemVer 2.0.0 precedence, ignoring `+build`), the call MUST fail with `invalid-argument`.
3. **Pre-release ceiling**: Let `ceiling = (current.major, current.minor, current.patch)` with no pre-release suffix. A recorded milestone with version `mv` is included iff:
   - `mv <= ceiling`, AND
   - if `from` is provided: `mv > from` AND `from != current_adm_version`.
   *(This guarantees a pre-release build like `0.2.0-rc.1` surfaces `0.2.0` milestones when queried with `--from 0.1.0`, while reporting `impact: "none"` when `--from 0.2.0-rc.1` matches the running build.)*
4. **Omitted `from`**: Returns all recorded milestones with `mv <= ceiling`.

### 5.3 Structured `UpgradeInfo` Payload (`schemas/guide.json`)

For `topic == "upgrade"` (and `part == null`), `GuideReport::Guide` includes an `upgrade` object:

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

Normative interpretation of `UpgradeInfo`:
- **`impact`**: Highest severity across `milestones` (`"none"` < `"meaning_preserving"` < `"meaning_changing"`). When `milestones` is empty, `impact` MUST be `"none"`, and hosts SHOULD advance `last_adm_version` silently without interrupting users or agents.
- **`diagnostic_codes`**: Lists `adm check` diagnostic codes (validated against `codes::ALL` or `deprecated-*`) that mechanically detect affected models. An **empty** `diagnostic_codes` array (or a milestone whose text notes semantic changes not caught by `adm check`, such as `0.2.0`'s container-existence `where` semantics) means `adm check` alone is NOT sufficient to prove a model unaffected.
- **Single-source rendering**: In text mode (`adm guide upgrade [--from <ver>]`), the rendered transition entries MUST be generated directly from the same `UPGRADE_MILESTONES` entries returned in `upgrade.milestones` so machine signals and agent prose never diverge.
