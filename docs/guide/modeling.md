# Modeling & Evolution Guide

This guide translates `adm`'s [Core Concepts](core-concepts.md) into practical design judgment: how to start a model, audit an existing one for Work Closure, design crisp Entities and boundaries, choose storage media, and revise live models without corrupting meaning.

*(For the concise agent-facing prompt and syntax reference embedded in the binary, run `adm guide modeling`.)*

---

## 1. Five Shifts from Code DDD

If you already know Domain-Driven Design for software engineering, five assumptions invert when the executor is a stateless autonomous agent:

1. **Declare only what is unique above general knowledge.** Do not specify obvious formats, common-sense behavior, or values derivable from other fields.
2. **Default to natural language; raise structure only when determinism pays for it.** Start fields as `text`. Introduce `number`, `date`, `choice`, `group`, `ref`, or `where` only when machine comparison, sorting, referential integrity, or evolution signals justify the permanent context cost.
3. **One fact and one rule live in one place.** Without automatic transactions or sync, never copy standing rules into Skills or copy external data into local instances—reference declarations by name, link external sources via `Repository`, and use `.admaware` for cross-model visibility.
4. **Placement is context scheduling.** Where an element sits determines *when* an agent sees it (`model`-block Policies open on every brief; Entity declarations and Policies open via `adm model`; long procedures stay folded in `SKILL.md` until invoked).
5. **Model the domain, not agent mechanics.** Keep runtime wiring, prompt formatting, and temporary session checklists out of `.adm/model.adm`. The human user is a participant in the domain.

---

## 2. Starting and Auditing for Work Closure

Whether starting fresh or auditing an existing model, begin with **Work Closure**—never with field lists or syntax checks.

### Three Healthy Entry Points

- **Upfront backbone**: When the domain's purpose and standing rules are already clear, establish a lean backbone immediately without inventing speculative detail fields.
- **Excavating messy ongoing work**: When stepping into scattered folders, spreadsheets, or habits, never mirror the existing clutter. Extract the underlying purpose, distinctions, and decisions in the user's language (*Knowledge Crunching*).
- **Emergent promotion**: Leave genuinely uncertain areas in the open world and promote concepts, rules, or procedures as real patterns settle.

### Auditing an Existing Model (Double-Loop Review)

Never inspect `.adm/model.adm` syntax alone and conclude *"it passes `adm check`, so the model fits."* Always cross-check three inputs together:

1. **`.adm/model.adm`**: Check whether `model summary` closes real outcomes and whether every Policy and activity has the concrete subjects and baselines it depends on inside the model.
2. **Real instances**: Check for empty Entities, bloated fields accumulating changelogs or memos, repeated values that want their own Entity, or unused slots.
3. **Open-world traces**: Inspect loose notes, scripts, project READMEs, and recurring friction to spot standing judgments, baselines, or reusable commands leaking outside the model.

Distinguish **local tuning** (the backbone closes the work; trim bloat or sharpen wording) from **backbone redesign** (one of the four Work Closure questions fails; redesign the target backbone boldly instead of patching around inertia).

---

## 3. Designing Entities, Fields, and Detail-Slot Discipline

### Writing Sharp `summary` and `identity`

Every root and child Entity requires both `summary` and `identity`:

- **`summary`** (one line): Appears in `adm brief`. States what this subject is in the user's language.
- **`identity`** (1–2 sharp sentences): Appears in `adm model`. Prevents a stateless agent from misclassifying inputs, splitting wrongly, or overwriting the wrong record. Check three lenses—**unit** (one vs. two), **exclusion** (nearby non-examples), and **continuity** (update vs. new/retire)—and write only the lines an agent could actually get wrong.
- **Self-contained wording**: Write `summary` and `identity` without naming other Entities in the model so renames or splits never leave hidden prose coupling behind.

### Detail-Slot Self-Pruning Protocol

