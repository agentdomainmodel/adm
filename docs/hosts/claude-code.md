# Using `adm` with Claude Code

This guide connects **`adm`** to **Claude Code** using the **official `adm` plugin** (`agentdomainmodel/plugin`) for automatic `SessionStart` injection and workspace adoption, paired with a thin, closed `CLAUDE.md` harness contract.

For the full rationale behind the three-layer separation, pre-adoption safety gate, codebase boundaries, and open-world protocol patterns, see the [Host & Workspace Adoption Guide](index.md).

---

## 1. Recommended Path: Official `adm` Plugin

The official `adm` plugin ([`agentdomainmodel/plugin`](https://github.com/agentdomainmodel/plugin)) bundles two thin components with zero duplicated core rules:

- **Automatic `SessionStart` hook**: Whenever you open, resume, or compact a session inside a workspace containing `.adm/model.adm` (including subdirectories), it runs your local `adm` binary to inject `adm prompt` and `adm brief`. Non-`adm` workspaces stay silent with zero context cost.
- **`adopt-adm` skill**: Guides Claude Code through the safety gate, live `adm prompt` / `adm guide modeling` reading, three-layer workspace diagnosis (plus codebase coexistence boundaries), `CLAUDE.md` restructuring, and open-world protocol alignment.

### Install

1. Install the `adm` CLI (`v0.3+`) if not already installed:

```sh
curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh
```

2. Install the official `adm` plugin in Claude Code (`2.1.275+`):

```text
/plugin install adm --marketplace agentdomainmodel/plugin
```

Or via the CLI:

```sh
claude plugin marketplace add agentdomainmodel/plugin
claude plugin install adm@adm
```

3. Inside your target workspace, ask Claude Code to adopt `adm` (or run `/adm:adopt-adm`).

> **Avoid duplicate hooks**: Because the official plugin already injects `adm prompt` and `adm brief` on `SessionStart`, you do not need to add a separate `.claude/settings.json` hook unless you want repo-level wiring for collaborators who do not use the plugin.

---

## 2. Keeping `CLAUDE.md` Closed and Thin

In an existing repository, `CLAUDE.md` often mixes domain rules, environment facts, prose notes, and tool quirks. During adoption, split it cleanly:

- **Move to `.adm/model.adm` and `adm_instances/`**: Standing domain policies (rewritten in agent-neutral terms—never *"Claude must not..."* or *"open the Terminal panel..."*), environment/device facts, known issues, and architectural decisions. **Delete the migrated copies from `CLAUDE.md`.**
- **Keep in `CLAUDE.md` (closed harness contract)**: A one-line fallback pointer (for sessions without the plugin), Claude-specific runtime limits (such as interactive `sudo`), and your agreed 3–6 line open-world operating protocol.

Example minimal `CLAUDE.md` (choose an open-world pattern that matches your workspace—see [Host & Workspace Adoption Guide §5](index.md#5-designing-an-open-world-protocol-in-standalone-environments)):

```markdown
# Workspace Harness

This workspace uses `adm` (`.adm/model.adm`). If `adm prompt` and `adm brief` were not injected at session start (or after compaction), run both before acting.

## Runtime Constraints
- Never invoke interactive `sudo` or password prompts inside shell tool calls; give the user the exact command to run in their own terminal.

## Open World
- Flow & handoff: track active cross-session work and waiting items in GitHub Issues/PRs (or, in a tracker-free workspace, a lightweight local `work/` folder).
- Exploration & local scratch: place rough drafts and multi-file scratch in `.work/` (`.gitignore`d) and remove finished items once settled into the model or code.
- Keep dependencies one-way: open-world notes may cite `Entity/id`, but closed `adm` records must never point back to ephemeral open-world files.
```

---

## 3. Manual Fallback (Without the Plugin)

If you cannot install plugins (for example, in an air-gapped environment) or want to commit project-local hook wiring directly into a shared repository, use the adoption prompt and `.claude/settings.json` hook below.

### Adoption Prompt

Paste this into Claude Code inside your target workspace:

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace for Claude Code, following:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/claude-code.md
(and the shared adoption playbook at https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md).

Follow these guardrails strictly:
1. Safety first: Run `git status` before editing anything. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or non-destructive two-phase cutover before deleting originals).
2. Install & read built-in guides: Ensure `adm` is installed (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh` if missing), then run `adm prompt` and `adm guide modeling`.
3. Separate Closed World, Open World, and Harness:
   - Closed World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules (strip "Claude" or IDE UI wording), and confirmed present state (including ongoing subjects tracked across sessions). In a software codebase, never duplicate facts already canonical in code, git, CI, or canonical product docs—close only the semantic and operational layer around them.
   - Open World: based on my existing workflow (issues/PRs + `.work/`, a lightweight local area, or existing notes), agree with me on where temporary flow/handoff scaffolding and exploration drafts live, their git/cleanup boundary, and one-way dependency (open → closed only).
   - Session wiring & Closed Harness Contract: if the official `adm` plugin is not installed, configure a `.claude/settings.json` `SessionStart` hook running `adm prompt` and `adm brief` when `.adm/model.adm` exists (omit `matcher` so startup, resume, and compaction all re-inject cleanly). Keep `CLAUDE.md` short and closed (only runtime limits, fallback pointer, and our agreed open-world protocol).
4. Propose before editing: Show me the proposed `.adm/model.adm` backbone, `CLAUDE.md` split, hook config (if needed), and open-world protocol for approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->

### Project-Local `SessionStart` Hook (`.claude/settings.json`)

Add this to `.claude/settings.json` (project-local, shareable via git) or `~/.claude/settings.json` (global):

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

## 4. Verification

Confirm the setup before closing the adoption session:

```sh
adm --version
adm check
adm brief
```

Then start a fresh Claude Code session in the workspace and verify that `adm prompt` and the model brief are present automatically without manually asking for them.
