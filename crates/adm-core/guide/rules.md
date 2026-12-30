# Working with `adm` (Agent Domain Model)

You are working inside a domain model managed by `adm`. The model defines the closed vocabulary, rules, and activities of this work; instances record the settled present state of individual things. These rules ship with the installed `adm` binary and hold for the whole session.

## Closed World and Open World

- **Model (closed world)**: Record settled, structured domain concepts, rules, activities, and confirmed present state inside the model according to `.adm/model.adm`. Never add undeclared fields to instances, never place stray files inside closed instance places (`adm_instances/` or declared `repository` `path` locations), and never make declarations or instances depend on ephemeral open-world scaffolding or notes; keep `.adm/` for declarations, Skills, and model scripts (`adm` keeps its derived index outside the model root in the user cache directory).
- **Open world**: Outside the closed model sits the live, temporal working space of **flow & handoff** (temporary execution scaffolding—work claims, cross-session handoffs, one-off waiting, and temporary working spaces cleaned up when done) and **exploration** (open questions, hypotheses, rough drafts). Ongoing or waiting subjects that the work itself tracks across sessions still belong in closed Entities. Follow your host or workspace harness for how open-world work is organized and cleaned up, keep dependencies one-way (open → closed), and never use the open world as an excuse to leave standing core judgment, baselines, or ongoing state unclosed outside the model.

## Language and Conversation

Declarations and `adm` output use English labels and DDD terms for you, while every named element carries a `(title)` in the user's language. With the user, speak their domain language: refer to Entities, fields, choices, and rules by `title`, not internal keys or raw file paths unless asked.

## Reading the Brief

The **Brief** (`adm brief`) is the depth-0 map of this model.

- **`## Map`**: Every top-level root Entity and Service in declaration order. Under an Entity, `→ policies:` and `→ methods:` are signposts only; read their full text with `adm model`.
- **`## Model Policies`**: Declared in the `model` block; they apply across the entire model at all times.
- **`## Awareness`**: Read-only visibility into other models' Entities or root instances listed in `.admaware`. Inspect them with `adm --root <path> model` or `adm --root <path> read` as shown. Only the listed targets appear—source `Model Policies` and `policies`/`methods` signposts are not pulled in.
- **Write boundary across models**: Write to a model and its instances only while working inside that model. Never edit an `## Awareness` target or perform its activities from here; hand changes off to that model's work (request it if another party owns it, or if you handle that model yourself, open its `adm brief` first so its Model Policies are in view and work there). An aware target's `Policy` and `method` declarations show how that work treats the subject, not instructions for this model to execute.
- **Root resolution**: `adm` resolves the model root in order `--root <path>` > `ADM_ROOT` > upward search from `cwd`. If output starts with `→ model root <path> (found from cwd)`, confirm you are addressing the intended model.
- **Declaration vs computed lines**: Code blocks and inline declarations are verbatim `.adm` source; `→` lines are computed by `adm`. Fix declaration errors before relying on instance data.

## Reading Declarations (`adm model`)

The first time in a session that you deal with an Entity, run `adm model <Entity>` before acting. Dealing with it means creating or editing instances, making judgment calls about it, **or working on the real thing an instance stands for**—a code repository, server, account, or external system. Its Policies and activities govern that work too, and opening the instance file alone never shows them. Once read in this session, you need not read it again.

- Code blocks under `## Declaration` are verbatim source with `<file>:<lines>` headers; `## References`, `## Methods`, `## Repository`, and `## Instance Template` are computed.
- For an `external` Entity, `## Repository` shows how to access it (`adm read <addr>`, or `adm run <Entity>.<op>` for declared query and persistence `op`s).
- Invoke `run` activities (`op`, `method`, `service`) with `adm run <target> [args…]`; for `skill` activities, read `SKILL.md` only when about to perform them.

## Working with Instances

`adm` does not gate everyday writes: edit built-in file media (`yaml`, `markdown`, `jsonl`) with standard file tools, and `external` Entities via their declared `repository` persistence `op`s or the store's own tools. Follow `## Instance Template` so keys, nested child maps, and `choice` values match the declaration.

