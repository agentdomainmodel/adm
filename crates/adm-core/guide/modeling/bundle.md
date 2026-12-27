# Model Bundles: Authoring, Adopting, and Updating

A **Model Bundle** packages one domain capability as a self-contained, host-neutral `adm` model plus an open-world sharing layer so others can bootstrap from it, graft parts of it into an existing model, or stand it up separately for `.admaware` awareness. For element-level design, see `adm guide modeling judgment`; for migrating existing instances, see `adm guide modeling revision`.

---

## 1. Bundle Standard and Layout

**One directory = one Model Bundle.** Every bundle—even a small single-axis bundle meant for partial grafting—must be a valid `adm` model root with a `model` block so `adm --root <bundle> check` (0 errors) and `adm --root <bundle> brief` work without any extra tool or fragment format. Write bundles in **English by default**; use another language only when the domain itself is inherently language- or region-bound.

```text
<bundle-dir>/
├── .adm/
│   ├── model.adm       # Required: valid model block, host-/provider-neutral declarations
│   ├── skills/         # Optional: host-/provider-neutral core skills
│   └── scripts/        # Optional: op, method, or service scripts (no hardcoded secrets/paths)
├── adm_instances/      # Optional: durable, time-invariant domain knowledge ONLY
├── README.md           # Required: signals/non-goals, core principles, adaptation guide, contents
├── bundle.yaml         # Required when publishing/versioning (optional for local drafts)
├── CHANGELOG.md        # Recommended when publishing: semantic changes & upgrade notes
├── adapters/           # Optional: host, provider, or external-tool binding guides/assets
└── examples/           # Optional: reference examples and seed templates (kept outside closed world)
```

- **Never include local environment files**: Exclude `.admaware` and `.adm/index.db` from bundle distribution.
- **Separate manifest (`bundle.yaml`) with single source of truth**: Put only distribution metadata in `bundle.yaml`—`version` (SemVer: `MAJOR` for meaning/boundary changes, `MINOR` for non-breaking additions, `PATCH` for wording/bug fixes), `adm` (compatible SemVer range, e.g. `^0.2.0` or `>=1.0.0`), `license`, and optional `authors`, `source`, `tags`, `hosts`. **Never** duplicate `name`, `title`, or `summary` from `.adm/model.adm`, and **never** add a global `id` field (catalogs and hubs assign their own addresses).
- **Three kinds of companion data**:

| Kind | Where it lives | Rule |
|---|---|---|
| **External source (`external`)** | `.adm/model.adm` + `.adm/scripts/` | No built-in files; configure auth/endpoints via environment variables, never hardcoded secrets or personal paths. |
| **Durable domain knowledge** | `adm_instances/` | Only facts that remain valid across environments over time (or are explicitly maintained with bundle releases). **Never** bundle time-decaying observations, live inventories, or transient facts. |
| **Seeds & reference examples** | `examples/` | Keep outside `adm_instances/` so a blind copy cannot make an agent mistake fake examples or unreplaced seeds for settled facts. |

---

## 2. Authoring a Model Bundle (Four Stages)

### Stage 0. Scope, Cohesion, and Attribution

- **Bundle vs single Skill**: If there is no tracked `Entity` or standing `Policy`/`Invariant`/`Specification`—only a one-off procedure—ship a plain Skill, not a Model Bundle.
- **Cohesive boundaries**: Bundle only what must travel together to close one domain axis. Keep independent axes as separate small bundles and mention recommended pairings in `README.md` instead of coupling declarations.
- **Attribution boundary**: When adapting an external methodology, establish upfront what comes from the original source versus author additions so unattributed rules never bleed in quietly.

### Stage 1. Extract or Deconstruct (Two Entry Paths)

