# Using `adm` with Antigravity

This guide sets up `adm` in standalone **Google Antigravity (`agy` CLI, App, or IDE)** workspaces using a closed `AGENTS.md` / `GEMINI.md` harness contract and an optional `.agents/hooks.json` `SessionStart` hook.

For the full rationale behind the three-layer split, pre-adoption safety gate, codebase boundaries, and open-work conventions, see the [Host & Workspace Adoption Guide](index.md).

---

## Adoption Prompt

Paste this into Antigravity inside your target workspace:

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace for Antigravity, following:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/antigravity.md
(and the shared adoption playbook at https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md).

Follow these guardrails strictly:
1. Safety first: Run `git status` before editing anything. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or non-destructive two-phase cutover before deleting originals).
2. Install & read built-in guides: Ensure `adm` is installed (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh` if missing, or `install.ps1` on Windows), then run `adm prompt` and `adm guide modeling`.
3. Separate three layers:
   - Closed Domain World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules, and confirmed present state. In a software codebase, never duplicate code/git/CI-canonical facts—close only the semantic and operational layer around the code.
   - Closed Harness Contract (`AGENTS.md` or `GEMINI.md`): keep it short and closed (not a prose memory log, and well within Antigravity's per-file 24 KB rule cap). Remove domain rules and facts moved into the model; keep only the `adm` session pointer (if not using a hook), Antigravity runtime notes, and our agreed open-work protocol (where cross-session WIP, pending verifications, open decisions, and scratch folders live, git policy, and one-way dependency).
   - Optional automatic injection (`.agents/hooks.json`): if we want automatic `SessionStart` injection (and are NOT inside a dedicated host like `agent-home`), wire `.agents/hooks.json` with a tiny wrapper script emitting strict `injectSteps` protojson.
4. Propose before editing: Show me the proposed `.adm/model.adm` backbone, instruction-file split, optional hook config, and open-work area for approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->

---

## 1. Closed Harness Contract (`AGENTS.md` or `GEMINI.md`)

Antigravity automatically discovers `AGENTS.md`, `GEMINI.md`, and `.agents/rules/*.md` walking from the current directory up to the repository root, deduplicates by resolved path, and enforces a **24 KB per-file cap** and a **20,000-token aggregate rules budget**. Keeping your harness file thin avoids budget pressure and prevents rules from being demoted to path pointers.

Move domain rules and settled facts out of existing `AGENTS.md`/`GEMINI.md` into `.adm/model.adm` and `adm_instances/`, leaving a concise closed harness contract:

```markdown
# Workspace Harness

This workspace is managed with `adm` (`.adm/model.adm`).
- At session start (and after context compaction), run `adm prompt` and `adm brief` if they were not already injected by a `SessionStart` hook, and follow the working rules.
- Before creating or revising `.adm/model.adm`, read `adm guide modeling`.

## Open Work (`work/`)
- Track cross-session in-progress work, pending verifications, open decisions, and temporary scratch folders under `work/` (use `work/README.md` for active/waiting items and `work/<topic>/` for multi-file efforts).
- Check `work/` when resuming ongoing work and delete or archive items once closed.
- Keep dependencies one-way: notes in `work/` may reference `Entity/id`, but closed `adm` records must never point back to `work/`.
```

*(In a software codebase where scratch work should stay local, replace `work/` with a `.gitignore`d folder such as `.work/`.)*

---

## 2. Optional Automatic `SessionStart` Hook (`.agents/hooks.json`)

Antigravity supports `SessionStart` hooks in `.agents/hooks.json` (project-local) or `~/.gemini/config/hooks.json` (global). Two protocol rules matter:

1. **Working directory**: Command hooks run in the directory containing `hooks.json` (`.agents/`), while the agent's workspace path arrives in `stdin` JSON (`cwd`).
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

## 3. Inside a Dedicated Host (`agent-home`)

If you run Antigravity inside a dedicated host such as `agent-home`, the host already bundles `adm`, injects `adm prompt`, `adm brief`, and `## Open Tasks` natively, and provides its own `AGENTS.md` harness contract. Do **not** add a standalone `.agents/hooks.json` or duplicate open-work conventions inside a host-managed agent directory.

---

## 4. Verification

```sh
adm --version
adm check
printf '{"cwd":"%s"}\n' "$PWD" | python3 .agents/hooks/adm-session-start.py
```

*(Run the last line only if you configured `.agents/hooks.json`; confirm it prints valid `injectSteps` JSON.)*
