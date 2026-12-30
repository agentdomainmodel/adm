# Using `adm` with Antigravity

This guide connects **`adm`** to standalone **Google Antigravity (`agy` CLI, App, or IDE)** workspaces using the **official `adm` plugin** (`agentdomainmodel/plugin`) for automatic `SessionStart` injection and workspace adoption, paired with a thin, closed `AGENTS.md` / `GEMINI.md` harness contract.

For the full rationale behind the three-layer separation, pre-adoption safety gate, codebase boundaries, and open-world protocol patterns, see the [Host & Workspace Adoption Guide](index.md).

---

## 1. Recommended Path: Official `adm` Plugin

The official `adm` plugin ([`agentdomainmodel/plugin`](https://github.com/agentdomainmodel/plugin)) ships native Antigravity packaging (`.antigravity-plugin/plugin.json`, root `hooks.json`, and `skills/adopt-adm/`) with zero duplicated core rules:

- **Automatic `SessionStart` hook**: Whenever a workspace contains `.adm/model.adm` (including subdirectories), it reads `cwd`/`workspacePaths` from stdin and injects `adm prompt` and `adm brief` via strict `injectSteps.systemMessage` protojson. Non-`adm` workspaces return `{}` with zero context cost.
- **`adopt-adm` skill**: Guides Antigravity through the safety gate, live `adm prompt` / `adm guide modeling` reading, three-layer workspace diagnosis (plus codebase coexistence boundaries), `AGENTS.md`/`GEMINI.md` restructuring, and open-world protocol alignment.

### Install

1. Install the `adm` CLI (`v0.3+`) if not already installed:

```sh
# macOS & Linux
curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.ps1 | iex
```

2. Install the official `adm` plugin:

```sh
agy plugin install https://github.com/agentdomainmodel/plugin
```

3. Inside your target workspace, ask Antigravity to adopt `adm` (it will activate the `adopt-adm` skill).

> **Avoid duplicate hooks**: Because the official plugin already registers a native `SessionStart` hook, you do not need to add a separate `.agents/hooks.json` wrapper unless you want repo-level wiring for collaborators who do not use the plugin.

---

## 2. Keeping `AGENTS.md` / `GEMINI.md` Closed and Thin

Antigravity automatically discovers `AGENTS.md`, `GEMINI.md`, and `.agents/rules/*.md` walking from the current directory up to the repository root, deduplicates by resolved path, and enforces a **24 KB per-file cap** and a **20,000-token aggregate rules budget**. Keeping your harness file thin avoids budget pressure and prevents rules from being demoted to path pointers.

Move domain rules and settled facts out of existing `AGENTS.md`/`GEMINI.md` into `.adm/model.adm` and `adm_instances/`, leaving a concise closed harness contract (choose an open-world pattern that fits your workspace—see [Host & Workspace Adoption Guide §5](index.md#5-designing-an-open-world-protocol-in-standalone-environments)):

```markdown
# Workspace Harness

This workspace uses `adm` (`.adm/model.adm`). If `adm prompt` and `adm brief` were not injected at session start (or after compaction), run both before acting.

## Open World
- Flow & handoff: track active cross-session work and waiting items in GitHub Issues/PRs (or, in a tracker-free workspace, a lightweight local `work/` folder).
- Exploration & local scratch: place rough drafts and multi-file scratch in `.work/` (`.gitignore`d) and remove finished items once settled into the model or code.
- Keep dependencies one-way: open-world notes may cite `Entity/id`, but closed `adm` records must never point back to ephemeral open-world files.
```

---

## 3. Manual Fallback (Without the Plugin)

If you cannot install plugins or want project-local wiring committed into the repository, use the adoption prompt and optional `.agents/hooks.json` recipe below.

### Adoption Prompt

Paste this into Antigravity inside your target workspace:

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace for Antigravity, following:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/antigravity.md
(and the shared adoption playbook at https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md).

Follow these guardrails strictly:
1. Safety first: Run `git status` before editing anything. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or non-destructive two-phase cutover before deleting originals).
2. Install & read built-in guides: Ensure `adm` is installed (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh` if missing, or `install.ps1` on Windows), then run `adm prompt` and `adm guide modeling`.
3. Separate Closed World, Open World, and Harness:
   - Closed World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules, and confirmed present state (including ongoing subjects tracked across sessions). In a software codebase, never duplicate facts already canonical in code, git, CI, or canonical product docs—close only the semantic and operational layer around them.
   - Open World: based on my existing workflow (issues/PRs + `.work/`, a lightweight local area, or existing notes), agree with me on where temporary flow/handoff scaffolding and exploration drafts live, their git/cleanup boundary, and one-way dependency (open → closed only).
   - Closed Harness Contract (`AGENTS.md` or `GEMINI.md`): keep it short and closed (well within Antigravity's 24 KB per-file cap). Move domain rules/facts into the model; keep only the `adm` fallback pointer, Antigravity runtime notes, and our agreed open-world protocol. If the official `adm` plugin is not installed and we want automatic injection (outside a dedicated host like `agent-home`), wire `.agents/hooks.json` with a tiny protojson wrapper script.
4. Propose before editing: Show me the proposed `.adm/model.adm` backbone, instruction-file split, optional hook config, and open-world protocol for approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->

### Optional Project-Local `SessionStart` Hook (`.agents/hooks.json`)

Antigravity supports `SessionStart` hooks in `.agents/hooks.json` (project-local) or `~/.gemini/config/hooks.json` (global). Two protocol rules matter:

1. **Working directory**: Command hooks run in the directory containing `hooks.json` (`.agents/`), while the agent's workspace path arrives in `stdin` JSON (`cwd` / `workspacePaths`).
2. **Strict protojson `stdout`**: `SessionStart` MUST emit `{"injectSteps": [{"systemMessage": {"systemMessage": "..."}}]}` with no unknown top-level keys (unrecognized keys fail open and inject nothing).

Add `.agents/hooks.json`:

```json
{
  "adm-session-start": {
    "SessionStart": [
      {
        "type": "command",
        "command": "python3 ./hooks/adm-session-start.py"
      }
    ]
  }
}
```

And add `.agents/hooks/adm-session-start.py`:

```python
#!/usr/bin/env python3
import json
import os
import subprocess
import sys

payload = json.load(sys.stdin)
cwd = payload.get("cwd") or os.getcwd()
if not os.path.isfile(os.path.join(cwd, ".adm", "model.adm")):
    print("{}")
    sys.exit(0)

prompt = subprocess.check_output(["adm", "prompt"], text=True)
brief = subprocess.check_output(["adm", "--root", cwd, "brief"], text=True)
print(json.dumps({
    "injectSteps": [
        {"systemMessage": {"systemMessage": f"{prompt}\n{brief}"}}
    ]
}))
```

---

## 4. Inside a Dedicated Host (`agent-home`)

If you run Antigravity inside a dedicated host such as `agent-home`, the host already bundles `adm`, injects `adm prompt`, `adm brief`, and `## Open Tasks` natively, and provides its own `AGENTS.md` harness contract. Do **not** install the standalone `adm` plugin or add a duplicate `.agents/hooks.json` inside a host-managed agent directory.

---

## 5. Verification

```sh
adm --version
adm check
adm brief
```

Start a fresh Antigravity session in the workspace and verify that `adm prompt` and the model brief are injected automatically. *(If using a manual `.agents/hooks.json` wrapper, also confirm `printf '{"cwd":"%s"}\n' "$PWD" | python3 .agents/hooks/adm-session-start.py` emits valid `injectSteps` JSON.)*
