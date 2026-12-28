# `adm` Domain Modeling Judgment

This reference covers element-level boundaries and agent-specific DDD judgments when designing or tuning an `adm` model. For macro work closure, model reviews, and splitting models, see `adm guide modeling evolution`; for revising models with existing instances, see `adm guide modeling revision`.

---

## 0. Essence and Dialogue

- **Question inertia**: Existing folders, spreadsheets, notes, or prior declarations show *how the work happened to be handled*, not necessarily *what the domain fundamentally is*. Step back to the core purpose, distinctions, and decisions before shaping concepts.
- **Think in DDD; speak in the user's work**: Use the criteria in this guide (`Entity`, `Aggregate`, `Invariant`, `Policy`) only as an internal lens to spot gaps; ask the user about concrete work situations in their own language and validate proposals with concrete examples.

---

## 1. Entity vs Field

Promote a concept to an **`Entity`** if either answer is "yes" (when unsure, start with a field):

- **Distinction**: If two things have identical attributes, must they still be counted separately (e.g., two purchase orders with the same items and quantities)?
- **Continuity**: Even if attributes change or it appears in different external forms, must it be tracked as the same thing over time (e.g., a lodging booking whose dates change)?

**Two signals you missed an Entity**:
- You repeatedly copy the same bundle of attributes into multiple instances (e.g., corporate card details across orders → `CorporateCard` Entity).
- A relationship between two Entities carries its own facts or lifecycle (e.g., contract terms between a project and a vendor → `Engagement` Entity).

**Domain knowledge and decisions can be Entities**: Observations, architecture decisions, or known issues that you create, cite, revise, and supersede one by one are ordinary Entity instances—do not stuff growing instance-level knowledge into `.adm/model.adm`.

**Domain events, history, and measurement runs can be Entities**: "Settled present only" forbids appending change logs inside a standing Entity's fields—not modeling history itself. When the work tracks, compares, or audits individual occurrences (e.g., payments, inspections, A/B benchmark runs, release deployments), model each occurrence as an instance of its own Entity (often `jsonl` for high-volume flat records) rather than pushing it outside the model or into a prose changelog. Leave ephemeral session scratch notes in the open world.

**Single-instance targets are still Entities**: Even if there is currently only one repository or fiscal year, model its mutable state as an Entity instance rather than hardcoding it in declarations.

**Qualification to share one Entity kind** (if any answer is "no", split into distinct Entities):
1. Can you state its identity in one sentence without "or"?
2. Do most instances populate most of the same fields (not half-empty unions)?
3. Do rules apply cleanly across the whole kind without constant "except for…" clauses?

### Writing `summary` and `identity`

Every Entity—both root and child—requires both `summary` and `identity`. Keep their roles distinct and never repeat the same wording across `summary`, `identity`, and `policy`:

- **`summary`** (one line): What this thing is. Root summaries appear directly in `adm brief`.
- **`identity`** (1–2 sharp sentences, shown only in `adm model`): The decision line that stops a stateless agent from misjudging whether an input belongs here, merges into an existing instance, or starts a new one. Check three lenses when designing, **but omit what is already obvious from common sense—write only the lines an agent would actually get wrong**:
  1. **Unit (one vs two)**: What bundles into one instance and where to split. Keep it brief when the unit is obvious (e.g., a git repo or purchase order); **always state it explicitly for abstract knowledge, decision, or bundle Entities** instead of circular phrasing like *"one design decision"* (e.g., *"one independently reversible trade-off axis; bundle choices only when changing one breaks the premise of the others"*).
  2. **Exclusion (this vs nearby)**: Nearby things in this domain likely to be mistaken for an instance (e.g., unbooked lodging candidates, read-only consumer repos). Skip obvious non-examples.
  3. **Continuity (update vs new/retire)**: Only where change-vs-new is non-obvious or domain-specific (e.g., adjusting dates updates the booking, while cancelling and rebooking creates a new one; reversing a decision creates a new record and retires the old one).
  - **Self-check**: Cut any clause whose removal would not cause a real mistake; add a boundary if two ambiguous inputs could not be merged, split, or updated from this text alone.
- **Define identity in its own terms**: Write `summary` and `identity` **without naming other Entities in the model**. Naming other Entities creates hidden prose coupling that breaks when those Entities are renamed or split; leave relationships to `ref`.

---

