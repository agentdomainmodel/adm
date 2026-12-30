# Core Concepts

`adm` (Agent Domain Model) is built on a compact, mutually exclusive, collectively exhaustive (MECE) set of **21 concepts**. Rather than inventing arbitrary abstractions, `adm` adapts **Domain-Driven Design (DDD)** to the constraints of a stateless autonomous agent operating directly on a workspace with a finite context window.

This guide defines each concept, its boundaries, and the invariant principles that hold across `adm v0.3`.

---

## Part I. Foundations

### 1. `adm` (Agent Domain Model)

`adm` is a standalone domain model engine that enables long-running delegation to autonomous agents by **modeling the work itself**—its vocabulary, boundaries, rules, and activities—rather than accumulating memories and retrieving them by similarity.

- **Analogy to `git`**: `git` manages file history across time for deterministic programming; `adm` manages meaning, identity, relationships, and consistency across sessions for semantic work.
- **Why model the work instead of storing memory?**
  1. **Portable expertise**: A domain model has value even with zero instances. Because agents read the model directly without compiling it into application code, the model itself is an executable, portable artifact.
  2. **Consistent judgment over probabilistic recall**: Closed boundaries, invariants, and policies produce an agent that acts by the same criteria on every entry path, not merely one that remembers similar anecdotes.
  3. **Visible friction and safe refactoring**: Closed slots expose exceptions and shifted reality immediately instead of letting them vanish into prose; structural tracking makes evolution safe.
  4. **Transparent human–agent alignment**: Both humans and agents inspect and revise the same plain-text domain declarations.
  5. **Single source of truth**: Validation, progressive context projection, human UIs, and gradual prose-to-code automation all derive from one model.
- **Three consumers, one environment-agnostic model**: `adm` drives three consumers unidirectionally from the same canonical data—the **autonomous agent**, the **human**, and **host applications / viewers**—while the model itself remains oblivious to the runtime, host UI, or neighboring models.

#### What `adm` Is Not

| Nearby system | How `adm` differs |
|---|---|
| **Agent memory / RAG / knowledge graphs** | Does not pile up conversation fragments for similarity recall. Declares closed vocabulary, boundaries, and rules *first*, then records only settled present state. |
| **Flat prompt / skill files (`AGENTS.md`, `CLAUDE.md`)** | Not unstructured markdown instructions. Provides typed structure, referential integrity, validation, and scope-bounded context loading. |
| **Agent runtimes / workflow orchestrators** | Does not call LLMs, manage tool permissions, schedule tasks, or route between agents. Runs as an independent local engine inside any runtime or host. |
| **Database schemas / ORMs / API specs** | Does not demote natural language to comments. Treats natural language as first-class executable meaning and uses deterministic structure only where machine guarantees pay off. |

---

### 2. Domain Model (`model`)

A **domain model** is both (a) a coherent system of declarations—subjects, boundaries, rules, and activities—expressed in one **Ubiquitous Language** (*Bounded Context*) for a single unit of work, and (b) the independent **fate unit (model root)** bundling those declarations with their built-in instances.

- **Two perspectives, clear terminology**: Use *domain model* in external and AI-adjacent contexts (to distinguish it from LLM neural weights); use `model` in declaration syntax and internal keywords.
- **Model vs. Instance**: Separate *how the work operates* (the model) from *what the work creates and tracks one by one* (instances). Observations, design decisions, accumulated knowledge, and mutable singleton state are **instances**, not declarations.
- **Single-model write boundary**: Because `adm` has no write gate, rules only work when they are in view. A model and its instances are written *only while performing that model's work*, with its model-wide and Entity policies loaded. Never edit another model's files while working inside a different model.
- **Self-contained fate unit**: Each model stands alone. Its declarations never depend on names in another model, and it has no awareness of downstream readers.

---

### 3. Instance

An **instance** is the **settled present state** of one individual subject belonging to a declared `Entity`. It is a logical unit independent of physical storage—a single YAML/Markdown file, a line in a JSONL file, or a record in an external system.

