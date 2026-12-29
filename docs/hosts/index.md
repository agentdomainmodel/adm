# Adopting `adm` in Existing Workspaces & Coding Agents

`adm` is built for autonomous agents, and adopting it requires an agent to understand your work and build a domain model with you. For **Claude Code** and **Antigravity**, the recommended path is the **official `adm` plugin** (`agentdomainmodel/plugin`), which wires automatic `SessionStart` injection and ships the `adopt-adm` workspace adoption skill. For **Codex**, **Cursor**, or environments without plugins, hand the host adoption prompt directly to your coding agent.

`adm` core stays **provider-neutral**—the binary never edits `CLAUDE.md`, `AGENTS.md`, or IDE hook configs, and never imposes a task tracker on the open workspace. This section holds the canonical adoption playbook and per-host setup guides outside the core engine.

---

## Choose Your Host

| Host | Recommended Wiring | Guide |
|---|---|---|
| **Claude Code** | **Official `adm` plugin** (`SessionStart` hook + `adopt-adm` skill) + closed `CLAUDE.md` | [Claude Code Guide](claude-code.md) |
| **Antigravity** | **Official `adm` plugin** (`SessionStart` hook + `adopt-adm` skill) + closed `AGENTS.md` / `GEMINI.md` | [Antigravity Guide](antigravity.md) |
| **Codex** | Closed `AGENTS.md` + optional `.codex/hooks.json` `SessionStart` hook | [Codex Guide](codex.md) |
| **Cursor** | `.cursor/rules/adm.mdc` (`alwaysApply: true`) or `AGENTS.md` | [Cursor Guide](cursor.md) |
| **Any other CLI / IDE agent** | Closed project instruction file (`AGENTS.md` or equivalent) | [Generic Adoption Prompt](#6-generic-adoption-prompt-any-coding-agent) |
| **Dedicated host apps** (e.g., `agent-home`) | Bundled `adm` binary, native injection & built-in open-world tools | [Host & Provider Integration Guide](../guide/integration.md) |

---

## 1. Workspace Topology: Closed World, Reality, Open World, and Harness

Before `adm`, everything in a workspace tends to blur together: domain rules, environment facts, prose memory, drafts, and ongoing checklists accumulate in the same Markdown files (`CLAUDE.md`, `AGENTS.md`, `notes/`).

Adopting `adm` separates the workspace along two orthogonal axes—**three realms of content** wrapped by a **persistent meta-operating layer (Harness)**:

```text
┌────────────────────────────────────────────────────────────────────┐
│  Harness Layer  (Closed Harness Contract + Session Wiring)         │
│  `CLAUDE.md` / `AGENTS.md` / `.cursor/rules/` + plugins / hooks    │
│  Thin, disciplined meta-contract—NOT a prose memory pad.           │
│  Holds ONLY: `adm` session entry, runtime/tool limits, and         │
│  the agreed open-world operating protocol.                         │
├──────────────────────┬──────────────────────┬──────────────────────┤
│ 1. Closed World      │ 2. Reality / Subject │ 3. Open World        │
│ `.adm/model.adm` +   │ `src/`, build/CI,    │ Two live axes:       │
│ `adm_instances/`     │ canonical product    │ • Flow & Handoff     │
│                      │ `docs/`, external    │   (WIP, waiting,     │
│ Settled domain       │ systems & devices.   │    temp work dirs)   │
│ vocabulary, rules,   │                      │ • Exploration        │
│ activities & state.  │ Permanent targets    │   (questions, ideas, │
│ Agent-neutral.       │ represented by       │    rough drafts)     │
│ Checked by `adm`.    │ Entities (not copied │                      │
│                      │ or treated as WIP).  │ One-way: Open→Closed │
└──────────────────────┴──────────────────────┴──────────────────────┘
```

**Why each boundary matters**:

- **Closed World**: Holds only confirmed present state and standing domain rules/vocabulary. Keeping unverified drafts and WIP out ensures every stateless future session can trust closed records as truth.
- **Reality / Subject (distinct from Open World)**: Source code, canonical repository documentation, build/CI configs, and external systems are **permanent targets of the work**, not throwaway open-world scratch. Representing them via `Entity` or `Repository` is normal—never duplicate facts already canonical in code/git/CI, and never mistake permanent repo docs for ephemeral open-world notes.
- **Open World (positive live space, not an undifferentiated remainder)**: Even with a completely closed model, live work needs space for **Flow & Handoff** (cross-session progress, waiting states, temporary working artifacts) and **Exploration** (open questions, hypotheses, drafts). Enforce **one-way dependency**: open-world notes may cite closed records (`Entity/id`), while closed declarations and instances MUST NEVER depend on ephemeral open-world files. Deleting finished scaffolding must leave the closed model intact.
- **Closed Harness Contract**: Without explicit open-world conventions, stateless agents fear losing track of pending work and defensively shove TODOs into closed Entities or turn `CLAUDE.md`/`AGENTS.md` into an unbounded memory dump. Keeping the harness file **thin and closed**—stating only session entry, runtime limits, and where/how open work is discovered and cleaned up—prevents both failure modes.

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

1. **Install & checkpoint**: Ensure `adm` (`v0.3+`) is installed (`adm --version`) and complete the safety gate above.
2. **Read built-in rules first**: Run `adm prompt` and `adm guide modeling` (plus `evolution` and `judgment` as needed). Do not invent `.adm/model.adm` syntax from memory.
3. **Inspect & classify**: Read existing notes, instruction files (`CLAUDE.md`, `AGENTS.md`, `.cursor/rules/`, `GEMINI.md`), and repository structure. Identify whether this is a docs/operations workspace or a software codebase.
4. **Propose before writing**: Present (a) a lean target `.adm/model.adm` backbone, (b) what moves out of existing instruction files vs. stays in the closed harness contract, and (c) the proposed open-world operating protocol. Wait for user approval.
5. **Apply, wire, and verify**: Run `adm init`, write `.adm/model.adm` and settled instances, verify session wiring (official plugin or host hook/pointer), update the closed harness contract, and pass `adm check` with zero errors.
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
| **Runtime wiring, IDE/tool limits, session routines** (No) | Closed harness file (`CLAUDE.md`, `AGENTS.md`, etc.) | Keep short: `adm` session entry fallback (if no plugin/hook), runtime-specific tool limits (e.g., interactive `sudo`), and when to run routine session checks. |
| **Open-world operating protocol** (No) | Closed harness file (`CLAUDE.md`, `AGENTS.md`, etc.) | Keep 3–6 concise lines specifying where cross-session open work lives, how sessions check and clean it up, and one-way dependency. |
| **Scratch notes, prose memory, pending TODOs** | Open world (or delete) | Move out of the instruction file so it never regresses into an append-only `MEMORY.md`. |

---

## 5. Designing an Open-World Protocol in Standalone Environments

`adm` never prescribes a fixed task tracker or folder schema. Instead, at adoption time, inspect how the workspace *already* handles ongoing work, align on the **two open-world axes** and **three operating decisions**, and choose a concrete pattern that fits the workspace—then record that agreement in **3–6 concise lines** inside the closed harness file (never in `.adm/model.adm`):

### Two Axes and Three Decisions

- **Axis 1 — Flow & Handoff**: Cross-session active WIP, waiting states (external or decision waiting), handoffs, and multi-file working artifacts.
- **Axis 2 — Exploration & Margin**: Open questions, hypotheses, unvetted research, and rough drafts.
- **Three decisions to agree on**:
  1. **Discovery**: Where a blank next session looks to resume active/waiting work or find exploratory drafts.
  2. **Cleanup & Promotion**: When finished scaffolding is deleted or archived, and when recurring patterns graduate into the closed model.
  3. **Git Boundary & One-Way Dependency**: Whether local working areas are git-tracked or `.gitignore`d, with strict one-way dependency (`Open → Closed` only).

### Three Common Reference Patterns (Starting Choices, Not Mandatory Schemas)

| Pattern | Best For | Flow & Handoff | Exploration & Local Scratch |
|---|---|---|---|
| **A. Issue Tracker / Git-Driven** | Software codebases & team repos | Existing GitHub Issues, PRs, Linear, or working branches | `.gitignore`d local folder (e.g., `.work/`) kept out of git commits |
| **B. Lightweight Local Area** | Ops, docs, research, personal workspaces without a tracker | Small local folder (e.g., `work/` with an active/waiting index or per-topic subfolders) | Same local area or `drafts/`, deleted or archived once settled |
| **C. Existing Notes / Journal Habit** | Established workspaces with `notes/` or a journal | Keep the existing folder/journal after extracting settled facts and rules into `adm` | Same existing notes area with explicit cleanup and one-way boundary rules |

### Closed Entity vs. Reality vs. Open World

- Track something as a **closed `Entity`** when the domain itself permanently cites, compares, or audits it (decisions, incidents, releases, benchmark runs).
- Treat permanent repo files (`src/`, canonical product `docs/`) as **Reality / Subjects** represented by Entities when needed—not as open-world scratch.
- Keep it in the **Open World** when it is ephemeral cross-session WIP, waiting state, investigation scratch, or an unsettled draft.

---

## 6. Generic Adoption Prompt (Any Coding Agent)

Paste this prompt into any CLI or IDE coding agent that has shell access (or install the official plugin for [Claude Code](claude-code.md) / [Antigravity](antigravity.md)):

<!-- adm:prompt:start -->
```text
Adopt `adm` (Agent Domain Model) in this workspace following the official guide:
https://raw.githubusercontent.com/agentdomainmodel/adm/main/docs/hosts/index.md

Follow these guardrails strictly:
1. Safety first: Check `git status` before changing any file. If dirty, ask me to commit or stash first, then work on a branch (or in a non-git folder, agree on a backup or two-phase non-destructive migration before deleting anything).
2. Install & read built-in guides: Install `adm` if missing (`curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh`, or `install.ps1` on Windows), then run `adm prompt` and `adm guide modeling`.
3. Separate Closed World, Reality, Open World, and Harness:
   - Closed World (`.adm/model.adm` + instances): settled domain vocabulary, agent-neutral rules, and confirmed present state.
   - Reality / Subjects: in a software codebase, never duplicate facts already canonical in code, git, CI, or canonical product docs—model only the semantic/operational layer around them.
   - Open World: based on my existing workflow (issues/PRs + `.work/`, a lightweight local area, or existing notes), agree with me on where in-flight work/waiting/handoffs and exploration drafts live, their git/cleanup boundary, and one-way dependency (open → closed only).
   - Closed Harness Contract (`AGENTS.md` or your project instruction file): keep it thin and closed (not a prose memory pad). Move domain rules/facts into the model, keeping only `adm prompt` + `adm brief` session entry, runtime/UI limits, and the agreed open-world protocol.
4. Propose before editing: Present the proposed `.adm/model.adm` backbone, instruction-file split, and open-world protocol for my approval first. After applying, verify with `adm check`, and ask before removing any superseded original files.
```
<!-- adm:prompt:end -->
