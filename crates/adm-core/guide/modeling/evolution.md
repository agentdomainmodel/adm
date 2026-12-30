# Work Closure, Model Review, and Evolution

This guide governs the macro view of a model: whether the work itself is closed inside the model, how to establish a new model, how to audit an existing one without rubber-stamping it, how to grow and subtract symmetrically, and when to split models. For individual element design, see `adm guide modeling judgment`; for migrating existing instances or switching built-in media, see `adm guide modeling revision`.

---

## 1. Is the Work Closed Inside the Model? (`Work Closure`)

**Declaration closure is not work closure.** `adm` allows an open world outside declared places, so a model can pass `adm check` with 0 errors while the real work remains wide open in general knowledge, live state, ad-hoc notes, or code folders.

Closure has nothing to do with size or part count: a small model with zero activities can close its work completely, while a large model packed with Policies and Skills stays unclosed if the subjects, baselines, and states those rules depend on are missing.

### Three Faces of Unclosed Work

1. **Archive-only unclosure**: Real decisions and tools live outside in ad-hoc habits or scripts; the model holds only an after-the-fact log or reference shelf.
2. **Porous unclosure**: Broad responsibility, Policies, or Services are declared, but the concrete targets, baselines, exception states, or standing criteria they must check against are missing from the model—forcing every session back onto memory and improvisation.
3. **Drifted unclosure**: The model once closed the work, but the work's purpose, scale, or center of gravity moved outside the original frame so real work now bypasses the model without friction.

### Four Diagnostic Questions for Work Closure

Test any model—new or existing—against these four questions:

1. **Purpose and responsibility**: Does `model summary` merely label a broad topic (*"things related to X"*), or does it close what outcomes and boundaries this model actually owns?
2. **Core loop and baselines**: Are the work's core judgments, state transitions, and the exact targets, baselines, exceptions, and recurring means that declared Policies and activities rely on closed inside model slots?
3. **Blank-session self-sufficiency**: Could a stateless session with no prior memory read only this model (plus its `.admaware` targets) and carry out routine work using this domain's closed criteria rather than filling gaps from common sense or verbal reminders?
4. **Boundary friction**: When reality shifts or an exception/new demand arrives, does it collide with a closed boundary and surface—or does everything slip past with 0 errors? *(Closure is not rigidity; it is the foothold that makes evolution signals visible.)*

### Allowed Openness vs False Closure

Keeping **in-flight work** (active progress, waiting states, cross-session handoffs, temporary working artifacts) and **exploration** (open questions, hypotheses, drafts, genuine early discovery) in the open world is healthy, and permanent real-world subjects (codebases, canonical repository documents, external systems) belong to reality represented by Entities rather than open-world scratch. False closure happens when ongoing standing work keeps running while its core judgments, baselines, or recurring means remain outside the model—yet passing `adm check` makes the model look "healthy."

---

## 2. Starting a New Model and Active Crystallization

Modeling does not require waiting for work to repeat. Enter from whichever state you face:

- **Upfront backbone**: When the domain's purpose and standing rules are already visible (or the user wants order from day one), establish a lean backbone without inventing speculative detail fields.
- **Excavating messy ongoing work**: When stepping into scattered folders, spreadsheets, or habits, never copy the existing clutter. Excavate the underlying purpose, distinctions, and decisions in the user's language (*Knowledge Crunching*).
- **Emergent promotion**: Leave genuinely uncertain areas in the open world and promote concepts, rules, or procedures as real patterns settle.

**Crystallize actively from `model summary` downward**: Do not settle for a vague topic label in `model summary`. State the purpose and ownership boundary, run the four Work Closure questions to spot blank or porous axes, and propose targeted questions plus a minimal concrete backbone draft so the user can react to something sharp.

**Bootstrap**: `adm init` creates an empty `.adm/model.adm` (`adm brief` reports `no model declared yet`). Write the agreed `model` block and initial declarations, then verify with `adm check` and `adm brief`. `adm` stores its derived index outside the model root in the user cache directory and never writes into `.adm/` on read or check.

---

## 3. Double-Loop Model Review (Audit and Retrospective)

When the user asks to review, inspect, or reflect on a model—or when a mid-work evolution signal fires:

- **Hard rule**: Never inspect `.adm/model.adm` syntax alone and conclude *"the backbone fits well and `adm check` is clean."*
- **Cross-check three inputs together**:
  1. **`.adm/model.adm` (internal porous-unclosure check)**: Does every responsibility claimed in `model summary` have a closed place? Does any `Policy`, `Invariant`, or `Service` rely on targets, baselines, approved exceptions, or states that are not declared anywhere in the model?
  2. **Actual instance distribution**: Inspect live instances (`adm search --values`, `--count`, reading samples). Look for fields empty in >50% of instances, prose accumulating history or multi-topic bloat, identical bundles copied across instances, 0-instance declarations, or `choice` values under constant friction.
  3. **Open-world traces**: Inspect active workspace files, notes, READMEs, project-code scripts, and accumulated friction records. Look for standing constraints, recurring decisions, or reusable commands leaking outside the model.
