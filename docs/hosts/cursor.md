# Using `adm` with Cursor

This guide sets up `adm` in **Cursor** using an always-applied project rule (`.cursor/rules/adm.mdc`) or root `AGENTS.md` as the closed harness contract.

For the full rationale behind the three-layer separation, pre-adoption safety gate, codebase boundaries, and open-world protocol patterns, see the [Host & Workspace Adoption Guide](index.md).

---

## Adoption Prompt

Paste this into Cursor Agent inside your target workspace:

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace for Cursor, following:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/cursor.md
(and the shared adoption playbook at https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md).

Follow these guardrails strictly:
1. Safety first: Run `git status` before editing anything. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or non-destructive two-phase cutover before deleting originals).
2. Install & read built-in guides: Ensure `adm` is installed (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh` if missing, or `install.ps1` on Windows), then run `adm prompt` and `adm guide modeling`.
3. Separate Closed World, Open World, and Harness:
   - Closed World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules, and confirmed present state (including ongoing subjects tracked across sessions). In a software codebase, never duplicate facts already canonical in code, git, CI, or canonical product docs—close only the semantic and operational layer around them.
   - Open World: based on my existing workflow (issues/PRs + `.work/`, a lightweight local area, or existing notes), agree with me on where temporary flow/handoff scaffolding and exploration drafts live, their git/cleanup boundary, and one-way dependency (open → closed only).
   - Closed Harness Contract (`.cursor/rules/adm.mdc` with `alwaysApply: true`, or root `AGENTS.md`): keep it short and closed (not a prose memory log). Migrate domain rules and facts out of existing `.cursor/rules/*.mdc` or legacy `.cursorrules` into the model; keep only the `adm prompt` + `adm brief` session pointer, Cursor-specific IDE notes, and our agreed open-world protocol.
4. Propose before editing: Show me the proposed `.adm/model.adm` backbone, rule/harness file split, and open-world protocol for approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->

---

## 1. Always-Apply Harness Rule (`.cursor/rules/adm.mdc`)

Project rules in `.cursor/rules/*.mdc` with `alwaysApply: true` are Cursor's most reliable cross-panel mechanism (working consistently across both the Editor Agent panel and the Agents Window).

Create `.cursor/rules/adm.mdc` (choose an open-world pattern that fits your workspace—see [Host & Workspace Adoption Guide §5](index.md#5-designing-an-open-world-protocol-in-standalone-environments)):

```markdown
---
description: "Workspace harness contract for adm (Agent Domain Model)"
alwaysApply: true
---

This workspace uses `adm` (`.adm/model.adm`).
- At session start (and after context compaction), run `adm prompt` and `adm brief`, and follow the working rules.
- Before creating or revising `.adm/model.adm`, read `adm guide modeling`.

## Open World
- Flow & handoff: track active cross-session work and waiting items in GitHub Issues/PRs (or, in a tracker-free workspace, a lightweight local `work/` folder).
- Exploration & local scratch: place rough drafts and multi-file scratch in `.work/` (`.gitignore`d) and remove finished items once settled into the model or code.
- Keep dependencies one-way: open-world notes may cite `Entity/id`, but closed `adm` records must never point back to ephemeral open-world files.
```

- **Multi-tool repositories (`AGENTS.md`)**: Cursor also recognizes a plain Markdown `AGENTS.md` at the repository root (without YAML frontmatter). If you share the same workspace across Cursor, Codex, and Antigravity, you can keep this closed harness contract in `AGENTS.md` instead of duplicating it into `.cursor/rules/adm.mdc`.
- **Migrating legacy rules**: Legacy `.cursorrules` files are deprecated. Move domain rules and standing facts out of `.cursorrules` or existing `.cursor/rules/*.mdc` into `.adm/model.adm` and `adm_instances/`, keeping only code-glob editor rules or thin harness wiring in `.cursor/rules/`.

---

## 2. Optional `sessionStart` Hook (`.cursor/hooks.json`)

Cursor also provides `.cursor/hooks.json` (`version: 1`, `hooks.sessionStart`) where a script can emit `{"additional_context": "..."}` JSON on `stdout`.

However, `sessionStart` `additional_context` delivery can vary across Cursor UI surfaces (such as the standard Editor Agent panel vs. the standalone Agents Window). For reliable onboarding, keep `.cursor/rules/adm.mdc` (`alwaysApply: true`) or `AGENTS.md` as your primary entry point, and treat `.cursor/hooks.json` as an optional enhancement once verified in your Cursor version.

---

## 3. Verification

```sh
adm --version
adm check
adm brief
```

Open a new Cursor Agent session and confirm the agent runs `adm prompt` and `adm brief` before modifying model records or code.
