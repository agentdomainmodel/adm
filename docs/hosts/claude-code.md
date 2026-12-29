# Using `adm` with Claude Code

This guide sets up `adm` in **Claude Code** using a deterministic `SessionStart` hook in `.claude/settings.json` and a thin, closed `CLAUDE.md` harness contract.

For the full rationale behind the three-layer split, pre-adoption safety gate, codebase boundaries, and open-work conventions, see the [Host & Workspace Adoption Guide](index.md).

---

## Adoption Prompt

Paste this into Claude Code inside your target workspace:

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace for Claude Code, following:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/claude-code.md
(and the shared adoption playbook at https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md).

Follow these guardrails strictly:
1. Safety first: Run `git status` before editing anything. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or non-destructive two-phase cutover before deleting originals).
2. Install & read built-in guides: Ensure `adm` is installed (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh` if missing), then run `adm prompt` and `adm guide modeling`.
3. Separate three layers:
   - Closed Domain World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules (strip "Claude" or IDE UI wording), and confirmed present state. In a software codebase, never duplicate code/git/CI-canonical facts—close only the semantic and operational layer around the code.
   - Session wiring (`.claude/settings.json`): configure a `SessionStart` command hook that runs `adm prompt` and `adm brief` when `.adm/model.adm` exists (omit `matcher` so startup, resume, and compaction all re-inject cleanly).
   - Closed Harness Contract (`CLAUDE.md`): keep it short and closed (not a prose memory log). Remove domain rules and facts moved into the model; keep only Claude-specific runtime limits (e.g., interactive `sudo`) and our agreed open-work protocol (where cross-session WIP, pending verifications, open decisions, and scratch folders live, git policy, and one-way dependency).
4. Propose before editing: Show me the proposed `.adm/model.adm` backbone, `CLAUDE.md` split, hook config, and open-work area for approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->

---

## 1. Automatic Session Injection (`.claude/settings.json`)

Claude Code executes `SessionStart` command hooks deterministically and injects their `stdout` directly into the session context.

Add this to `.claude/settings.json` (project-local, shareable via git) or `~/.claude/settings.json` (global across all workspaces):

```json
{
  "hooks": {
    "SessionStart": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "if [ -f .adm/model.adm ]; then adm prompt && printf '\\n' && adm brief; fi"
          }
        ]
      }
    ]
  }
}
```

- **Why `matcher` is omitted**: Leaving `matcher` unset (or `""`) lets the hook fire on initial startup, session resume, and after context compaction so `adm prompt` and `adm brief` stay fresh without manual reminders.
- **No static copy**: Reading `adm prompt` from the binary guarantees working rules stay aligned with your installed `adm` version.
- **Dedicated host note**: If you launch Claude Code inside a dedicated host that already injects `adm prompt` and `adm brief` (such as `agent-home`), do not add a duplicate `SessionStart` hook.

---

## 2. Keeping `CLAUDE.md` Closed and Thin

In an existing repository, `CLAUDE.md` often mixes domain rules, environment facts, prose notes, and tool quirks. During adoption, split it cleanly:

- **Move to `.adm/model.adm` and `adm_instances/`**: Standing domain policies (rewritten in agent-neutral terms—never *"Claude must not..."* or *"open the Terminal panel..."*), environment/device facts, known issues, and architectural decisions. **Delete the migrated copies from `CLAUDE.md`.**
- **Keep in `CLAUDE.md` (closed harness contract)**: Runtime-specific constraints (such as commands requiring an interactive user terminal for `sudo`), optional session routines, and the agreed open-work operating protocol.

Example minimal `CLAUDE.md` after adoption:

```markdown
# Workspace Harness

This workspace uses `adm` (`.adm/model.adm`). Session context (`adm prompt` and `adm brief`) is injected by `.claude/settings.json`; if missing, run both commands before acting.

## Runtime Constraints
- Never invoke interactive `sudo` or password prompts inside shell tool calls; give the user the exact command to run in their own terminal.

## Open Work (`work/`)
- Track cross-session in-progress work, pending verifications, open decisions, and temporary scratch folders under `work/` (use `work/README.md` for active/waiting items and `work/<topic>/` for multi-file efforts).
- Check `work/` when resuming ongoing work and delete or archive items once closed.
- Keep dependencies one-way: notes in `work/` may reference `Entity/id`, but closed `adm` records must never point back to `work/`.
```

*(In a software codebase where scratch work should stay local, replace `work/` with a `.gitignore`d folder such as `.work/` and note that choice explicitly.)*

---

## 3. Verification

Confirm the setup before closing the adoption session:

```sh
adm --version
adm check
if [ -f .adm/model.adm ]; then adm prompt && printf '\n' && adm brief; fi
```

Then start a fresh Claude Code session in the workspace and verify that the model brief is present without manually asking for it.