- **Path A — Extracting from a live model**:
  1. **Cut the axis**: Extract only the core Entities, Policies, and activities. If an essential `ref` points to an Entity from another axis (e.g. `Codebase`), include a minimal **seam stub `Entity`** so `adm check` passes and mark it in `README.md` as a stub to replace with the consumer's existing Entity.
  2. **Decontextualize**: Strip local project names, absolute paths, team habits, and host-specific workflows (`Task`, host CLI wrappers, specific vaults) from `.adm/`; move concrete host recipes to `adapters/<host>.md`.
  3. **Filter instances**: Never copy live workspace instances wholesale. Drop all time-decaying or environment-specific records, keep only durable universal knowledge in `adm_instances/`, and anonymize any helpful samples into `examples/`.
- **Path B — Deconstructing an external methodology or skill pack**:
  - **Never map external files 1:1 to Entities or external skills 1:1 to `method`/`service`.**
  - First sort every artifact, rule, and step in the source into four buckets:
    1. **Durable tracked subjects** *(settled facts across sessions)* → `Entity` *(leave transient exploration, delta specs, and tickets in the open world)*.
    2. **Standing rules & boundaries** *(principles that apply regardless of which path or activity is used)* → `Model Policy`, Entity `Policy`, `Invariant`, or `Specification`.
    3. **On-demand craft & procedures** *(long checklists, investigative or review techniques)* → `method`/`service` + `SKILL.md`.
    4. **Host, tool, or medium bindings** *(specific issue trackers, web HTML assumptions, provider commands)* → `adapters/`, generalize, or drop.
  - **Reassemble rules first**: Write bucket 2 into `.adm/model.adm` first, strip duplicated standing rules from `SKILL.md`, and surface cross-activity phase flow in model/Entity summaries or `README.md` rather than hiding it in skill handoff footers.

### Stage 2. Four Authoring Disciplines