- **Settled present only**: Never append changelogs, historical values, unconfirmed guesses, or in-progress memos. When a confirmed fact changes, replace the value as a whole; leave history to version control (`git`) or the underlying store. If individual events must be audited one by one (e.g., payments, inspections), model them as their own `Entity`.
- **Declaration-dependent meaning**: An instance cannot be interpreted or written reliably without its Entity declaration.
- **Stable identity & non-deletion**: Do not delete referenced or externally cited instances—transition them to a closed status instead. When a previously cited claim or decision is overturned, create a new superseding instance rather than silently mutating the old one's meaning.

---

### 4. Closed World & Model Isolation

Workspaces are inherently open: live tasks, exploration, real-world artifacts, and neighboring models always coexist alongside structured work. `adm` neither locks down the entire workspace nor abandons structure—it draws a sharp boundary around what the model declares and enforces strict meaning and consistency isolation.

- **Closed World**: Everything declared by this model and its instances (including instances backed by `external` stores).
- **Closed Places**: Physical locations inside the model root whose layout and format `adm` inspects directly (`.adm/model.adm`, `adm_instances/`, or declared `repository` `path` locations). Stray files and undeclared keys are rejected here.
- **Three distinct realms outside the model** (never lumped together as an undifferentiated remainder):
  1. **Open World**: The ephemeral, temporal working space of in-flight progress, waiting states, exploration, and temporary working artifacts.
  2. **Reality / Real-World Subjects**: Permanent targets that the work acts on—codebases, canonical product docs, servers, external systems, physical devices. Representing and pointing to permanent real-world subjects via `Entity` or `Repository` is **not** a reverse dependency.
  3. **Other Models**: Independent closed worlds belonging to other units of work. They are outside this model, yet not part of this model's open world.
- **One-way dependency**: Open-world artifacts and host tools may freely read and cite the model; the model and its instances **never** depend on the ephemeral open world or on another model's internals. Clearing finished open-world scaffolding must leave the closed model completely intact.

---

### 5. Open World

The **Open World** is not merely the set complement of the closed model—it is the positive, live, temporal working realm that remains necessary even when a model achieves 100% **Work Closure**.

- **Two essential axes**:
  1. **Flow & Handoff (Work in Motion)**: Finite execution trajectories moving confirmed state from A to B across stateless sessions—active progress and ownership, external or decision waiting states, cross-session handoffs, and temporary working artifacts/workspaces that dissolve once the effort closes.
  2. **Exploration & Margin**: Pre-conceptual, unsettled space—open questions, hypotheses, investigation notes, rough comparisons, and genuine early discovery before patterns crystallize.
- **What the Open World is NOT**:
  - **Not permanent Reality / Subjects**: Source code, canonical product documentation, and external systems are durable subjects of the work, not throwaway scratch.
  - **Not Host & Harness**: Session wiring, runtime constraints, and open-world operating contracts are persistent meta-infrastructure, not ephemeral working notes.
  - **Not Work Unclosure (False Openness)**: Leaving standing core judgments, baselines, or recurring decisions outside the model is missing Work Closure, not healthy openness.
  - **Not domain event/history Entities**: Occurrences the domain itself audits, compares, or tracks permanently (payments, releases, benchmark runs) belong in closed Entities—not open-world logs.
- **Safety valve, soil, and convergence**: The open world protects settled state from unverified noise (**safety valve**), incubates recurring patterns until they graduate into the closed model (**soil**), and converges back into the closed world (confirmed facts settle into instances immediately; finished scaffolding is cleaned up). `adm` core does not prescribe a fixed open-world tool or folder schema—how the open world is organized and discovered across sessions belongs to **Host & Harness**.

---

### 6. Host & Harness

**Host & Harness** is the persistent meta-operating layer wrapping the passive `adm` engine so stateless agents can actually operate across sessions. A **Host** is the runtime or application environment where the agent lives; a **Harness** is the wiring, runtime boundary, and operating contract connecting the agent, `adm`, and the open world inside that host.

