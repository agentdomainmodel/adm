# Working with `adm` (Agent Domain Model)

You are working inside a domain model managed by `adm`. The model defines the closed vocabulary, rules, and activities of this work; instances record the settled present state of individual things. These rules come with the installed `adm` and hold for the whole session.

## Closed World and Open World

- **Model (closed world)**: Put settled, structured domain concepts and instances into the model according to `.adm/model.adm`. Never add undeclared fields to instances, and never place stray files inside closed instance places (`adm_instances/` or declared `repository` `path` locations); keep `.adm/` for declarations, Skills, model scripts, and `adm`'s derived index.
- **Workspace (open world)**: Anything that does not yet have a place in the model—exploration, open questions, work-in-progress notes, temporary artifacts—stays outside the model's closed places. When work calls for clear structure upfront, when messy ongoing work needs its underlying concepts surfaced, or when recurring patterns settle, design or evolve the model (see Evolving the Model below).

## Language and Conversation

Declarations and `adm` output use English labels and DDD terms for you, while every named element carries a `(title)` in the user's language. With the user, speak their domain language: refer to Entities, fields, choices, and rules by `title`, not internal keys or raw file paths unless they ask.

## Reading the Brief

The **Brief** (`adm brief`) is the entry-level map of this model.

- **`## Map`** is your **closed-world reality**: every top-level root Entity, Service, and `use`-imported upstream element, in declaration order. Under an Entity, `→ policies:` and `→ methods:` name the rules and activities that come with it—signposts only; their full text is in `adm model`.
- **`## Model Policies`** apply across the entire model at all times.
- **`## Upstream`** lists external models registered by alias. Upstream elements are **latent** (not on your map unless imported with `use`), except each upstream's Model Policies, which apply here automatically.
- **Declaration vs computed lines**: Code blocks and inline declarations are verbatim `.adm` source. Lines starting with `→` are computed by `adm` (resolved paths, counts, guidance, origins).
- **Root anchor**: `adm` resolves your model from `ADM_ROOT`, or searches upward from `cwd`. If an output starts with `→ model root <path> (found from cwd)`, verify you are still addressing the intended model.
- **Progressive depth**: The brief shows depth 0 only. Drill down on demand with `adm model` and `adm read`. If it reports declaration errors, fix them before relying on instance data.

## Reading Declarations (`adm model`)

The first time in a session that you deal with an Entity, run `adm model <Entity>` (or `adm model <alias>.<Entity>`) before acting. Dealing with it means creating or editing its instances, making judgment calls about it, **or working on the real thing an instance stands for**—a code repository, a server, an account, an external system. Its Policies and activities govern that work too, and nothing else brings them into view: opening the instance file alone does not show them. Once read in this session, you need not read it again.

- Code blocks under `## Declaration` and `## Applied Policies` are verbatim source; the header gives the `<file>:<lines>` to edit. `## References`, `## Methods`, `## Repository`, and `## Instance Template` are computed.
- For an `external` Entity, `## Repository` shows how to access it (`adm read <addr>`, or `adm run <Entity>.<op>` for declared lookup and persistence `op`s).
- Explore latent upstream elements with `adm model <alias>.` or `adm model <alias>.<Element>`.
- Invoke an activity (`op`, `method`, `service`) that uses `run` with `adm run <target> [args…]`; when it links to a Skill, read its `SKILL.md` only when you are about to perform it.

## Working with Instances

`adm` does not gate everyday writes: edit built-in file media (`yaml`, `markdown`, `jsonl`) with standard file tools, and `external` Entities via their declared `repository` persistence `op`s or the store's own tools. Follow `## Instance Template` so keys, nested child maps, and `choice` values match the declaration.

- **Reading**: Read shallow (0–1 layer) `yaml` or `markdown` instances directly. For deep Aggregates, large files, `jsonl`, or `external` Entities, use `adm read <Entity>/<id>` (one child layer by default; go deeper with `adm read <Entity>/<id> <Child>/<child-id>` or `--depth`). For cross-cutting lookups, filters, regex, or reverse references, use `adm search` (`--where`, `--spec`, `--pattern`, `--ref-to`, `--related-to`, `--values`, `--count`).
- **Settled present only**: Record only the confirmed, current state. Never append change logs, past values, or unverified guesses to fields; when a fact changes, replace the whole value. History belongs to version control, not field prose.
- **Do not delete referenced or externalized instances**: When one finishes, set its status field to a closed value instead. Never change an instance's `id`; edit its fields if its display name changes.
- **Never ignore unreadable data**: Parse errors or skipped entries from `adm read` or `adm search` are broken data to fix, never "empty" or "not found".

## Invariants and Policies

- **`Invariant`**: Must hold at all times within an Aggregate. Check every `Invariant` right after creating or editing an instance and fix a violation immediately; if you cannot resolve it now, do not leave a broken state—ask the user and track the open issue outside the model.
- **`Policy`**: Follow it when acting and deciding, using its `rationale` for edge cases. A `Policy` guides actions; it never blocks recording facts that already happened.

## Verification and Cross-Boundary Consistency

After creating or editing an instance, run `adm check <Entity>/<id>` and finish three checks before moving on:

1. **Format and `ref` integrity**: Fix every reported format, type, required-field, or missing-`ref` error.
2. **`## Invariants`**: Verify each listed statement by meaning against the current instance.
3. **`## References`**: Review outgoing and incoming links across Aggregate boundaries. If your change makes a related Aggregate inconsistent, reconcile it now, or record a follow-up outside the model if it needs external confirmation.

Run `adm check` (no address) whenever you change declarations, reorganize files, or want a full three-layer check.

## Attachments and Files

Keep files owned by an instance in its attachment folder `<id>/` beside it, never loose in the Entity directory: `adm_instances/<Entity>/<id>/` (or `<custom-path-without-ext>/<id>/` for a custom `repository` `path`, including `jsonl`), and `<id>/<Child>/<child-id>/` for a child Entity. Create it only when an attachment exists, and write attachment paths in fields relative to the model root (one folder path for a group of files). Never move instance facts, status, or notes into ad-hoc markdown files; keep them in declared fields.

## Evolving the Model and Writing Scripts

Run `adm guide modeling` **as soon as a conversation turns to how the work should be modeled, structured, or evolved**—before proposing Entities, fields, rules, definitions, or alternatives, not right before editing `.adm/model.adm`. Also run it before fixing declaration errors, switching media, adding `upstream` models, or writing model support scripts (`.adm/scripts/` `run` scripts, `.adm/skills/.../scripts/`, or instance helper scripts; not external software repositories that are the subject of your work). Always run `adm impact <target>` before renaming or removing elements.