Adding a plain `text` field looks free, yet every slot carries permanent context weight, overlap/drift risk, and query coupling. Apply a four-step gate before keeping any field, `ref`, `choice`, or extra rule:

1. **Start minimal**: Include only slots required for identity and core transitions.
2. **Three-part pass test**:
   - *Behavior delta*: Would removing this slot actually change a concrete judgment, branch, filter, or lookup?
   - *Level fit*: Is this a stable property of the Entity (not a transient workflow step or one-off note)?
   - *Non-overlap*: Is the same meaning absent from other fields, parent/child Entities, and standing rules?
3. **One-line justification**: State in one concrete sentence what judgment, branch, filter, or lookup breaks if the slot is omitted. If you cannot write that line, cut the slot.
4. **Defer speculation**: Never add a slot *"in case we need it later."* Because deployment cost is zero, adding a slot when real demand appears is cheap; carrying an unused slot costs context on every session.

### Choosing Field Types

| Type | Use when | Avoid when |
|---|---|---|
| `text` *(default)* | Prose, free-form names, amounts with currency (`"120,000 KRW"`), ranges, partial dates, cross-model addresses | — |
| `number` | Machine numeric comparison, sorting, range filtering, aggregation (finite decimals; safe integers `±2^53`) | Currency-mixed strings or fuzzy ranges |
| `date` | Strict ISO 8601 (`YYYY-MM-DD` or `YYYY-MM-DDTHH:MM…`) chronological sorting or range queries | Fuzzy or partial dates (`"May 2026"`) |
| `choice` | Closed set where a new unseen value signals revisiting the model, rules, and existing instances; also replaces booleans | Open-ended real-world variety (vendors, brands) |
| `group` | Multi-field conceptual whole that changes together or holds `ref`/`choice` sub-fields | Unrelated properties lumped for visual neatness |
| `many` | Homogeneous list read together with the instance | Growing collections needing individual lookup (promote to an Entity) |

---

## 4. Drawing Aggregate Boundaries

Keep Aggregates small—ideally **0 to 1 child Entity layers**.

Apply the four boundary questions:

1. **Immediate consistency invariant** spanning both objects? → Favors one Aggregate.
2. **Direct external lookup or `ref`** to the inner object? → Requires a separate root Entity.
3. **Independent identity** meaningful outside the parent? → Requires a separate root Entity.
4. **Lifecycle tied to parent** (disappears if root disappears)? → If no, requires a separate root Entity.

Watch two structural constraints:
- Only the root holds `repository`, `invariant`, `policy`, `spec`, and `method`; child Entities hold only `summary`, `identity`, fields, and nested child Entities.
- `repository markdown { body … }` supports root-level single `text` fields only. If child Entities need long narrative prose or deep nesting, use `yaml` or promote the child to its own `markdown` root connected by `ref`.

---

## 5. Selecting Storage Media (`Repository`)