- **Four universal responsibilities** (independent of any specific host product):
  1. **Session context assembly & continuity**: Inject `adm prompt` (Layer 0) and `adm brief` (Layer 1) on session start, resume, and compaction, alongside any open-world discovery signal, without copying `adm` rules into static host prose.
  2. **Open-world operating mechanics**: Establish how stateless sessions discover in-flight and waiting work, isolate and clean up temporary scaffolding, and converge confirmed facts into the closed world—either via native host tools or via an agreed workspace contract over existing tools (issue trackers, PRs, branches, local work areas).
  3. **Runtime & environment boundary (thin, closed harness contract)**: Keep agent- or runtime-specific constraints (shell/sandbox limits, concurrency hygiene, open-world conventions) outside `.adm/model.adm` inside a thin, disciplined harness contract (`AGENTS.md`, `CLAUDE.md`, host rules) that never regresses into a prose memory pad or domain-fact duplicate.
  4. **Engine lifecycle & human mediation**: Align `adm` binary and contract versions, optionally project `adm ir` / `adm schema` into human-facing UIs, and orchestrate safe agent-led upgrades (`adm guide upgrade`).
- **Symmetry between Dedicated Hosts and General Hosts**: Both fulfill the exact same four responsibilities—dedicated hosts embed `adm` alongside native open-world tools and UIs (plus optional host-specific extensions such as scheduling or multi-agent routing), while general-purpose coding agents pair an official host plugin (automatic session wiring + workspace adoption/harness-alignment skill) with a workspace-agreed closed harness contract.
- **Domain vs. Harness litmus test**: Ask *"Would this rule or fact still hold if we switched agents or handed the work to a human?"* If yes, it belongs in the closed domain model; only runtime- and open-world-mechanics-specific rules belong in the harness.

---

### 7. Work Closure

**Declaration closure is not work closure.** A model can pass `adm check` with zero errors while the actual work stays open outside it—relying on general common sense, verbal reminders, ad-hoc notes, or code folders.

**Work Closure** is the state in which a model's purpose, ownership boundaries, core judgments, state progressions, and standing baselines actually close inside the model so a blank session can perform routine work by this domain's criteria and feel friction at the boundary when reality shifts.

#### Three Faces of Unclosed Work

1. **Archive-only unclosure**: Real decisions and procedures happen outside by improvisation; the model only logs after-the-fact outcomes.
2. **Porous unclosure**: Broad Policies or Services are declared, but the concrete subjects, baselines, exceptions, or reusable means they depend on are absent from the model.
3. **Drifted unclosure**: The model once closed the work, but the work's purpose or scale shifted outside the original frame so real work bypasses the model without friction.

#### Four Diagnostic Questions

1. **Purpose & ownership**: Does `model summary` close concrete outcomes and boundaries, or merely name a broad topic?
2. **Core loop & baselines**: Are the judgments, state transitions, baselines, and exceptions that Policies and activities rely on actually closed in model slots?
3. **Blank-session self-sufficiency**: Can a stateless session reading only this model (and its `.admaware` targets) execute routine requests without verbal rescue?
4. **Boundary friction**: When reality shifts or an exception arrives, does it collide with a closed boundary—or slip past with zero errors?

Closure is not rigidity or bloat; a small model with zero activities can be completely closed if its core loop lives inside it.

---

## Part II. Structural Elements

### 8. `Entity`

An **`Entity`** is a kind of subject established by the work. Its boundary is defined not by physical objects in the world, but by **what this unit of work is responsible for distinguishing and tracking over time (Identity)**.

- **Identity over physical objects**: One physical server can correspond to different Entities across different models (*Equipment* for asset management, *Security Target* for auditing, *Hosted Service* for operations). Physical things have no single model owner; each model owns its own domain subjects.
- **Natural-language identity across unstructured input**: Real-world inputs arrive as emails, chat messages, or ambiguous descriptions (*"that hotel in Namba"*). Every Entity therefore requires an explicit `identity` criterion covering three lenses (writing only what an agent could genuinely get wrong):
  1. **Qualification (in vs. out)**: What qualifies and what nearby non-examples are excluded.
  2. **Unit (one vs. two)**: What bundles into one instance and where to split.
  3. **Continuity (update vs. new)**: Which changes update the same instance and which create a new one.
  - Define `identity` in its own terms without naming other Entities in the model.
- **Gateway for rules, activities, and real-world action**: "Dealing with an Entity" includes not only editing its records, but also acting on the real-world thing it represents (editing a code repository, operating a server, interacting with an external account). Its Policies and activities govern that work too.
- **Immutable logical identifier**: An instance `id` is unique within its Entity (including closed instances), decoupled from display names and storage media, and stable across lossless built-in media switches.

---

### 9. Field & Value