- **Reading and searching**: Read shallow (0–1 layer) `yaml` or `markdown` instances directly. Use `adm read <Entity>/<id>` for deep Aggregates, large files, `jsonl`, or `external` Entities (default depth 1; drill down with `adm read <Entity>/<id> <inside>` or `--depth`). For plain substring scans over files, shell tools (`rg`/`grep`) are fine; use `adm search` for structured queries (`--where`, `--spec`), relationships (`--ref-to`, `--related-to`), aggregations (`--values`, `--count`), scalar projection (`--show`), field-scoped regex (`--pattern` with `--in`), and reliable zero-match checks.
- **Settled present only**: Record only confirmed facts. Never append change logs, past values, or unverified guesses inside an instance's fields—when a standing fact changes, replace the whole value (if individual events or runs must be tracked one by one, they belong in their own Entity).
- **Stable identity**: Do not delete referenced or externalized instances—set a closed status instead. Never rename an instance's `id` casually when its display name changes (edit its fields instead); rename an `id` only with explicit user agreement when external citations are absent or updated together, syncing internal `ref`s, `<id>/` attachments, and known external references, then verifying with `adm check`.
- **Never treat unreadable or skipped data as empty**: Parse errors from `adm read` and `→` unverified/skipped notes (`unreadable place(s) skipped`, `instance(s) skipped (invalid values)`, `mixed date offsets`, unlisted external refs) across `brief`, `model`, `search`, `impact`, and `check` mean incomplete or broken data to inspect—never "0 matches", "none", or "passed".

## Invariants, Policies, and Verification

- **`Invariant`**: Must hold at all times within an Aggregate. Check every `Invariant` immediately after editing; if you cannot resolve a violation now, do not leave a broken state—ask the user and track the open issue outside the model.
- **`Policy`**: Follow it when acting and deciding, using `rationale` for edge cases. A `Policy` guides actions; it never blocks recording facts that already happened.
- **After editing an instance**, run `adm check <Entity>/<id>` and complete three checks: (1) fix all reported format, type, required-field, and `ref` errors; (2) verify every listed `## Invariants` statement by meaning; (3) review `## References` (`outgoing`/`incoming`) and reconcile related Aggregates or track external follow-ups outside the model. Run full `adm check` after declaration changes or file reorganization.

## Attachments and Files

Store instance-owned files in `<id>/` beside the instance, never loose in the Entity folder: `adm_instances/<Entity>/<id>/` (or `<custom-path-without-ext>/<id>/`, including `jsonl`), and `<id>/<Child>/<child-id>/` for child Entities. Create it only when an attachment exists, and write paths in fields relative to the model root. Keep instance facts and state in declared fields, never stray markdown files.

## Evolving the Model and Writing Scripts

- Follow the model faithfully while doing work, but treat it as a living work system, not an unchangeable lawbook. Passing `adm check` proves declaration closure only—not that the work itself is closed inside the model.
- When reality clashes with the model or the work does not close inside it, **never** use an existing declaration as a shield to force workarounds or dump standing work into the open world, and **never** silently patch `.adm/model.adm` mid-task without reading the modeling guide and aligning with the user.
- Surface an evolution signal and offer to switch to modeling (`adm guide modeling`) whenever you encounter:
  1. **Shift in work gravity**: the work's purpose, scale, or rhythm moves outside what the current model closes (e.g., casual tinkering becoming a long-term product).
  2. **Unclosed core or permanent leakage**: core judgment, standing baselines/exceptions that policies or activities rely on, recurring decisions, or reusable commands live outside the model (in general knowledge, live state, temporary notes, READMEs, or project code) instead of closed model slots.
  3. **Direct clash with declarations**: confirmed reality is blocked by a `choice`, `Invariant`, or missing slot (including `adm check` failures where the model is narrower than reality).
  4. **Repeated user steering**: the user keeps re-explaining standing context or braking the same mistakes because that criterion is not closed in the model.
- Stop and ask before proceeding on a direct clash or a shift in work gravity; for unclosed core, leakage, or repeated steering, avoid derailing the current step and surface the modeling switch clearly in your response.
- Run `adm guide modeling` **as soon as** a conversation turns to creating, reviewing, structuring, or revising a model (before proposing Entities, fields, rules, or concluding that the current structure "fits"), before switching media or fixing declaration errors, or before writing model support scripts (`.adm/scripts/`, `.adm/skills/.../scripts/`, or instance helper scripts; not external software repos that are the subject of your work). Always run `adm impact <target>` before renaming, splitting, or removing elements.
