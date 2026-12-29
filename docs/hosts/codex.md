# Using `adm` with Codex

This guide sets up `adm` in **OpenAI Codex CLI** using a thin, closed `AGENTS.md` harness contract and an optional `.codex/hooks.json` `SessionStart` hook.

For the full rationale behind the three-layer split, pre-adoption safety gate, codebase boundaries, and open-work conventions, see the [Host & Workspace Adoption Guide](index.md).

---

## Adoption Prompt

Paste this into Codex inside your target workspace:

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace for Codex, following:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/codex.md
(and the shared adoption playbook at https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md).

Follow these guardrails strictly:
1. Safety first: Run `git status` before editing anything. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or non-destructive two-phase cutover before deleting originals).
2. Install & read built-in guides: Ensure `adm` is installed (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh` if missing), then run `adm prompt` and `adm guide modeling`.
3. Separate three layers:
   - Closed Domain World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules, and confirmed present state. In a software codebase, never duplicate code/git/CI-canonical facts—close only the semantic and operational layer around the code.
   - Closed Harness Contract (`AGENTS.md`): keep it short and closed (not a prose memory log). Remove domain rules and facts moved into the model; keep only a concise `adm prompt` + `adm brief` session-entry pointer, Codex runtime/sandbox notes, and our agreed open-work protocol (where cross-session WIP, pending verifications, open decisions, and scratch folders live, git policy, and one-way dependency).
   - Optional hook (`.codex/hooks.json`): offer to configure a `SessionStart` command hook for automatic injection, and remind me to trust/approve local hooks via `/hooks` in Codex.
4. Propose before editing: Show me the proposed `.adm/model.adm` backbone, `AGENTS.md` split, optional hook config, and open-work area for approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->

---

## 1. Closed Harness Contract (`AGENTS.md`)

Codex loads `AGENTS.md` hierarchically from the repository root to the current working directory. Keeping a short pointer in `AGENTS.md` ensures `adm` works reliably everywhere—including environments where local project hooks are not yet enabled or trusted.

Move domain rules and settled facts out of any existing `AGENTS.md` into `.adm/model.adm` and `adm_instances/`, leaving a thin closed harness contract:

```markdown
# Workspace Harness

This workspace is managed with `adm` (`.adm/model.adm`).
- At session start (and after context compaction), run `adm prompt` and `adm brief` if they were not already injected by a hook, and follow the working rules.
- Before creating or revising `.adm/model.adm`, read `adm guide modeling`.

## Open Work (`work/`)
- Track cross-session in-progress work, pending verifications, open decisions, and temporary scratch folders under `work/` (use `work/README.md` for active/waiting items and `work/<topic>/` for multi-file efforts).
- Check `work/` when resuming ongoing work and delete or archive items once closed.
- Keep dependencies one-way: notes in `work/` may reference `Entity/id`, but closed `adm` records must never point back to `work/`.
```

*(In a software codebase where scratch work should stay local, replace `work/` with a `.gitignore`d folder such as `.work/`.)*

---

## 2. Optional `SessionStart` Hook (`.codex/hooks.json`)

For deterministic session-start injection, add a `SessionStart` hook in `.codex/hooks.json` (project-local) or `~/.codex/hooks.json` (user-global):

```json
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "^(startup|resume)$",
        "hooks": [
          {
            "type": "command",
            "command": "if [ -f .adm/model.adm ]; then adm prompt && printf '\\n' && adm brief && printf '\\n'; fi"
          }
        ]
      }
    ]
  }
}
```

**Important Codex hook notes**:

- **Trust approval required**: For security, Codex loads local `.codex/hooks.json` hooks disabled until you explicitly review and trust them (for example via `/hooks` in an interactive session). Keeping the `AGENTS.md` pointer above guarantees fallback continuity even before hooks are approved.
- **Trailing newline**: The extra `printf '\n'` at the end ensures injected context separates cleanly from subsequent prompt text.
- **Dedicated host note**: If Codex runs inside a dedicated host that already injects `adm prompt` and `adm brief` (such as `agent-home`), do not add a duplicate `.codex/hooks.json` hook.

---

## 3. Verification

```sh
adm --version
adm check
adm brief
```

Start a new Codex session (and approve the hook via `/hooks` if you configured `.codex/hooks.json`) to confirm that `adm` rules and the model brief load cleanly.