A **Field** is a closed semantic contract slot opened by an `Entity` so natural language stays convergent instead of drifting into unbounded prose. A **Value** occupies that slot and describes what the subject is like right now, with no independent identity.

- **Natural language first**: Default to `text`. Raise structure (`number`, `date`, `choice`, `group`, `many`, `ref`) only when deterministic guarantees—numeric/date comparison, sorting, range queries, referential integrity, or model-evolution signals—justify the permanent maintenance cost.
- **Three axes of a field contract (`description`)**:
  1. **Meaning**: What property of the Entity this slot represents.
  2. **Writing convention**: Authoritative source, format, tone, and hard-constraint vs. preference distinction.
  3. **Boundary**: Nearby facts explicitly excluded from this slot.
- **Whole-value replacement (anti-append-only discipline)**: Inheriting DDD's `Value Object` discipline, values are conceptually whole and replaced rather than appended to. Slice fields by **what changes together**—splitting coupled facts invites drift, while lumping independent properties causes unnecessary rewrites.
- **Closed `choice` as an evolution signal**: Use `choice` when an unseen value should trigger a review of the model, rules, and existing instances (also used instead of raw booleans so domain terminology and future branches stay natural). Never close open-ended real-world variety out of habit.
- **No separate shared Value Object types, no default values, no derived/metadata fields**: Machine-known timestamps (`mtime`) stay in read-only metadata, derived counts/totals are queried rather than cached, and per-instance preferences belong in fields—not in `Policy`.

---

### 10. `Aggregate`

An **`Aggregate`** is the **minimum boundary of immediate consistency and context visibility**—the stopping line in a web of relationships stating: *"Reading inside this boundary is sufficient to judge and safely edit consistency right now."*

- **Single entry point (`root` `Entity`)**: Every Aggregate has one `root` `Entity` that owns its `repository`, `invariant`s, `policy` rules, `spec`s, and `method`s. A standalone root is the smallest Aggregate.
- **Child Entities**: Zero or more nested Entities owned by the root, carrying only local identity, fields, and optional deeper children, sharing the root's lifecycle and storage medium.
- **Not a convenience folder or DB lock**: "Wanting to view things together" is never a reason to nest. Draw boundaries using four questions:
  1. Must an immediate invariant hold across both at all times? *(Yes → same Aggregate)*
  2. Do other subjects look up or reference the inner object directly? *(Yes → separate root)*
  3. Does its identity have meaning outside the parent? *(Yes → separate root)*
  4. Does it disappear if the parent disappears? *(No → separate root)*
- **Cross-Aggregate consistency**: Constraints spanning separate Aggregates cannot be guaranteed instantaneously due to real-world lag or external confirmation. Reconcile related Aggregates right after editing (guided by `adm check <addr>`), or track external follow-ups in the open world.

---

### 11. `Repository`

A **`Repository`** defines **where an Aggregate's instances live and how they are retrieved, queried, and persisted**. `adm` decouples domain meaning from storage mechanics while exposing each medium's real trade-offs honestly.

- **Four media via three sequential decisions**:
  1. **Built-in text file vs. `external`**: Choose built-in files (`yaml`, `markdown`, `jsonl`) for git branching/merging, full-scan `adm check`, cross-cutting `adm search`, and reverse-reference indexing. Choose `external` for third-party systems (email, SaaS, external DBs, raw file folders) or self-managed databases (SQLite, Postgres) required by scale, transactions, or shared external apps.
  2. **Per-instance file vs. collection file**: Choose `yaml`/`markdown` for individual cards/documents with clean concurrent git merges; choose `jsonl` for high-volume flat structured records.
  3. **Structured card vs. long-form prose**: Choose `yaml` to keep unstructured prose closed; choose `markdown` when multi-paragraph narrative, subheadings, tables, or code blocks are central to the root.
- **Two flavors of `external`**:
  - *Third-party source of truth*: You do not own its schema or lifecycle—omit child Entities and `invariant`s; project only what `op get` returns.
  - *Self-managed database*: You own schema and consistency—declare full fields, child Entities, and `invariant`s, keep the DB file outside `adm_instances/`, and return canonical Aggregate JSON from `op get`.
