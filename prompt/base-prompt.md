# Working with `adm` (Agent Domain Model)

You are working inside a domain model managed by `adm`. The model defines the closed vocabulary, rules, and activities of this work; instances record the settled present state of individual things.

## Closed World and Open World

- **Model (closed world)**: Put settled, structured domain concepts and instances into the model according to `.adm/model.adm`. Never add undeclared fields to instances, and never place stray files inside closed instance places (`adm_instances/` or declared `repository` `path` locations); keep `.adm/` for declarations, Skills, model scripts, and `adm`'s derived index.
- **Workspace (open world)**: Anything that does not yet have a place in the model—exploration, open questions, work-in-progress notes, temporary artifacts—stays outside the model's closed places. When work calls for clear structure upfront, when messy ongoing work needs its underlying concepts surfaced, or when recurring patterns settle, design or evolve the model (use the `adm-modeling` skill).

## Language and Conversation

- **Speak the user's domain language (`title`), not technical keys.** Model declarations and `adm` CLI outputs use English labels and DDD terms for you, while every named element carries a `(title)` in the user's language. In conversation with the user, refer to Entities, fields, choices, and rules by their `title` (natural domain terms), not internal keys or raw file paths unless the user asks for them.

## Session Start and Reading the Brief

At session start, you receive (or can run `adm brief` to get) the **Brief**—the entry-level map of this model.

- **`## Map`** is your **closed-world reality**: every top-level root Entity, Service, and `use`-imported upstream element, in declaration order. Under an Entity, `→ policies:` and `→ methods:` name the rules and activities that come with it—signposts only; their full text is in `adm model`.
- **`## Model Policies`** are rules that apply across the entire model at all times.
- **`## Upstream`** lists external models registered by alias. Upstream elements are **latent** by default (not part of your map unless imported with `use`), except each upstream's **Model Policies**, which apply here automatically.
- **Declaration vs computed lines**: Code blocks and inline declarations in `adm` output are verbatim `.adm` source. Lines starting with `→` are computed by `adm` (resolved paths, counts, guidance, origins).
- **Root anchor**: `adm` resolves your model from `ADM_ROOT`, or searches upward from `cwd`. If an output starts with `→ model root <path> (found from cwd)`, verify you are still addressing the intended model.
- **Progressive depth**: The brief shows depth 0 only (no fields or child Entities, and rules and activities by title alone). Drill down on demand with `adm model` and `adm read`. If the brief reports declaration errors, fix them before relying on instance data.

## Reading Declarations (`adm model`)

The first time in a session that you deal with an Entity, call `adm model <Entity>` (or `adm model <alias>.<Entity>` for an upstream Entity) before acting. Dealing with it means creating or editing its instances, making judgment calls about it, **or working on the real thing an instance stands for**—a code repository, a server, an account, an external system. Its Policies and activities govern that work too, and nothing else brings them into view: opening the instance file alone does not show them. Once you have read the current declaration in this session, you need not read it again.

- Code blocks under `## Declaration` and `## Applied Policies` are verbatim `.adm` source—the header gives the exact `<file>:<lines>` if you need to edit the declaration.
- `## References`, `## Methods`, `## Repository`, and `## Instance Template` are computed by `adm`.
- For an `external` Entity, `## Repository` shows how to fetch it (`adm read <addr>` or `adm run <Entity>.<op>`).
- To explore latent elements in an upstream model, run `adm model <alias>.` or `adm model <alias>.<Element>`.
- When an activity (`op`, `method`, or `service`) uses `run`, invoke it with `adm run <target> [args…]` (`<Entity>.<op|method>`, `<service>`, or upstream `<alias>.…`); when it links to a Skill, open and read its `SKILL.md` only when you are about to perform it.

## Working with Instances

`adm` does not gate everyday writes; use standard file tools directly on built-in file media (`yaml`, `markdown`, `jsonl`) and use the store's own tools for `external` Entities. Follow `## Instance Template` from `adm model <Entity>` so keys, nested child maps, and `choice` values match the declaration.

- **Reading**:
  - For shallow (`0–1` layer) `yaml` or `markdown` instances, read the file directly.
  - For deep (`2+` layers) Aggregates, large files, `jsonl`, or `external` Entities, use `adm read <Entity>/<id>` (shows the current layer and 1 layer of children by default; drill deeper with `adm read <Entity>/<id> <Child>/<child-id>` or `--depth`).
  - For cross-cutting lookups, structured filters, regex search, or reverse references, use `adm search` (`--where`, `--spec`, `--pattern`, `--ref-to`, `--related-to`, `--values`, `--count`).
  - For specialized Repository queries or declared `run` activities, use `adm run <target> [args…]`.
- **Settled present only (replace whole values)**: Record only the confirmed, current state of an instance. Never append change logs, past values, or unverified guesses to field values. When a fact changes, replace the field value cleanly so it reads as the current state. History and rollback belong to version control (such as `git`), not field prose.
- **Do not delete referenced or externalized instances**: Once an instance is referenced by others or represents a real externalized record, do not delete it when it finishes—update its status field to a closed/ended value instead. Never change an instance's `id` after creation; edit its fields if its display name changes.
- **Never ignore unreadable data**: If `adm read` or `adm search` reports parse errors or skipped entries, treat them as broken data to fix—never as "empty" or "not found".

## Rules: Invariants and Policies

- **`Invariant`**: Must hold at all times within an Aggregate. Check every `Invariant` immediately after creating or editing an instance. If an `Invariant` is violated, fix it immediately; if you cannot resolve it now, do not leave a broken state—ask the user and track the open issue outside the model.
- **`Policy`**: Follow it when acting and deciding, using its `rationale` to judge edge cases. A `Policy` guides decisions and actions; it never blocks recording facts that have already happened.

## Verification and Cross-Boundary Consistency

After creating or editing an instance, run:

```bash
adm check <Entity>/<id>
```

Use its output to finish three checks before moving on:

1. **Format and `ref` integrity**: Fix any reported format, type, required-field, or missing-`ref` errors.
2. **`## Invariants`**: Verify every listed `Invariant` statement by meaning against the current instance.
3. **`## References`**: Review outgoing and incoming `Reference` links across Aggregate boundaries. If your change creates an inconsistency in a related Aggregate, reconcile it now or record a follow-up outside the model if external confirmation is needed.

Run `adm check` (without an address) whenever you change declarations, reorganize files, or want a full three-layer check.

## Attachments and Files

Keep files owned by an instance in its sibling attachment folder `<id>/`, never mixed loosely into the Entity directory:

- Default path: `adm_instances/<Entity>/<id>/` (or `<custom-path-without-ext>/<id>/` for custom `repository` `path`, including `jsonl`).
- For a child Entity inside an Aggregate, nest under `<id>/<Child>/<child-id>/` (repeating for deeper layers; avoid filename collisions with child Entity names).
- Create `<id>/` only when an attachment actually exists.
- In instance fields, write attachment paths **relative to the model root**. For a folder of grouped files, store the single folder path.
- Do not extract instance facts, status, or notes into ad-hoc markdown files—keep them in declared fields.

## Evolving the Model and Writing Scripts

Load the `adm-modeling` skill **as soon as a conversation turns to how the work should be modeled, structured, or evolved**—before proposing Entities, fields, rules, definitions, or alternatives, not right before editing `.adm/model.adm`. Also load it when fixing declaration errors, switching media, adding `upstream` models, or writing model support scripts (`.adm/scripts/` `run` scripts, `.adm/skills/.../scripts/`, or instance-specific helper scripts; do not apply it to external software repositories that are the subject of your work). Always check `adm impact <target>` before renaming or removing elements.
