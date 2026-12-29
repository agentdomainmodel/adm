# Adopting `adm` in Existing Workspaces & Coding Agents

`adm` is built for autonomous agents, and adopting it requires an agent to understand your work and build a domain model with you. The recommended path is **agent-led adoption**: hand a short adoption prompt to your coding agent so it installs `adm`, sets up a safe checkpoint, wires session context, and designs `.adm/model.adm` with your approval.

`adm` core stays **provider-neutral**—the binary never edits `CLAUDE.md`, `AGENTS.md`, or IDE hook configs, and never imposes a task tracker on the open workspace. This section holds the canonical adoption playbook and per-host setup guides outside the core engine.

---

## Choose Your Host

| Host | Recommended Wiring | Guide |
|---|---|---|
| **Claude Code** | `.claude/settings.json` `SessionStart` hook + closed `CLAUDE.md` | [Claude Code Guide](claude-code.md) |
| **Codex** | Closed `AGENTS.md` + optional `.codex/hooks.json` `SessionStart` hook | [Codex Guide](codex.md) |
| **Cursor** | `.cursor/rules/adm.mdc` (`alwaysApply: true`) or `AGENTS.md` | [Cursor Guide](cursor.md) |
| **Antigravity** | `.agents/hooks.json` `SessionStart` hook or `AGENTS.md` / `GEMINI.md` | [Antigravity Guide](antigravity.md) |
| **Any other CLI / IDE agent** | Closed project instruction file (`AGENTS.md` or equivalent) | [Generic Adoption Prompt](#6-generic-adoption-prompt-any-coding-agent) |
| **Dedicated host apps** (e.g., `agent-home`) | Bundled `adm` binary, native injection & built-in open-world tools | [Host & Provider Integration Guide](../guide/integration.md) |

---

## 1. The Three Layers of a Standalone Workspace

Before `adm`, an entire workspace is an open world: domain rules, environment facts, prose memory, drafts, and ongoing checklists accumulate in the same Markdown files (`CLAUDE.md`, `AGENTS.md`, `notes/`).

When you introduce `adm` into a standalone coding agent (one without a host-managed `Task` system), separate the workspace into **three deliberate layers**:

```text
┌────────────────────────────────────────────────────────────────────┐
│  1. Closed Domain World  (.adm/model.adm + adm_instances/ / repos) │
│     Settled domain vocabulary, rules, activities & present state.  │
│     Strictly agent- and runtime-neutral. Checked by `adm check`.   │
├────────────────────────────────────────────────────────────────────┤
│  2. Closed Harness Contract  (CLAUDE.md / AGENTS.md / .cursor/...) │
│     Thin, disciplined operating contract—NOT a prose memory pad.   │
│     Holds ONLY: adm session entry, runtime/UI constraints, and     │
│     the open-work protocol so stateless sessions stay oriented.    │
├────────────────────────────────────────────────────────────────────┤
│  3. Open Workspace  (everything outside closed places)             │
│     Code, drafts, exploration, throwaway scripts, deliverables,    │
│     and an agreed working area for multi-session WIP files.        │
│     Depends one way on the Closed Domain World; never the reverse. │
└────────────────────────────────────────────────────────────────────┘
```

**Why this separation matters**:

- **Why the Domain Model stays closed**: If unverified drafts, one-off verification TODOs, or session logs enter closed Entities, semantic consistency breaks and every future session inherits noise as truth.
- **Why the Harness File stays closed too**: Without a host `Task` system, stateless agents fear the next blank session will lose track of pending verifications or open decisions—so they defensively shove TODOs into closed Entities or turn `CLAUDE.md`/`AGENTS.md` into an unbounded prose memory dump. Keeping the harness file **closed and structural** (defining *where* open work lives and *how* sessions check and clean it up, just as a dedicated host's `AGENTS.md` documents its task system) eliminates both failure modes.
- **Why the Open Workspace stays genuinely open**: You cannot predict in advance what files, scripts, raw outputs, or subfolders an exploratory task will produce. Keep that space free, and enforce **one-way dependency**: open-world files may cite closed records (`Entity/id`), while closed declarations and instances MUST NEVER depend on ephemeral open-world files. Deleting scratch work must leave the closed model intact.

---

## 2. Pre-Adoption Safety Gate

Adopting `adm` into an existing workspace often restructures notes, splits instruction files, and retires duplicate documents. Before modifying, moving, or deleting any existing file, follow this safety gate:

1. **Git repository**:
   - Run `git status`. If there are uncommitted changes, stop and ask the user to commit or stash them first.
   - Create a dedicated adoption branch (e.g., `adm-adoption`) or confirm a clean rollback commit before touching files.
2. **Non-Git folder**:
   - Recommend initializing a local git repository (`git init` + initial commit) so every migration change is reversible.
   - If the user prefers not to use git, create a backup copy outside the workspace—or enforce a **non-destructive two-phase cutover**: create `.adm/model.adm` and instances first, pass `adm check`, and only archive or delete superseded originals after the user reviews and approves the migrated state.

### Standard Agent-Led Adoption Flow

1. **Install & checkpoint**: Ensure `adm` is installed (`adm --version`) and complete the safety gate above.
2. **Read built-in rules first**: Run `adm prompt` and `adm guide modeling` (plus `evolution` and `judgment` as needed). Do not invent `.adm/model.adm` syntax from memory.
3. **Inspect & classify**: Read existing notes, instruction files (`CLAUDE.md`, `AGENTS.md`, `.cursor/rules/`, `GEMINI.md`), and repository structure. Identify whether this is a docs/operations workspace or a software codebase.
4. **Propose before writing**: Present (a) a lean target `.adm/model.adm` backbone, (b) what moves out of existing instruction files vs. stays in the closed harness contract, and (c) the proposed open-work area convention. Wait for user approval.
5. **Apply, wire, and verify**: Run `adm init`, write `.adm/model.adm` and settled instances, configure the host's hook/harness contract, and pass `adm check` with zero errors.
6. **Confirm cleanup**: Ask the user before deleting or archiving superseded original files so no single-source-of-truth duplicates remain.

---

## 3. Workspace Type Boundaries

### A. Docs, Operations, and Knowledge Workspaces

- **Do not mirror existing folder clutter**: Existing folders, spreadsheets, and notes show how work happened to accumulate, not what the domain fundamentally is. Apply *Knowledge Crunching* (`adm guide modeling evolution`) to extract real Entities, boundaries, and standing rules.
- **Migrate settled present state only**: Move confirmed current facts into instances; leave half-formed drafts, brainstorming, and chronological journals outside closed places (or archive them).
- **Retire duplicate sources**: Once migrated records pass `adm check` and user review, archive or remove the superseded originals so future sessions never read conflicting copies.

### B. Software Codebases (Inside a Git Repository)

When adopting `adm` inside a code repository, draw a sharp line between **what the code already enforces** and **the semantic layer around the code**:

- **Never duplicate code-canonical facts**: Do not mirror file trees, function inventories, git commit logs, build/test definitions (`Cargo.toml`, `package.json`, `Makefile`), CI workflows (`.github/`), or contributor-facing `README.md`/`docs/` inside `adm`. Keep compilers, tests, git, and CI as the source of truth for code.
- **Close the semantic layer outside the code**: Use `adm` for standing domain meaning that code alone cannot express and stateless sessions repeatedly forget or violate—for example:
  - Hardware, device, network, or deployment environment facts and operational constraints,
  - Hard-to-reverse architecture and tradeoff decisions (`DesignDecision`),
  - Upstream fork tracking, local patch rationale, and compatibility boundaries,
  - Release, security, or operational policies (`Policy`) that span sessions.
- **Coexistence with code tooling**: Keep build/test commands in the codebase's own toolchain; declare an `adm` `method` or `Service` only when a reusable procedure ties directly to domain judgment or model state.
- **Fit check**: Small, short-lived libraries or simple CRUD repos often need only a short `CLAUDE.md`/`AGENTS.md`. `adm` pays off when long-running operational state, hardware/environment facts, or cross-session domain decisions accumulate alongside the codebase.

---

## 4. Splitting Existing Instruction Files (`CLAUDE.md`, `AGENTS.md`, Rules)

When an existing workspace already has a thick `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, or `.cursor/rules/` set, apply one litmus test to every rule and fact:

> **"Would this still hold if we switched coding agents (e.g., Claude Code → Codex) or handed the work to a human?"**

| Classification | Destination | Action |
|---|---|---|
| **Domain rules & constraints** (Yes) | `.adm/model.adm` (`Policy`, `Invariant`) | Move into the model and **strip agent names and IDE UI wording** (replace *"Claude must not run sudo; open the Terminal panel..."* with a domain-neutral rule on privileged device changes). |
| **Settled domain facts & decisions** (Yes) | `adm_instances/` (`Entity` records) | Migrate into structured instances (access details, known issues, architectural decisions) and **remove duplicates** from the instruction file. |
| **Runtime wiring, IDE/tool limits, session routines** (No) | Closed harness file (`CLAUDE.md`, `AGENTS.md`, etc.) | Keep short: `adm` session entry pointer (if no hook), runtime-specific tool limits (e.g., interactive `sudo`), and when to run routine session checks. |
| **Open-world operating protocol** (No) | Closed harness file (`CLAUDE.md`, `AGENTS.md`, etc.) | Keep 3–6 concise lines specifying where cross-session open work lives, how sessions check and clean it up, and one-way dependency. |
| **Scratch notes, prose memory, pending TODOs** | Open working area (or delete) | Move out of the instruction file so it never regresses into an append-only `MEMORY.md`. |

---

## 5. Agreeing on an Open-Work Area in Standalone Environments

External issue trackers (GitHub Issues, Linear) are great for shared tickets, but they do not replace a local open workspace: real tasks produce draft files, experiments, logs, and temporary scripts whose shape cannot be predicted ahead of time.

At adoption time, agree with the user on **one discoverable home for cross-session open work** and record that convention in the closed harness file (never in `.adm/model.adm`):

- **Working folder pattern (recommended baseline)**:
  - Pick one folder outside closed places—for example `work/` in a git-tracked ops workspace, or a `.gitignore`d `.work/` (or `.adm-work/`) in a software codebase when local WIP should stay out of commits.
  - Keep lightweight cross-session items (*in progress*, *waiting for verification*, *waiting for user decision*) in a short index (e.g., `work/README.md`) and give multi-file efforts a subfolder (`work/<topic>/`) for arbitrary drafts, scripts, and outputs. Delete or archive an item when closed.
  - If the team already uses GitHub Issues or Linear, treat the tracker as shared status and the local folder as the scratch/WIP space—they complement each other.
- **Domain Entity vs. Open Work**:
  - Track something as a closed `Entity` when the **domain itself** permanently cites, compares, or audits it (incidents, decisions, releases, benchmark runs).
  - Keep it in the **open working area** when it is a one-off verification TODO, active scratchpad, draft, or pending decision tied to an unfinished task.
- **One-way dependency**: Open-work notes may reference `Entity/id`, but closed instances MUST NEVER link to or depend on open-work files.

---

## 6. Generic Adoption Prompt (Any Coding Agent)

Paste this prompt into any CLI or IDE coding agent that has shell access (or pick a host-specific prompt from the table above):

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace following the official guide:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md

Follow these guardrails strictly:
1. Safety first: Check `git status` before changing any file. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or two-phase non-destructive migration before deleting anything).
2. Install & read built-in guides: Install `adm` if missing (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh`, or `install.ps1` on Windows), then run `adm prompt` and `adm guide modeling`.
3. Separate three layers:
   - Closed Domain World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules, and confirmed present state. In a software codebase, never duplicate facts already canonical in code, git, CI, or contributor docs—model only the semantic/operational layer outside the code.
   - Closed Harness Contract (`AGENTS.md` or your project instruction file): keep it thin and closed (not a prose memory pad). Move domain rules/facts out into the model, keeping only `adm prompt` + `adm brief` session entry, runtime/UI limits, and the agreed open-work protocol.
   - Open Workspace: agree with me on one local working area for cross-session WIP, pending verifications, open decisions, and scratch folders (and whether it is git-tracked or `.gitignore`d). Keep dependencies one-way (open work may reference closed records, never the reverse).
4. Propose before editing: Present the proposed `.adm/model.adm` backbone, instruction-file split, and open-work convention for my approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->