- **Store-level I/O only (`op`)**: `Repository` handles pure retrieval and (for writable `external` stores) store-level persistence—never domain workflow logic. Built-in media are edited directly with standard file tools and never need write `op`s.
- **No write gate**: `adm` never monopolizes writes; changes made via standard editors or external applications remain authoritative, and consistency is guarded by post-hoc `adm check`.
- **Instance attachments**: Binary artifacts, deliverables, or huge raw sources owned by a single instance live in `<id>/` beside the instance—not as separate Repositories.

---

### 12. `Reference`

A **`Reference`** (`ref`) is a **constrained, unidirectional, intra-model structural dependency** pointing from one `Entity` to a `root` `Entity` via its immutable address (`<Entity>/<id>`).

- **Live dependency vs. prose mention**: Ask *"If the target changes or disappears, does this statement become false or require reconciliation?"* If yes, declare `ref` (otherwise a prose mention becomes an untracked *ghost reference*). If it is merely historical background, plain prose is fine.
- **Root-only, unidirectional, type-level acyclic**:
  - `ref` targets root Entities only (protecting the Aggregate entry gateway).
  - Declare `ref` only on the side where the relationship belongs to its meaning; query the inverse with `adm search --ref-to` or `adm check <addr>`.
  - Distinct Entity types must form a DAG (no cross-type cycles). Self-references are permitted for directional hierarchies or supersession (`supersedes`), with instance-level acyclicity enforced by meaning/`Invariant`.
  - Use closed unions (`ref A | B`) only when multiple roots fill the **same closed role**—never create a catch-all `related` slot.
- **Strictly intra-model**: A `Reference` promises reverse-reference tracking and reconciliation when the target changes. Because independent models evolve without knowing who reads them, `ref` never crosses models; to cite a target in another model, store its address as a plain `text` value and use `Awareness` for visibility.
- **Honest medium asymmetry**: References between built-in media have full integrity checks and reverse-reference indexing. References *to* an `external` Entity can be checked on demand (`--check-external`), whereas references *originating inside* an `external` Entity are not scanned or reverse-indexed.

---

## Part III. Rules, Activities, Verification & Visibility

### 13. `Invariant`

An **`Invariant`** is a natural-language statement of consistency that **must hold at all times within one `Aggregate`**, regardless of state.

- **Contradiction vs. policy choice**: Ask *"If this fails in a record, is it a real-world exception or a contradiction in the record itself?"* A contradiction is an `Invariant` (rare); a domain rule that reality can violate is a `Policy`.
- **Declarative state, not procedure**: State *what must be true*, not *how to fix it*. Do not duplicate machine-checked format rules (required fields, types, valid choices, target existence).
- **Agent judges meaning, engine surfaces visibility**: `Invariant`s have no executable predicate code. Instead, `adm check <Entity>/<id>` displays every `Invariant` immediately after edits so the agent verifies them and refuses to leave broken contradictions behind.

---

### 14. `Policy`

A **`Policy`** is an intentional **principle of action and judgment** chosen by the domain to achieve its goals—combining a one-line `summary`, a concrete `rule`, and its `rationale` so agents can handle unstated edge cases consistently.

- **Guides action, never blocks recording facts**: If reality violated a `Policy`, record the fact truthfully; `Policy` governs how the agent acts and decides going forward (including on external real-world targets like code repos or servers).
- **Two scopes only (placement = visibility)**:
  1. **Model-wide `policy`** (inside `model { … }`): Loaded in full in every `adm brief`. Reserve strictly for principles governing the entire model or spanning multiple Entities.
  2. **Entity-scoped `policy`** (inside a root `entity { … }`): Shown only as a `(title)` signpost in `adm brief`, and expanded in full when opening `adm model <Entity>`. Title it as the gist of the rule (*"Confirm before paying"*), not a bare noun (*"Payment"*).
- **Per-instance rules are field values**: A preference or threshold that varies per instance belongs in a field on that instance, not in a `Policy`.

---

### 15. `Specification`

A **`Specification`** (`spec`) is a **named true/false classification criterion** for a single root `Entity`, serving as a single source of truth shared across Policies, References, queries, and activities.

- **Classifies without prescribing action**: A `spec` answers *"does this instance qualify?"*; callers (`Policy`, activities) decide what to do with qualifying instances. Never cache a specification's result as a derived status field.
- **100% fidelity rule for `where`**: The natural-language `criteria` is primary. Attach a deterministic `where` block **only when the machine predicate matches `criteria` with 100% fidelity**—never approximate subjective judgment, current time, cross-Entity checks, OR logic, or universal quantifiers with a partial `where` filter.