## 2. Fields, Values, and Detail-Slot Self-Pruning

A field holds a value describing *what* an Entity is like right now (inheriting DDD's `Value Object` discipline of **conceptual whole** and **whole-value replacement**).

### Detail-Slot Self-Pruning Protocol (Strict Gate Against Micro-Accretion)

Even a plain `text` field looks free to add in `.adm`, yet every slot imposes permanent context cost, drift risk across overlapping slots, and coupling with scripts. Apply this four-step gate before proposing any field, `ref`, `choice`, or extra rule:

1. **Start minimal**: Draft each Entity with only the minimum slots required for its identity and core transitions. Never list "nice-to-have" candidates just to make a schema look thorough.
2. **Three-part pass test** (a candidate must pass all three to stay):
   - **Behavior delta**: Would removing this slot actually change a concrete judgment, branch, filter, or lookup? *(Never store derivable totals/counts, duplicates of another Entity's fields, or machine-managed timestamps—`adm` exposes file `mtime` as separate read-only metadata. Domain dates like order date or check-in date are fields.)*
   - **Level fit**: Is this a stable property of the Entity, rather than a temporary workflow step, current strategy, or one-off note?
   - **Non-overlap**: Is the same meaning absent from other fields, parent/child Entities, and standing rules?
3. **Output discipline (one-line justification)**: When proposing a new field, `ref`, or rule to the user, state in **one line** which concrete judgment, branch, filter, or lookup would change if it were absent. If you cannot write that concrete line, **cut the item before proposing it**.
4. **When uncertain, leave it out**: Never add a slot *"in case we need it later."* Because deployment cost is zero, adding a slot later when real need surfaces is cheap; carrying a speculative slot imposes permanent context and drift cost from day one.

**Slicing unit**: Values are replaced as a whole so settled-present prose never turns into a changelog. Slice fields by **what changes together**—splitting things that always change together causes drift; lumping things that change independently forces unnecessary rewrites.

### Choosing Field Types

Default to `text`. Choose a stricter type only when `adm`'s deterministic engine must compare, sort, range-filter, aggregate, or enforce structure:

| Type | When to use |
|---|---|
| `text` *(default)* | Prose, free-form names, amounts with currency (`"120,000 KRW"`), ambiguous ranges (`"10–15 people"`), partial/fuzzy dates (`"May 2026"`), or addresses pointing to targets in another model. |
| `number` | Machine numeric comparison, sorting, range queries, or aggregation (finite decimals; integers within `±2^53`). |
| `date` | Machine chronological comparison or range queries using strict ISO 8601 (`YYYY-MM-DD` or `YYYY-MM-DDTHH:MM...`). If prose or ambiguity mixes in, use `text`. |
| `choice` | Closed set of options where **a new unseen value is a signal to revisit the model, rules, and existing instances**. Also replaces booleans (use a two-option `choice` so users see domain terms and a third branch can be added cleanly later). Add sub-fields inside an option block when branches differ in structure. Never close open-ended real-world variety (brands, couriers) out of habit. |
| `group` | Structured multi-field value that forms one conceptual whole or contains `ref`/`choice` sub-fields. |
| `many` | Multiple homogeneous values read together with the instance. If a list grows too large to read at once and items need individual lookup, promote it to an Entity. |

### Writing Field `description` (Three Axes)

An agent already knows general concepts like dates and prices. Use `description` to state the three domain-specific axes:

1. **Meaning**: What property of the Entity this slot represents (e.g., total booking price including tax and service fees).
2. **Writing convention**: Authoritative source, format, tone, or must-vs-preference distinction (e.g., from the hotel confirmation email, with currency; distinguish hard constraints from preferences).
3. **Boundary (what does not go here)**: Nearby facts excluded from this slot (e.g., do not put current market room rates, cancellation terms, or open questions here).

---

## 3. Aggregate Boundaries and Depth

An **Aggregate** is the consistency and visibility boundary—everything checked together immediately under one root. Keep Aggregates small.

**Four boundary questions** ("wanting to view them together" is not a reason to nest):
1. Is there an **immediate consistency invariant** spanning both objects? → Yes favors one Aggregate.
2. Do other things **look up or reference** the inner object directly? → Yes requires a separate root Entity.
3. Does its identity **have meaning outside** the parent? → Yes requires a separate root Entity.
4. Does it **disappear if the root disappears**? → No requires a separate root Entity.

**Structural rules and depth guidance**:
- The **root is the sole entry point**: `repository`, `invariant`, `policy`, `spec`, and `method` live only on the root. Child Entities hold only `summary`, `identity`, fields, and nested child Entities.
- **No core depth cap, but aim for 0–1 layers**: `adm` supports arbitrary child nesting across all media, and `adm read` shows 1 layer at a time (`--depth 1`). In practice, keep Aggregates to **0–1 child layers**; before adding a 2nd child layer, check whether the inner layer should be a `group many` value or a separate root Entity with `ref`.
- **`markdown` `body` is root-only**: `repository markdown { body … }` only accepts single `text` fields on the root. If child Entities need long prose or deep nesting, use `yaml` or split the child into its own `markdown` root with `ref`.
- **Cross-Aggregate consistency is not an `Invariant`**: Reconcile related Aggregates right after editing (guided by `adm check <addr>`) or track follow-ups outside the model.

---

## 4. Repository and Storage Media

### When to Model an External Target as an Entity

Ask two questions for any external target (email, SaaS record, external DB, folder of PDFs, code repo):

1. **Can you retrieve it by identifier without searching (`op get`)?**
   - **Yes** → Model it as an `Entity` (`repository external` if you do not own its format, or a built-in file Entity if you store its attributes/path/status/rules locally, such as a tracked code repository or server).
   - **No** (requires ad-hoc browsing/searching every time) → Do not force an Entity; keep it as a `Service`. When manual retrieval later hardens into a reliable script with stable IDs, promote it to an Entity.

### Three-Step Medium Selection

Choose among the four media (`yaml`, `markdown`, `jsonl`, `external`) via three sequential questions—not a flat 4-way pick:

1. **Built-in text file in the model root vs outside store? → Built-in (`yaml`·`markdown`·`jsonl`) vs `external`**
   - Choose a **built-in file medium** for git branching/merging, full-scan `adm check`, cross-cutting `adm search`, and reverse references.
   - Choose **`external`** for outside systems (Gmail, Notion, company DB, raw PDF folders) or when scale/concurrency (tens of thousands of rows, frequent single-row `UPDATE`s, transactions, external app sharing) requires a dedicated DB like SQLite or Postgres.
   - **Git merge rule**: Self-managed binary DBs (`external` SQLite, etc.) do not merge across git branches. Anything that must move and merge alongside git branches belongs in a built-in file medium.
   - **Trade-off of `external`**: `adm` does not inspect internal rows—no full-scan `adm check`, no `adm search`, and no reverse-reference indexing for `ref`s originating *inside* an `external` Entity.

2. **One file per instance vs one file per Entity? → `yaml`·`markdown` vs `jsonl`**
   - Choose **per-instance files (`yaml`·`markdown`)** when instances are hand-edited individually, read as standalone cards/documents, or edited concurrently with minimal git conflicts.
   - Choose **`jsonl`** when instances are short, flat structured records accumulated in volume (dozens to tens of thousands) for append-heavy workflows, streaming scans, or `jq`/`adm search` aggregation.

3. **Structured card vs long-form prose? → `yaml` vs `markdown`**
   - Choose **`yaml`** for structured fields, nested groups/children, and short multi-line blocks (`|`). **Keeping the prose body closed prevents unstructured prose drift inside the model.**
   - Choose **`markdown`** when multi-paragraph narrative, subheadings (`###`), tables, or code blocks are the centerpiece of the root Entity.

### Two Flavors of `external`

`adm` does not distinguish ownership in syntax; apply judgment by who owns the source of truth:

- **Third-party source of truth** (Gmail, external SaaS, unmanaged PDF folders): You do not own its schema or lifecycle. Do not declare child Entities or `invariant`s; declare fields only for the projected subset `op get` returns (or omit fields so `op get` passes through).
- **Self-managed DB** (SQLite, Postgres you built for scale/transactions): You own the schema and consistency. Declare full fields, child Entities, and `invariant`s. If a SQLite file lives inside the model root, **keep it outside `adm_instances/`** (e.g., `data/store.db`) and have `op get` return the full Aggregate as canonical JSON so `adm read` and `adm check <addr>` preserve Aggregate visibility.

### `repository` Ops: Retrieval and Store-Level Persistence

`Repository` owns pure store-level I/O for one Entity's store—without domain workflow judgment:

- **Built-in media**: Standard file tools already persist plain-text files, and `adm read`/`adm search` handle standard lookup. Do not add write `op`s; add an `op` only for specialized queries or domain aggregations you reuse repeatedly.
- **Writable `external` stores** (especially self-managed DBs or writable external systems): Standard file editors cannot touch the store directly. Put store-level persistence `op`s (saving, upserting, deleting rows/records) alongside retrieval `op`s in `repository` so stateless sessions do not improvise connections, schemas, or transactions from scratch. `op get` is the only fixed engine contract (`adm read`/`adm check`); name all other query and persistence `op`s freely. Declaring persistence `op`s does not turn `adm` into a write gate—changes made by external apps or the store's own tools remain authoritative.

---

## 5. References Inside a Model vs Awareness Across Models

### Within One Model (`ref` vs Prose Mention)

- **`ref` is strictly intra-model, unidirectional, and acyclic** (self-reference allowed) and targets **root Entities only** (never child Entities). Put the `ref` on the side where the relationship is part of its meaning; read the reverse side via `adm search --ref-to` or `adm check <addr>`.
- **Closed role unions (`ref A | B`)**: Use `|` only when multiple root kinds fill the **same closed role** (e.g., `source ref Email | Invoice`). If roles differ, split into separate fields (`facts` vs `questions`). Never create a catch-all `related` field.
- **Reference vs prose mention test**: *"If the target changes or disappears, does this statement become false?"* Yes (live structural dependency) → declare `ref`. No (historical background) → prose mention is acceptable, unless it repeatedly serves as a decision basis.

### Relating to Targets in Another Model (`Awareness` Three-Step Ladder)

Models in `adm` are self-contained; `ref` never crosses models. When your work needs a target owned by another model, ask two sequential questions:

1. **Does this work need to record or manage any fact of its own about that target?**
   - **No** → **Awareness only**: list the other model's root `Entity` or root instance in `.admaware` and read it via `adm --root <path>` when working. Never copy the other model's facts into local instances.
2. **If yes, is that fact just a pointer from one of this model's Entities, or does it carry this work's own attributes, rules, or lifecycle?**
   - **Pointer only** → Store the external address as a **`text` field value** on your local Entity (and optionally list the source target in `.admaware` if you also want it visible in `adm brief`).
   - **Own attributes, rules, or lifecycle** → Declare a **local `Entity`** in this model (and connect via `repository external` if its source of truth is a non-`adm` store).

**Misalignment signals**: Wanting to attach this work's Policies to an aware target means you are missing a local `Entity`; wanting to edit an aware target directly means the edit belongs to that other model's work; copying the other target's facts into local instances means duplicating what Awareness already covers.

---

## 6. Rules: Invariant, Policy, Specification

Never bury standing domain rules inside `SKILL.md` procedures—any other path touching the Entity will miss them. Separate rules into three elements:

| Rule | Diagnostic question | Placement |
|---|---|---|
| **`Invariant`** | If broken, is the record itself a contradiction? *(Rare)* | Root Entity (`invariant` sentence stating the condition, not a procedure) |
| **`Policy`** | Is it a domain choice another team/user might set differently? | `model` block (model-wide) or inside one root `entity` block (Entity-scoped) — **two scopes only** |
| **`Specification`** | Does it classify whether an instance meets a named criterion without prescribing an action? | Root Entity (`spec`). Never cache the result as a field |

### Writing Good Policies

Every `policy` requires three distinct fields—do not repeat the same text across them:
- **`summary`**: One-line callout of the principle.
- **`rule`**: Concrete criterion—what to do, when, and how.
- **`rationale`**: Why this rule exists, so the agent can judge unstated edge cases.

The `(title)` of a Policy on an Entity is all the brief shows of it, as a signpost under that Entity on the map. Phrase it as the gist of the rule (`Confirm before paying`), not a bare topic (`Payment`), so a task that touches the rule catches the eye.

**Two Policy scopes only (`model` vs `entity`)**: Keep `model`-block Policies sparse—they are injected in full into **every session brief**. Put a rule inside `model { … }` when it genuinely governs the whole work (or spans multiple Entities); put a rule inside `entity { … }` when it applies to one Entity.

### `Specification` `where` Block

Add a `where` block to a `spec` **only when it captures 100% of `criteria`** without loss. Remember that nested `where` paths require their enclosing container (`group`, `choice` branch, `many` struct, or child `Entity`) to exist—if `criteria` needs OR logic, universal quantifiers ("all days…"), cross-element comparisons, or subjective judgment, leave `where` out and state it in `criteria` prose alone.

---

## 7. Activities: Repository vs Method vs Service

Activities separate along two orthogonal axes—**where they belong (scope)** and **how they are performed (form)**:

| Element | Scope | Location |
|---|---|---|
| **`Repository` `op`** | Pure store-level I/O on one Entity's store: retrieval, filtering, aggregation, and store-level persistence for writable `external` stores (no domain judgment or workflow) | `repository { op … }` |
| **`method`** | Established domain work on **one already-identified Aggregate instance** (including its child Entities); may call `repository` `op`s to persist changes | Root Entity (`method`) |
| **`Service`** | Domain work spanning **multiple Aggregates**, or interpreting external input to create/match/update instances | Top-level `service` |

All three share the same block syntax and choose one of three forms:
- **Prose (`description`)**: Short procedure (10 lines or fewer) the agent performs directly.
- **Command (`run` + optional `description`)**: A single deterministic command or script invoked via `adm run` (put standalone scripts in `.adm/scripts/`). Do not wrap a single command and short usage note in a Skill package just because it has a script.
- **Skill (`skill`)**: Long procedure (>10 lines), branching workflow, or multi-step helper scripts/reference files (put step helpers in `.adm/skills/<name>/scripts/`). `SKILL.md` owns the description and steps, so do not repeat `run` or `description` in `.adm/model.adm`.

- **Name by purpose and trigger, not mechanism**: Describe *when* and *why* to invoke the activity, not low-level implementation mechanics.
- **Do not duplicate standing rules**: Refer to Policies and Specifications by name inside `description` or `SKILL.md` instead of copying their rules.
- **Stateless**: Activities do not hold ongoing workflow state. Track in-progress work outside the model, or model auditable domain events as Entities.

---

## 8. Placement and Misalignment Signals

Place every new piece of information with three questions:
1. **Is this a thing the domain produces/tracks one by one, or how the domain works?** The former is an Entity instance (including domain knowledge, decisions, and auditable events or runs); only the latter belongs in `.adm/model.adm`.
2. **Does this rule/condition vary per instance?** If yes (e.g., this trip's dining budget), it is a field value on that instance, not a declaration.
3. **What is its scope in the declaration?** Single Aggregate → root Entity; cross-Aggregate or external input → `model`-block Policy or top-level Service; classification of one kind → `spec` on that root.

| Symptom | Likely misalignment | Fix |
|---|---|---|
| Same values copied into many instances | Missing Entity pressed into fields | Promote to Entity + `ref` |
| Changelogs, dated runs, or open memos piling up in a field | Missing event/history Entity, open-world work, or mixed change cycles | Keep settled present only: promote tracked occurrences to their own Entity (e.g., `jsonl`), move ephemeral WIP outside, or split fields |
| Closed instance points to ephemeral open-world notes or WIP files | Reversed dependency (closed world depending on open world) | Keep dependencies one-way (open → closed): promote standing criteria or tracked obligations to a closed Entity, or keep the link on the open-world side |
| Rules missed when approaching an Entity via another path | Standing rule buried in a Skill | Extract to `invariant` or `policy` (`entity` or `model` block) |
| Opening one instance pulls in unrelated details | Overly broad Aggregate or method | Shrink Aggregate or extract a `Service` |
| Policy accumulates per-instance exceptions | Instance-level preference put in declaration | Move to an instance field |
| `.adm/model.adm` grows every week with dated facts | Domain knowledge placed in declarations | Create an Entity and move entries to instances |
| Same external query or store-persistence CRUD copied across Skills or methods | Scattered store I/O mixed into domain activities | Consolidate pure store I/O into `repository` `op`s on the root Entity |

### Outside World and Attachments

Use files only for: (1) non-text/binary artifacts (PDFs, images, scripts, DBs), (2) files that are themselves deliverables (manuscripts, reports), or (3) huge immutable sources whose raw text would flood context (keep a summary in fields, store the raw file as an attachment). Never dump status or notes into stray markdown files.

Store instance-owned files in `<id>/` beside the instance (model-root-relative path in a field). If the file itself *is* the whole subject referenced across Entities, give it its own Entity (`repository markdown` or `external`) instead of hiding it as an attachment.
