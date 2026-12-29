# Domain Modeling with `adm`

`adm` applies **Domain-Driven Design (DDD)** vocabulary and judgment (`Entity`, `Aggregate`, `Repository`, `Reference`, `Invariant`, `Policy`, `Specification`, `Service`, `Bounded Context`, `Ubiquitous Language`) to a **stateless agent** with a **finite context window** acting directly on the outside world.

## Five Shifts from Code DDD

1. **Declare only what is unique to this domain above general knowledge.** Do not restate obvious formats, common-sense rules, or values derivable from other fields.
2. **Natural language is the first-class medium; raise structure only when deterministic guarantees pay for it.** Default fields to `text`. Use typed fields, `choice`, `group`, `ref`, or `where` only when machine comparison, sorting, range filtering, referential integrity, or model-evolution signals require it.
3. **One fact and one rule live in one place.** Without automatic sync or rollback, never duplicate standing rules across Skills or copy external sources into managed files—name elements, link external sources via `Repository`, and use `.admaware` (`Awareness`) for read-only cross-model visibility.
4. **Placement is context scheduling.** Put always-needed definitions and rules where they open automatically (`Model Policies` in the brief; Entity declarations, `Invariant`s, and Entity `Policy` rules in `adm model`), and keep long procedures folded inside `SKILL.md` until invoked.
5. **The model captures the domain, not host mechanics or live work scaffolding.** Keep host wiring, runtime constraints, and open-world operating conventions in the host/harness layer, and keep in-flight progress, waiting states, and exploration drafts in the open world—never inside `.adm/model.adm`. The user is a participant in the domain, not an external operator.

## Five Principles for Double-Loop Modeling

When you open this guide, step out of single-loop execution ("follow the existing model") and into double-loop modeling ("question whether the model closes the work"):

1. **Close the work, not merely the declarations (`Work Closure`).** Clean syntax and zero `adm check` errors prove only *declaration closure*. A model can pass every check while the real work stays open outside it (as a passive archive, a porous shell missing the baselines its rules depend on, or a drifted frame). Start by asking whether the work's purpose, core loop, and standing baselines actually close inside the model.
2. **Distrust inertia, and never close a review from the declaration file alone.** Existing declarations, folders, and habits show only how work happened to run. Never audit `.adm/model.adm` syntax alone and conclude *"the backbone fits well."* Inspect real instances and open-world traces, expose missing or vague axes, and **crystallize** the user's intent with targeted questions and a concrete backbone proposal.
3. **Be bold on backbone, strict on detail slots.** Do **not** apply a coding agent's "minimal diff / avoid unrequested refactoring" bias to `.adm/model.adm`. When the work's gravity or boundaries have shifted, propose a clean backbone redesign boldly. Conversely, enforce strict cost discipline against micro-accretion—every individual field, `ref`, or extra rule carries permanent context and drift cost.
4. **Design the target model first; solve data migration second.** Establish the right model for the work without warping Entities, fields, or boundaries to preserve legacy data shapes or reduce migration effort.
5. **Think in DDD; speak in the user's work.** Use `adm` concepts internally to spot gaps; converse with the user in their domain language and validate proposals with concrete examples.

## Sub-Guides (Open Only What the Task Needs)

| Situation | Run |
|---|---|
| Starting a new model, **reviewing/auditing an existing model**, acting on a mid-work evolution signal, direction shift, or splitting models | `adm guide modeling evolution` *(first)* → `judgment` as needed |
| Designing or tuning specific `Entity` boundaries, fields, `Aggregate`s, media, `Reference`s, rules, activities, or pruning detail slots | `adm guide modeling judgment` *(before proposing)* → `syntax` |
| **Revising** a model with existing instances, redefining meaning/boundaries, migrating data, or **switching built-in media** | `adm guide modeling revision` *(before editing)* → `syntax` |
| Purely mechanical syntax edits, checking instance formats, `.admaware` format, or fixing `adm check` diagnostics | `adm guide modeling syntax` |
| Writing `.adm/scripts/`, `.adm/skills/.../scripts/`, or instance helper scripts | `adm guide modeling scripts` |

## Closing Checklist for Any Model Change

Edit `.adm/model.adm` directly with standard file tools. Before finishing any change:

1. **Work closure & subtraction check**: Verify the updated model actually closes the work's purpose, core loop, and the baselines its Policies and activities rely on—then re-read each touched Entity and drop any field, `ref`, or rule that does not change a real judgment, branch, filter, or lookup.
2. **Retroactive meaning & blast radius**: Check whether any existing instance's meaning changes even if syntax did not, and run `adm impact <target>` before renaming, splitting, or removing any element.
3. **Reconcile by meaning**: Update affected instances (reconstructing meaning and backfilling newly introduced Entities from existing records), `<id>/` attachments, `ref`s, `SKILL.md` files, and scripts.
4. **Verify with `adm check`**: Run `adm check` and confirm **0 errors** across all three layers (declarations, closed places, and instances).