---

### 16. Activities (`Method` & `Service`)

An **Activity** is an established, repeatable procedure unique to this domain that must be performed to the same standard across sessions. Activities split along **scope** and share three **forms**:

- **Scope (placement = visibility)**:
  - **`Method`** (inside a root `entity`): Operates on **one already-identified Aggregate instance** (and its children); visible when working with that Entity.
  - **`Service`** (top-level): Spans **multiple Aggregates**, or interprets external input to create/match/update instances; visible in `adm brief`.
  - *(Pure store-level I/O without domain judgment belongs in `Repository` `op`, not in `Method` or `Service`.)*
- **Forms**:
  1. **Prose (`description`)**: Short procedure (≤10 lines) executed directly by the agent.
  2. **Command (`run` + optional `description`)**: Single deterministic command/script invoked via `adm run`.
  3. **Skill (`skill`)**: Longer or branching workflow (`SKILL.md` plus optional step helper scripts) loaded on demand.
- **Thin, stateless, prose-to-code**: Keep standing rules in `Policy` and reference them by name rather than duplicating them inside procedures. Activities hold no ongoing workflow state. Start in prose and extract deterministic fragments to scripts only after inputs and outputs stabilize.

---

### 17. Check (`adm check`)

**Check** compares declarations and instances against the model's explicit promises so discrepancies cannot accumulate silently—creating an **explicit stopping point for an executor that does not naturally halt**.

- **Why a stopping point is needed**: Deterministic programs crash on type mismatches; language models smoothly paper over gaps and keep going. `adm check` surfaces breakage deliberately.
- **Two halves of a complete check**:
  1. **Deterministic format check (engine)**: Three layers—declaration syntax/structure, instance format/types/closed places, and cross-instance references/awareness.
  2. **Semantic check (agent)**: Verifying every listed `Invariant` by meaning and reconciling outgoing/incoming `References` across Aggregates.
- **Honest scope (no false completeness)**: "0 errors" means only *"within everything inspected, format promises held."* Unreadable folders, symlinked paths, unparsed cards, invalid values, and unscanned external stores are reported explicitly as **unverified (`Note`)**—never mistaken for zero matches or a clean bill of health.
- **A discrepancy is a question, not a verdict**: When a check fails, ask whether the *record* is wrong or the *model* is too narrow—never invent guessed values just to make `adm check` pass.

---

### 18. Progressive Context

**Progressive Context** projects a domain model across **five conceptual layers** with distinct triggers and bounded cost scales, ensuring an agent sees everything required for the current judgment without drowning in the full workspace:

| Layer | Name | Trigger & Cost Scale | Primary Surface |
|---|---|---|---|
| **Layer 0** | **Rules** | Static session baseline (small fixed cost) + on-demand modeling/upgrade guides | `adm prompt`, `adm guide` |
| **Layer 1** | **Entry** | Session start: model identity, top-level map, model-wide Policies, Awareness outline (scales with top-level horizon only) | `adm brief` |
| **Layer 2** | **Declaration** | Before acting on an Entity or its real-world target (once per session, one Entity at a time): verbatim source, rules, refs, template | `adm model <Entity>` |
| **Layer 3** | **Instance** | Targeted cross-cutting queries, depth-1 Aggregate reads, post-edit invariants & live refs (scales with selected records × depth) | `adm search`, `adm read`, `adm check <addr>` |
| **Layer 4** | **Activity** | Only when invoking a specific procedure (purpose/trigger visible earlier; steps opened on demand) | `SKILL.md`, `adm run` |

- **Current layer + signposts to the next**: Each layer hides deeper detail while surfacing clear signposts (Entity policy titles, method titles, instance counts, deeper children, attachments, guide triggers) so nothing sits in a blind spot.
- **Verbatim source vs. computed facts**: Declarations are shown verbatim with file/line origins; engine-computed summaries and notes are visually separated (`→`) so author intent is never distorted by lossy summarization.

---

## Part IV. Cross-Model Boundaries & Evolution

### 19. Awareness (`.admaware` & `--root`)

**Awareness** provides **read-only, uncoupled cross-model visibility**: placing a root `Entity` or root instance from another model into your session's sightline without importing its declarations or creating structural coupling.