Evaluate external targets first: **can you retrieve an item by a single identifier without searching (`op get`)?** If yes, model it as an `Entity` (`external` if you don't own its format, or built-in if you maintain local metadata/rules for it). If every lookup requires ad-hoc searching, keep it as a `Service` until a reliable identifier contract emerges.

Then choose among the four media in three sequential steps:

```text
1. Built-in text file in model root  vs.  External store?
   ├── External system, unmanaged files, or scale/transactions/shared DB ──▶ external
   └── Git branching/merging, full adm check, adm search, reverse refs ────▶ (Step 2)

2. One file per instance  vs.  One file per Entity?
   ├── High-volume flat structured records (append/stream/aggregate) ──────▶ jsonl
   └── Individual cards/documents, clean concurrent git merges ────────────▶ (Step 3)

3. Structured card  vs.  Long-form prose?
   ├── Structured attributes; keep free-form prose closed ─────────────────▶ yaml
   └── Multi-paragraph narrative, subheadings, tables, code blocks ────────▶ markdown
```

**Important trade-offs**:
- **Git mergeability**: Self-managed binary DBs (`external` SQLite, etc.) do not merge across git branches. Keep branch-coupled state in built-in text files.
- **Writable `external` stores**: Put store-level persistence `op`s (upsert, save, delete) alongside retrieval `op`s in `repository` so stateless sessions do not improvise DB connections or transactions inside `method` or `Service`.
- **Instance attachments**: Place binary artifacts, deliverables, or massive raw sources owned by one instance in `<id>/` beside the instance (`adm_instances/<Entity>/<id>/`), referenced via a model-root-relative path in a field.

---

## 6. Structuring Relationships, Rules, and Activities

### Relationships: Intra-Model `ref` vs. Cross-Model `Awareness`

- Inside one model, use `ref` for live structural dependencies targeting local roots only. Keep cross-type graphs acyclic; promote mutual or rich relationships (e.g., contracts, assignments) to their own `Entity`.
- Across independent models, follow the **Awareness 3-step ladder**:
  1. Read-only reference only → `.admaware` + `adm --root <path>`.
  2. Local record needs to point at the external target → `text` field holding the address (+ optional `.admaware`).
  3. Local work has its own attributes, rules, or lifecycle for that subject → local `Entity`.

### Rules Placement

| Rule | Diagnostic question | Scope |
|---|---|---|
| **`Invariant`** | Is violating it a contradiction in the record itself? | Root `entity` |
| **`Policy`** | Is it a domain choice another team could set differently? | `model` block (whole model) or root `entity` (single Entity) |
| **`Specification`** | Does it name a reusable true/false classification without prescribing action? | Root `entity` (`where` only when 100% lossless) |

### Activities Placement and Form

- **Pure store I/O** (retrieval, filtering, store-level persistence for writable `external`) → `Repository` `op`.
- **Domain procedure on one identified Aggregate** → root `entity` `method`.
- **Cross-Aggregate procedure or external input interpretation** → top-level `service`.
- Choose the lightest form that fits: prose `description` (≤10 lines) → single deterministic `run` command (`.adm/scripts/`) → `skill` package (`.adm/skills/<name>/`) for multi-step or branching workflows. Never duplicate standing `Policy` rules inside `SKILL.md`—cite them by name.

---

## 7. Evolving and Revising Live Models Safely

### Bidirectional Evolution

Healthy evolution raises *and* lowers structure symmetrically:

| Raise (Grow) | Lower (Subtract) |
|---|---|
| Open-world recurring baseline → `Entity` / instance | Unused slot, `ref`, `Policy`, `Spec`, or `Service` → remove |
| Value needing identity/lifecycle → root `Entity` + `ref` | Over-constrained `choice`/`number`/`date` → relax to `text` |
| Repeated verbal steering → `Policy` / `Spec` / `Invariant` | Over-heavy `Entity` without independent lifecycle → fold to field |
| Stabilized deterministic step → `run` script | Brittle script over shifting judgment → return to prose |

### Five-Step Safe Revision Discipline

Before editing `.adm/model.adm` on a model with existing instances, ask: **does even one existing instance read differently in meaning, boundary, or classification before and after this edit?** If yes—even with zero syntax changes—treat it as a meaning-changing revision:

1. **Design the target model first.** Never distort the target design to preserve legacy data shapes or reduce migration work.
2. **Inspect blast radius (`adm impact <target>`).** Review declaration uses, affected instances, incoming `ref`s, and prose candidates. Account manually for external models that observe this model via `.admaware` or text addresses.
3. **Align on meaning and legacy handling.** Confirm what meaning is changing, whether newly added Entities must be backfilled from existing work records, and how non-fitting legacy records will be handled.
4. **Cross via `Expand → Reconstruct Meaning → Contract`.**
   - *Expand*: Add the new Entity, field, or option alongside the old one first.
   - *Reconstruct Meaning*: Re-read existing records through the new concept's meaning—never blind-copy fields into mismatched slots. Handle non-fitting legacy records honestly by archiving raw sources outside the model or dropping them explicitly; never invent guessed values.
   - *Contract*: Once migrated and verified, remove obsolete fields, files, and declarations.
5. **Dual verification.** Verify format closure (`adm check` → 0 errors) and meaning closure (invariants, neighboring references, and faithful match to revised definitions).

### Lossless Built-In Media Transitions (`yaml` ↔ `markdown` ↔ `jsonl`)

Switching among the three built-in file media preserves meaning, addresses, references, `<id>/` attachments, and rules with zero loss:

```sh
adm export <Entity> --out /tmp/<entity>.jsonl   # 1. Export under old declaration
# 2. Update repository medium in .adm/model.adm
adm import <Entity> /tmp/<entity>.jsonl --dry-run
adm import <Entity> /tmp/<entity>.jsonl         # 3. Validate & import atomically
# 4. Delete old medium files (preserve <id>/ attachments), run `adm check`, clean /tmp file
```

Switching between built-in media and `external` changes storage boundaries and identifier schemes—treat it as a full structural revision rather than a media transition.

---

## 8. Sharing and Adopting Model Bundles

When a domain capability is mature enough to share across teams or workspaces—or when you want to adopt someone else's domain methodology—package and consume it as a **Model Bundle** (`adm guide modeling bundle`).

### Bundle Layout

Every bundle is a self-contained, English-default `adm` model root (passing `adm --root <bundle> check` with 0 errors) plus open-world sharing files:

```text
<bundle-dir>/
├── .adm/               # Required: host-/provider-neutral model.adm, optional skills/ & scripts/
├── adm_instances/      # Optional: durable, time-invariant domain knowledge ONLY
├── README.md           # Required: when to use/not use, core principles, adaptation guide, contents
├── bundle.yaml         # Required when publishing: version, adm SemVer range, license, optional metadata
├── CHANGELOG.md        # Recommended when publishing: semantic changes & upgrade notes
├── adapters/           # Optional: host, provider, or external-tool binding recipes
└── examples/           # Optional: sample instances and seed templates (outside closed world)
```

Exclude `.admaware` and `.adm/index.db` from published bundles, and never duplicate `model` name/title/summary in `bundle.yaml`.

### Authoring and Adopting Discipline

- **Authoring (Four Stages)**:
  1. Confirm the capability actually needs tracked `Entity` / standing rules (otherwise ship a plain Skill, not a bundle).
  2. Extract from a live model (replacing cross-axis `ref`s with minimal documented seam stubs and stripping local paths/secrets) or deconstruct an external skill pack into four buckets (*tracked subjects*, *standing rules*, *on-demand craft*, *tool bindings*)—writing standing rules into `.adm/model.adm` first.
  3. Run the **standing-rule leak check**: if a consumer drops optional skills and keeps only `.adm/model.adm`, core principles must still hold.
  4. Pass three gates before publishing: mechanical `adm check` (including overlaying `examples/` onto a scratch copy), a **blank-slate brief walkthrough** (reading only `adm brief` and `adm model` without `README.md` or skill bodies), and Work Closure subtraction.
- **Adopting (Five Stages)**:
  1. Pick the mode that fits your work: **whole bootstrap**, **semantic graft** into an existing model, or **standalone model + `.admaware`**.
  2. Screen overlaps, replace seam stubs with your existing Entities, reconcile policy conflicts, and filter out wrong-phase or wrong-stack activities.
  3. Translate declarations into your domain's ubiquitous language, tune storage media, apply matching `adapters/`, and treat `examples/` strictly as reference—never blind-copying sample records into `adm_instances/`.
  4. Decide explicitly on backfill, run a subtraction pass, and verify `adm check` (0 errors).
  5. Keep the adopted model independent (no forced bundle-tracking metadata inside `.adm/`); apply future upstream releases selectively from `CHANGELOG.md` diffs via `adm guide modeling revision`.

For the full authoring and adoption workflow, run `adm guide modeling bundle`.