- **Distinguish two levels before proposing edits**:
  - **Local tuning**: The backbone and Work Closure still hold; trim bloat, sharpen definitions, or fix local misalignment.
  - **Backbone redesign**: One or more Work Closure questions fail (archive-only, porous, or drifted unclosure) or the work's gravity has shifted. Do not treat the existing Entities as sacred—propose a clean target backbone first.
- **First-turn review discipline**:
  1. Surface concrete evidence of unclosure, internal gaps, instance skew, and open-world leakage first.
  2. Present targeted questions for any vague/porous axis alongside a concrete backbone direction draft so the user can align on direction *before* diving into field-level design (`judgment`) or migration (`revision`).

---

## 4. Bidirectional Evolution: Raising and Lowering

Healthy evolution moves in **both** directions. Subtraction is an equal half of evolution, not an afterthought.

### Raising (Growth)

| Movement | Signal | Action |
|---|---|---|
| **Open world → Model** | Ad-hoc notes, baselines, or repeated steps settle into standing work | Promote tracked subjects to `Entity`, repeated procedures to `method`/`service`, and move facts into instances. |
| **Field → `Entity`** | A value needs its own identity, lifecycle, or cross-Entity references | Promote to a root `Entity` and replace the old field with `ref`. |
| **Implicit judgment → Rule** | You repeatedly explain or brake the same distinction or constraint | Declare a `spec` (classification), `policy` (standing principle with `rationale`), or `invariant` (consistency condition). |
| **Prose → Code** *(always last)* | Inputs and outputs of a procedure have stabilized into a purely mechanical step | Extract a script following `adm guide modeling scripts`. Never freeze shifting judgment in code. |

### Lowering and Subtracting (Simplification)

- **Remove unused or non-binding slots**: Drop fields, `ref`s, `Policy` rules, `Spec`s, or `Service`s that do not change real decisions or queries.
- **Relax over-structured types to `text`**: When `choice`, `number`, `date`, or `ref` fights real-world fluidity without paying for itself, return it to natural-language `text`.
- **Demote an `Entity` to a field**: When an Entity no longer carries independent lifecycle, identity, or references, fold it back into a field or `group`.
- **Return premature code to prose**: When a script keeps breaking because domain judgment is still moving, replace it with a prose `description` or `SKILL.md`.
- **Move dated facts out of declarations**: Move growing dated knowledge out of `.adm/model.adm` into Entity instances.

### What to Wait On vs What to Build Now

Do not confuse restraint on detail bloat with hesitation on backbone boundaries:
- **Wait on**: Speculative detail fields with no current decision need, or premature multi-model generalization before a second consumer exists.
- **Build now**: The core backbone required to close the model's declared purpose, and **standing rules or shared activities that belong to a distinct essence boundary**—do not misuse *"wait for a second case"* to leave a core boundary or reusable command buried in project code or ad-hoc notes.

---

## 5. Adopting External Methodologies and Skill Packs

Never copy external files 1:1 into `Entity` declarations or external skills 1:1 into `method`/`service` entries. Deconstruct any external methodology or skill pack into four buckets first: **durable tracked subjects** (`Entity`), **standing rules and boundaries** (`Model Policy`, Entity `Policy`, `Invariant`, `Specification`), **on-demand procedures** (`method`/`service` + `SKILL.md`), and **host or tool bindings** (generalize or drop). Write the standing rules into `.adm/model.adm` first so core principles still hold even if optional activities are skipped, screen overlapping Entities and wrong-phase or wrong-stack activities against your existing model, and translate declarations into your domain's ubiquitous language (`adm guide modeling judgment` and `revision`).

---

## 6. Splitting and Merging Models

Large instance counts are **not** a reason to split a model (`adm` handles thousands of instances inside one model). Split only when **language, concerns, or fate units** genuinely diverge:

- **Language collision**: The same term acquires conflicting fields and rules across two areas of work.
- **Disjoint concerns**: The brief splits into independent clusters that rarely interact, adding noise to every session.
- **Independent work and fate unit**: A subject has its own ownership, cadence, or repository lifecycle.

**Connecting independent models (`Awareness`)**: Each split model stands completely on its own. When one model needs read-only visibility into another model's Entities or root instances, list them outside declarations in `.admaware` (so they appear under `## Awareness` in `adm brief` and are read via `adm --root <path>`). If an instance must point at a target in another model, store its address as a plain value (see `adm guide modeling judgment` §5).