1. **Standing-rule leak check**: Ask *"If a consumer drops optional activities or skills and keeps only `.adm/model.adm`, does any always-on principle vanish?"* If yes, lift that principle into a `Policy` or `Invariant`.
2. **Host & provider neutrality**: Audit `.adm/` for host commands, task trackers, provider paths, or vendor-specific tools; move them into `adapters/`. *(Exception: if the bundle's subject is inherently tied to one host, state that dependency honestly in `README.md` and `bundle.yaml` `hosts`.)*
3. **Single source of truth**: Never duplicate glossaries, design standards, or checklists across multiple skills or references.
4. **Complete sharing layer**: Include four sections in `README.md`—(1) When to Use / When Not to Use, (2) Core Principles (invariant backbone), (3) Adoption & Adaptation Guide (terminology, media, seam stubs, phase/stack selection, adapters), and (4) Contents—plus `bundle.yaml` when publishing.

### Stage 3. Three Verification Gates (Before Publishing)

1. **Mechanical gate**: Run `adm --root <bundle> check` (0 errors). If `examples/` contains instance samples or seeds, overlay them onto a temporary scratch copy's `adm_instances/` and verify `adm check` passes with 0 errors. Confirm `.admaware` and `.adm/index.db` are excluded from the published bundle.
2. **Blank-slate brief walkthrough**: Hide `README.md` and optional activity bodies (`SKILL.md` / long procedures). Read **only** `adm --root <bundle> brief` and `adm --root <bundle> model <Entity>`, and walk 2–3 representative scenarios:
   - *Self-sufficient entry*: Are purpose, boundaries, standing rules, and when-to-open activity signposts clear without hidden author context?
   - *Activity decoupling*: If optional activities are skipped or omitted, do core principles and boundaries still hold?
   - *Context cost*: Is `adm brief` lean enough for every session?
3. **Work Closure & subtraction gate**: Run the four Work Closure questions (`adm guide modeling evolution` §1) and prune any speculative field, `ref`, rule, or activity that does not change real decisions.

---

## 3. Adopting a Model Bundle (Five Stages)

### Stage 1. Fit, Work Closure, and Adoption Mode

Check `README.md`'s signals/non-goals and confirm which real gap (`Work Closure`) the bundle closes. Then pick one mode:
- **Mode A — Whole bootstrap**: Start a new independent model from the bundle. Remove distribution-only open-world files (`bundle.yaml`, `adapters/`, `examples/`) after setup.
- **Mode B — Semantic graft into an existing model**: Absorb part or all of the bundle into a running model *(requires strict Stage 2 screening)*.
- **Mode C — Standalone model + `.admaware` awareness**: Stand the bundle up as a separate model (when language, ownership, or fate unit differs, or multiple models share read-only reference) and list its targets in `.admaware`.

### Stage 2. Overlap, Seam, and Stack Filtering *(Critical in Mode B)*

- **Map against existing declarations**:
  - *Overlapping Entities*: Never place a bundle `Entity` side by side with an existing `Entity` covering the same subject—absorb missing fields, policies, or methods into the existing Entity (or redefine boundaries explicitly).
  - *Seam stubs*: Discard bundle seam stub Entities and point `ref`s at your existing Entities.
  - *Policy reconciliation*: Merge or prioritize rules that overlap or conflict with existing `Model Policies`, Entity Policies, or host rules.
- **Filter by phase and stack**: Omit wrong-phase activities (e.g., greenfield bootstrap in a mature codebase) and mismatched stack/medium skills (e.g., web HTML UI prototypes in a CLI project). When dropping an activity, verify no needed standing principle was buried inside it.

### Stage 3. Translate and Adapt to Your Domain and Host

1. **Language & Ubiquitous Language**: Translate `.adm/model.adm` (titles, summaries, rules, and Entity names as needed) into the user's language and domain vocabulary. When adopting English `SKILL.md` files into a non-English model, keeping English prose for leading-word quality while updating all Entity/field names, commands, and paths to match your model is the recommended default (full translation is optional).
2. **Media & detail tuning**: Adjust built-in media (`yaml`/`markdown`/`jsonl`) and field structure to your expected scale and editing rhythm (`adm guide modeling judgment`).
3. **Host adapter wiring**: Apply the matching `adapters/<host>.md` recipe (or wire minimally to your workspace's open-world tools).
4. **Companion data**:
   - `external`: Configure auth/env vars and verify `op` scripts (never hardcode secrets).
   - `adm_instances/` *(durable knowledge)*: Cherry-pick and merge only what applies to your work.
   - `examples/` *(seeds & examples)*: **Never copy directly into `adm_instances/` as-is.** Use examples for reference only; populate seeds only after confirming real settled facts with the user, or start empty.

### Stage 4. Backfill, Subtract, and Verify

1. **Backfill decision** *(Mode B)*: Agree with the user whether newly introduced Entities or fields start empty or should be backfilled from existing records (`adm guide modeling revision`).
2. **Subtraction pass**: Re-read `adm brief` and every touched `adm model <Entity>` and remove fields, rules, or activities that do not change real judgment or queries in your work.
3. **Verify**: Run `adm check` (0 errors across all three layers) and smoke-test any added `run`/`op` scripts.

### Stage 5. No Tracking Lock-In

Do **not** create bundle-origin or version tracking metadata files inside `.adm/` or model declarations. If you want an audit trail of which bundle version was adopted, record it outside the model (e.g., in git commit messages or workspace/host notes).

---

## 4. Applying Upstream Bundle Updates (Semantic Sync)

Once adopted, the model belongs to your domain—**never overwrite adapted files with a newer bundle release**.

1. Read the bundle's `CHANGELOG.md` and diff `.adm/model.adm`, skills, and scripts against your current model.
2. Classify changes into **non-breaking additions** (new optional activities, adapters, wording clarifications) and **meaning/boundary changes** (`MAJOR`).
3. Preserve deliberate local adaptations (domain terminology, intentionally omitted activities, host adapter choices).
4. For meaning or boundary changes, align with the user and migrate step by step via `adm guide modeling revision`, finishing with `adm check` (0 errors).