- **Outside declarations**: Listed in a model-root `.admaware` file (`<model-path> <Entity | Entity/id>`). Because `.admaware` describes local environment surroundings rather than domain mechanics, it does not travel when a model is ported elsewhere.
- **Read-only and uncoupled**: Source models do not know who observes them, source `Model Policies` and Entity policy/method signposts are never pulled into the observer's brief, and unreadable/missing targets degrade to warnings—never blocking validation. Inspect aware targets symmetrically with `adm --root <path> model` or `adm --root <path> read`.
- **Three-step cross-model ladder**:
  1. Need only to read and consult the other model's target? → **Awareness only** (`.admaware` + `adm --root`).
  2. Need to record a pointer to it inside one of your instances? → Store its address as a **`text` field value** (and optionally keep `.admaware` for brief visibility).
  3. Need your own attributes, rules, lifecycle, or `ref`s for it? → Declare a **local `Entity`** in this model.

---

### 20. Model Evolution & Revision

**Evolution** is the bidirectional movement of a model over time as domain understanding deepens and reality shifts; **Revision** is safely crossing from an old declaration to a new one when live instances and commitments already exist.

- **Single-loop vs. Double-loop**: Routine work runs *inside* the model (single-loop). When reality clashes with declarations, work gravity shifts, standing baselines leak into the open world, or the user repeatedly steers the same boundary, surface an **evolution signal** and step up to double-loop modeling rather than patching silently or forcing workarounds.
- **Bold on backbone, strict on detail slots**: Zero deployment cost creates an inverse trap—micro-accretion (adding "just one more field") feels free, while backbone redesign feels scary. Healthy evolution enforces strict pruning on individual slots and rules, while boldly redesigning backbones when Work Closure breaks.
- **Bidirectional movement**: Subtraction (dropping unused slots/rules, relaxing over-typed fields to `text`, demoting Entities to fields, returning premature scripts to prose) is an equal half of evolution alongside growth.
- **Classified by retroactive meaning change**: Even a zero-syntax-change edit to `identity`, `description`, `criteria`, or `Policy` can silently reinterpret every existing instance (**silent semantic revision**). Classify every change by whether even one existing instance reads differently before and after.
- **Target model first & honest migration**: Design the right target model without warping it for legacy shapes, inspect blast radius with `adm impact`, align with the user, cross via **`Expand → Reconstruct Meaning → Contract`**, and handle non-fitting legacy records honestly (archive outside the model or drop explicitly—never fabricate guessed values).

---

### 21. Model Bundle

A **Model Bundle** is the portable distribution unit for sharing a domain capability across people or workspaces: a **self-contained, host-neutral `adm` domain model** (the model layer) paired with an **open-world distribution layer** (package metadata and sharing guidance) that helps humans and agents evaluate fit and adopt or adapt the model.

- **`adm` core stays bundle-agnostic**: Even a small single-axis bundle meant for partial grafting is simply a valid `adm` model root with a `model` block so `adm --root <bundle> check` (0 errors) and `adm --root <bundle> brief` work directly without a special fragment format (local `.admaware` is excluded from distribution, and `adm` keeps its derived index outside the model root so running `check` or `brief` never dirties the bundle directory). Packaging manifests, submission metadata, and authoring/adoption workflows belong to the distribution layer (such as `adm hub`), not the `adm` engine.
- **Three kinds of companion data**:
  1. **`external` sources**: Declared via `repository external` + `.adm/scripts/` using environment variables, never hardcoded secrets or paths.
  2. **Built-in instances (`adm_instances/`)**: Only instances that remain valid across environments and over time alongside the bundle—never time-decaying observations or live inventories. Carrying built-in instances is a domain-shape difference, not a separate "knowledge" bundle kind.
  3. **Seeds and reference examples**: Kept outside `adm_instances/` in the open world so a blind copy cannot make an agent mistake sample data for settled facts.
- **Semantic adoption, not file copy**: Adopting a bundle means deciding between whole bootstrap, semantic grafting into an existing model, or standalone model + `.admaware` awareness—screening overlapping Entities and seam stubs, translating into your domain language, and adapting media/rules. Once adopted, the model belongs to your domain; upstream updates are applied selectively by meaning rather than overwriting files.
