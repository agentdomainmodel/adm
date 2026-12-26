# Upgrading an `adm` Model

`adm` models carry domain meaning in natural language, so the engine never auto-rewrites `.adm/model.adm` or instances. The base working prompt (`adm prompt`) and on-demand guides (`adm guide`) travel with the installed `adm` binary; model and instance upgrades are led by the agent with the user.

---

## 1. Before You Edit

1. **Check the current state**: Run `adm brief` and `adm check` to surface mechanical upgrade signals—`removed-*` declaration errors, `deprecated-*` warnings, or new validation diagnostics (`reserved-key`, `where-invalid`, etc.).
2. **Read the matching transitions**: Run `adm guide upgrade --from <previous-version>` (or review the transition entries below and `CHANGELOG.md`) to see which changes between the model's previous baseline and the installed `adm` (`adm --version`) actually affect this model. Remember that semantic changes (such as `where` evaluation rules) do not always emit `adm check` diagnostics. If a release only improves the runtime prompt (`adm prompt`) or adds optional features you do not need, no model edit is required.

---

## 2. Two Tracks for Model Changes

Classify every applicable change before touching `.adm/model.adm` or instances:

| Track | Scope | How to Proceed |
|---|---|---|
| **Track 1: Meaning-preserving cleanup** | Syntax/deprecation cleanup or declaration refinement where existing instance meaning, boundaries, and classification stay unchanged | Check every affected declaration and instance. Proceed only when existing records keep the exact same meaning. **If any item requires a meaning change or has unclear domain intent, stop and hold the entire model edit** rather than leaving a half-migrated state; report the friction and options to the user. |
| **Track 2: Meaning-changing or structural revision** | Changed concept boundaries, removed constructs that require redesign, redefined evaluation semantics, or instance reclassification | Do not edit autonomously. Present the affected elements, domain questions, and options to the user first. Once domain intent is agreed, migrate step by step using `adm guide modeling revision` (and `adm guide modeling evolution` first if the model's backbone needs rethinking). |

---

## 3. Verification Checklist

1. **Blast radius**: Before renaming, splitting, or removing any declared element, run `adm impact <target>`. Remember that `adm` cannot see other independent models that list this model in `.admaware`, store its addresses as text values, or external scripts pointing at it.
2. **Validate all three layers**: Run `adm check` and confirm **0 errors** (and confirm any targeted `removed-*` or `deprecated-*` diagnostics are resolved).
3. **Sync surrounding model assets**: Update `.admaware`, `SKILL.md` files, `.adm/scripts/` scripts (e.g., CLI flag changes), and host-side views or metadata if declared names, flags, or paths changed.
4. **Report clearly**: Summarize what changed, whether existing instance interpretation changed, and the `adm check` result.

---

## 4. Model-Affecting Version Transitions

This section records only milestones that affect existing models (not routine bug fixes or non-breaking additions). For full release details and host contract diffs, see the release's `CHANGELOG.md`.

### `0.1.x` (Pre-1.0 Baseline)

- **Scope**: Initial `0.1` baseline (pre-1.0 `ir_version` `0.1.0` and `protocol_version` `0.1`; embedded base prompt via `adm prompt` and on-demand guides via `adm guide`).
- **Track 1 (meaning-preserving)**: Ensure `.adm/model.adm` passes `adm check` with 0 errors and no unresolved `deprecated-*` warnings.
- **Track 2 (meaning-changing)**: None for models already on `0.1`. Pre-1.0 minor releases (`0.2`, `0.3`, …) may refine core syntax or semantics before `1.0` freezes additive-only compatibility; follow each transition entry added below.
