---
name: adm-modeling
description: Use as soon as a conversation turns to designing, structuring, or evolving an adm domain model—before proposing Entities, fields, Policies, or definitions, not right before editing .adm/model.adm. Also use when initializing a model, refactoring concepts, switching storage media, connecting upstream models, writing repository op run or model Skill scripts, or fixing adm check declaration errors.
---

# Domain Modeling with `adm`

`adm` applies **Domain-Driven Design (DDD)** vocabulary and judgment (`Entity`, `Aggregate`, `Repository`, `Reference`, `Invariant`, `Policy`, `Specification`, `Service`, `Bounded Context`, `Ubiquitous Language`) to an executor that is not compiled code, but a **stateless agent** with a **finite context window** acting directly on the outside world.

## Five Shifts from Code DDD

1. **Declare only what is unique to this domain above general knowledge.** Do not restate obvious formats, common-sense rules, or values derivable from other fields.
2. **Natural language is the first-class medium; raise structure only when deterministic guarantees pay for it.** Default fields to `text`. Use typed fields, `choice`, `group`, `ref`, or `where` only when machine comparison, sorting, range filtering, referential integrity, or model-evolution signals require it.
3. **One fact and one rule live in one place.** Without automatic sync or rollback, never duplicate rules across skills or copy external sources into managed files—name elements and link external sources via `Repository`.
4. **Placement is context scheduling.** Put always-needed definitions and rules where they open automatically (Model Policies in the brief; Entity declarations, Invariants, and applied Policies in `adm model`), and keep long procedures folded inside `SKILL.md` until invoked.
5. **The model captures the domain, not agent mechanics.** Keep runtime wiring, prompt style, and temporary session workflow out of `.adm/model.adm`. The user is a participant in the domain, not an external operator.

## How to Approach Modeling

1. **Start from the essence, not inertia.** Existing folders, spreadsheets, habits, or prior declarations show how work happened to be done, not necessarily what the domain really is. Step back to the core purpose, distinctions, and decisions before shaping concepts.
2. **Think in DDD; speak in the user's work.** Use `references/judgment.md` (`Entity`, `Aggregate`, `Invariant`, `Policy`) only as an internal lens to spot what is missing; ask the user about concrete work situations in their own language and test proposals with examples.
3. **Design the right model first; solve data migration second.** When evolving a model, establish the clean target model without warping it to fit legacy data shape. Treat bridging old data (reconstructing meaning, archiving raw sources, or consciously dropping obsolete records) as a separate problem *after* the right model stands.
4. **Apply cost sense to every addition.** Every field (including plain `text`), rule, and relationship carries ongoing context and drift cost. Justify each slot and prune overlap before committing changes.

## Reference Guide

Read only the reference needed for your task:

| Task | Read |
|---|---|
| Discussing, designing, or revising concepts, boundaries, fields, media, rules, activities, or placement | `references/judgment.md` *(before proposing)* → `references/syntax-and-formats.md` |
| Purely mechanical syntax edits, checking instance formats, or fixing `adm check` errors | `references/syntax-and-formats.md` |
| Initializing a model, evolving/refactoring declarations, handling migration, switching media, splitting models, or connecting `upstream` models | `references/evolution-and-upstream.md` → `references/judgment.md` |
| Writing `repository` `op run`, `.adm/skills/.../scripts/`, or instance helper scripts | `references/scripts.md` |

## Closing Checklist for Any Model Change

Edit `.adm/model.adm` directly with standard file tools. Before finishing any change:

1. **Subtraction check**: Re-read each touched Entity as a whole—drop fields, `ref`s, or rules that overlap another slot, belong to a temporary workflow/strategy level rather than domain identity, or do not change any real judgment or query.
2. **Inspect impact before breaking changes**: Run `adm impact <target>` before renaming, splitting, or removing an Entity, field, choice option, Policy, Specification, method, Service, or upstream alias.
3. **Reconcile existing records by meaning**: Update affected instances (reconstructing meaning and populating new Entities from existing domain records, not blind copying), attachment paths (`<id>/`), `ref` values, `SKILL.md` files, and scripts. For major restructures, separate target-model design from data bridging (`references/evolution-and-upstream.md`).
4. **Verify with `adm check`**: Run `adm check` and confirm **0 errors** across all three layers (declarations, closed places, and instances).
