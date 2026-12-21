# Model Evolution, Media Transitions, and Upstream Models

Models are not designed completely upfront—they start small and grow with the work. Because changing declarations immediately reinterprets existing instances, evolve models deliberately.

---

## 1. Initializing a New Model

Modeling does not require waiting for work to repeat. Enter cleanly from whichever situation you face:

- **Upfront structure**: Even before work repeats, model the core concepts and clear standing rules when the domain's backbone is already visible or the user wants order from day one. Keep it lean—establish the real backbone without inventing speculative detail fields.
- **Excavating messy ongoing work**: When stepping into scattered folders, spreadsheets, or ad-hoc habits, do not copy the existing clutter. Dig into the underlying purpose, distinctions, and decisions through conversation with the user (*Knowledge Crunching*) and name concepts in the user's domain language (`title`).
- **Emergent promotion**: Leave genuinely uncertain areas in the open workspace and pull concepts, rules, or procedures into the model as real patterns settle.
- **Bootstrap**: `adm init` leaves an empty `.adm/model.adm` (the brief says `no model declared yet`); without it, create the file. Write the `model` block (key, `title` in the user's language, `summary`) and the initial declarations agreed with the user, then run `adm check` and `adm brief`. `adm` automatically creates `.adm/index.db` and `.adm/.gitignore` on first run.

---

## 2. Five Movements of Model Growth

| Movement | Signal | Action |
|---|---|---|
| **Open world → Model** | Ad-hoc files, notes, or repeated procedures settle into a recurring concept or workflow | Promote tracked subjects to `Entity`, repeated procedures to `method`/`service`, and move individual facts into instances. |
| **Field → `Entity`** | A value needs its own name, lifecycle, or is referenced from multiple Entities | Promote to a root `Entity` and replace the old field with a `ref`. |
| **Implicit judgment → Rule** | You repeatedly explain or risk forgetting a classification or decision principle | Declare a `spec` (classification) or `policy` with `rationale` (principle). |
| **Storage medium transition** | Workload changes (prose grows long, or record volume scales up) | Switch losslessly between `yaml`, `markdown`, and `jsonl` (§3). |
| **Prose → Code** *(always last)* | Inputs and outputs of a procedure have stabilized into a purely mechanical step | Extract a script following `adm guide modeling scripts`. Never freeze still-shifting judgment in code. |

---

## 3. Switching Storage Media

### Built-in Media Transition (`yaml` ↔ `markdown` ↔ `jsonl`)

Transitions among built-in file media are **100% lossless** at any nesting depth: addresses (`<Entity>/<id>`), `ref`s, attachment folders (`<id>/`), and rules carry over unchanged.

1. **Export** under the old declaration:
   ```bash
   adm export <Entity> --out /tmp/<entity>.jsonl
   ```
   *(If `adm export` stops with `export-blocked`, fix existing format errors first with `adm check`.)*
2. **Edit `.adm/model.adm`**: Change the Entity's `repository` to the new medium (e.g., `repository yaml` → `repository jsonl`, or `repository markdown { body content }`).
3. **Validate and import** under the new declaration:
   ```bash
   adm import <Entity> /tmp/<entity>.jsonl --dry-run
   adm import <Entity> /tmp/<entity>.jsonl
   ```
   - `adm import` is all-or-nothing and refuses overwriting existing IDs.
   - If switching to `markdown` fails with `medium-unfit`, the message states why a `body` text cannot round-trip cleanly (e.g., leading `#`/`##` heading, `\r`, leading/trailing blank lines). Adjust the text or reconsider `markdown`.
4. **Clean up old files and verify**: Remove the old medium's files (keep `<id>/` attachment folders intact—at default locations they stay in place automatically; if `path` changed, move `<id>/` folders to `<new-path-without-ext>/<id>/`), then run `adm check` and delete the temporary export file.

### Built-in ↔ `external`

Moving between built-in file media and `external` changes storage boundaries, access contracts, and often identifier schemes. Treat it as a **model revision** (§4), not a simple medium switch.

---

## 4. Safe Model Evolution and Refactoring

Changing a declaration immediately changes how every existing instance is read. Separate **getting the model right** from **handling existing data**:

1. **Design the target model from domain essence first**: When rethinking how the work should be structured, do not warp Entities, fields, or boundaries to preserve awkward legacy fields or avoid migration effort. Getting the domain right matters more than keeping legacy data shape intact; solve data preservation or loss as a follow-up problem *on top of* the right target model.
2. **Check blast radius**:
   ```bash
   adm impact <target>
   ```
   Review structural declaration mentions, affected instances and references, and prose candidates in declarations and `SKILL.md` files. Remember that `adm` cannot see downstream models that register this model as `upstream`.
3. **Align meaning-changing edits with the user**: Additive changes (new Entity or optional field) are safe; splitting/renaming fields, changing `choice` options, splitting/merging Entities, or redefining an existing element's meaning must be confirmed with the user—along with how any non-mapping legacy data will be handled.
4. **Bridge existing data (`Expand → Migrate → Contract`)**:
   - **Expand**: Add the new Entity, field, or option alongside the old one before removing the old declaration.
   - **Migrate (reconstruct meaning, not blind copying)**: Re-read existing instances and surrounding domain records to populate the new structure faithfully—including creating instances for newly introduced Entities from existing work records rather than leaving them empty. If the scope is large, tell the user and complete it cleanly. For mechanical bulk rewrites, script against `adm export` / `adm search --json` and verify with `adm import --dry-run` or `adm check`. Update incoming `ref`s, `<id>/` attachment paths, `SKILL.md` files, and `scripts/`. When old data does not fit the new model, decide openly with the user whether to archive raw sources outside the model or consciously drop obsolete data rather than distorting the new model.
   - **Contract**: Remove old instance files/fields and delete the obsolete declaration.
5. **Verify**: Run `adm check` (0 errors). Use `git` for snapshots and rollback before large restructures.

---

## 5. Keeping Context Clear and Splitting Models

### Clarifying Within One Model

Every added field, Policy, or top-level element has an ongoing context cost. Periodically prune:
- Shrink Aggregates when opening an instance pulls in unrelated details; drop fields that never affect decisions.
- Merge overlapping top-level elements and remove unused Policies, Specs, or Services from the brief.
- Move accumulating dated facts out of `.adm/model.adm` into Entity instances.

### When to Split into Multiple Models

Large instance counts are **not** a reason to split a model. Split only when **language, concerns, or fate units** diverge:
- **Language collision**: The same term acquires conflicting fields and rules in two parts of the work (e.g., procurement `Product` vs logistics `Product`).
- **Disjoint concerns**: The brief splits into two clusters that rarely reference each other, adding noise to every session.
- **Shared foundation or independent repo**: A common set of concepts or an independent code repository needs to be shared by multiple models or versioned separately. Extract it only when a second consumer actually appears—do not over-abstract upfront.

---

## 6. Upstream Models (`upstream`) and the `use` Gateway

`adm` connects models through explicit, **unidirectional `upstream` registration**—never directory inheritance.

- **Alias registration**: Declare `upstream <alias> <path>` inside `model { … }`. All references use `<alias>`, insulating your model if the upstream renames itself.
- **Non-transitive**: An upstream's own `upstream`s do not carry over; register them directly if needed.
- **No ownership in `adm`**: `adm` does not lock upstream instances to one agent. Whether and how a downstream session may edit an upstream's instances is governed by the **upstream model's Policies** (plus filesystem/host permissions).
- **Latent vs reality (`use` is the single gateway)**:
  - An upstream's **Model Policies** (`model` block) always apply here and appear in `adm brief`.
  - Everything else in the upstream is **latent** until imported via `use`:
    - Top-level `use <alias>.<Entity>` (optionally with a block adding local `policy`, `use <Policy>`, `spec`, or `method`—never overriding or removing upstream items) or `use <alias>.<Service>` brings it into your closed-world `Map`.
    - You **must** `use <alias>.<Entity>` at top level before declaring `ref <alias>.<Entity>`.
    - Inside an Entity, `use <alias>.<Policy>` attaches an upstream shared Policy.

### Three Ways to Relate to an Upstream Element

| Pattern | When to use | How |
|---|---|---|
| **Latent lookup** | Occasional reference; not a core concept in this model | Do not `use`. Explore on demand with `adm model <alias>.`, `adm read <alias>.<Entity>/<id>`, or `adm search <alias>.<Entity>`. |
| **Import (`use`)** | Same real-world identity participates directly in this model, optionally with local rules/specs/methods | Add top-level `use <alias>.<Entity> { … }`. Shares the upstream's instances; local additions stay private to this model. |
| **Local Entity + `ref`** | This model tracks its own lifecycle or attributes attached to an upstream target | `use <alias>.<Entity>`, then declare a local Entity with `ref <alias>.<Entity>`. Never pollute upstream instances with domain-specific fields. |

*(Do not copy an upstream Entity's schema to store separate instances—unidirectional dependency means upstream meaning changes would silently corrupt copied instances.)*
