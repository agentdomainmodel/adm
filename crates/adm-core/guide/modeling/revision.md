# Model Revision, Migration, and Media Transitions

This guide governs changing a model that already has instances, references, and standing commitments—crossing from an old version to a new one without corrupting meaning or losing integrity—as well as lossless switching among built-in storage media. For deciding *what* the model should become, see `adm guide modeling evolution` and `adm guide modeling judgment`.

---

## 1. Classify by Retroactive Meaning Change, Not Syntax Alone

Because natural language is first-class executable meaning in `adm`, a change can break how existing instances are interpreted without triggering a single `adm check` error. Before editing `.adm/model.adm`, classify the revision by whether **any existing instance is read, bounded, or classified differently**:

| Category | Format change | Retroactive meaning change | Discipline |
|---|---|---|---|
| **Meaning-preserving cleanup & built-in media switch** | Yes / tidy-up | None (100% preserved) | No reinterpretation of existing records. For built-in media switches (`yaml` ↔ `markdown` ↔ `jsonl`), follow §3. |
| **Additive / subtractive slot change** | Add or remove slots/Entities | Possible (blank interpretation, unpopulated new Entities) | Never "free" just because syntax stays valid. Pass the cost test (`modeling judgment` §2), decide explicitly whether blanks on existing instances mean *"not applicable"* or *"unmigrated"*, and decide whether existing domain records must backfill a new Entity. |
| **Silent semantic revision** | **None (`adm check` passes!)** | **Yes** (`identity`, `description`, `criteria`, `Policy`, or `Invariant` meaning changes) | **Highest-risk revision.** Because no format error fires, consciously audit every existing instance under the new meaning and confirm the shift with the user before editing. |
| **Structural / boundary revision** | Yes | Yes (splitting/merging Entities, changing `choice` options, field ↔ Entity, built-in ↔ `external`) | Full revision. Require user alignment and follow the 5-step discipline in §2. |

**Litmus test**: Do not ask *"Does the syntax change?"* Ask *"Before and after this edit, does even one existing instance read differently in meaning, boundary, or classification?"* If yes, treat it as a meaning-changing revision.

---

## 2. Five-Step Safe Revision Discipline

1. **Design the target model first.**
   Establish the clean target model for the work without warping Entities, fields, or boundaries to preserve awkward legacy shapes or reduce migration work. Solve data bridging *on top of* the right target model.

2. **Inspect blast radius (`adm impact <target>`).**
   Before renaming, splitting, or removing an Entity, child Entity, field, `choice` option, `Policy`, `Spec`, `method`, `op`, `Service`, or instance, run:
   ```bash
   adm impact <target>
   ```
   Review structural declaration mentions (`ref`, `body`, `where`), affected instances and incoming references, and prose candidates in declarations and `SKILL.md` files.
   **One-way visibility limit**: `adm` cannot see other independent models that list this model in `.admaware`, store its addresses as text values, or external code/scripts pointing at it. Account for known outside callers explicitly.

3. **Align with the user before editing.**
   For any meaning-changing revision (including silent semantic revisions), align with the user on:
   - What meaning or boundary is changing and why.
   - How existing instances will be reconstructed (and whether newly added Entities will be backfilled from existing work records).
   - How **non-fitting legacy records** will be handled (see step 4).

4. **Cross via `Expand → Reconstruct Meaning → Contract`.**
   - **Expand**: Open the new Entity, field, or option alongside the old one first—never delete the old declaration before migrating and strand existing instances as parse/undeclared-key errors.
   - **Migrate (reconstruct meaning, never blind-copy)**: Re-read existing instances and surrounding domain records through the new concept's meaning and populate the new structure faithfully—including creating instances for newly introduced Entities from existing work records rather than leaving them empty. Use scripts over `adm export` / `adm search --json` plus `adm import --dry-run` only for mechanical bulk transforms. Keep incoming `ref`s, `<id>/` attachment folders, `SKILL.md` files, and `.adm/scripts/` in sync.
   - **Handle non-fitting legacy records honestly**: When old records no longer fit the revised model, **never** invent guessed values to fill required fields and **never** distort the new model to squeeze them in. Agree openly with the user to either **archive the raw source outside the model** or **consciously drop obsolete records**.
   - **Contract**: After migration is complete and verified, remove obsolete instance files/fields and delete the old declarations.

5. **Dual verification and rollback safety.**
   Take a `git` snapshot before large structural revisions so rollback is trivial. Finish with both:
   - **Format check**: `adm check` reports **0 errors** across all three layers.
   - **Meaning check**: Verify `Invariant`s, neighboring `Reference` consistency, and that existing instances genuinely match the revised definitions.

---

## 3. Lossless Built-In Media Transitions (`yaml` ↔ `markdown` ↔ `jsonl`)

Switching among built-in file media does not change domain meaning, addresses (`<Entity>/<id>`), `ref`s, `<id>/` attachments, or rules. It is **100% lossless** at any child nesting depth:

1. **Export under the old declaration**:
   ```bash
   adm export <Entity> --out /tmp/<entity>.jsonl
   ```
   *(If `adm export` stops with `export-blocked`, fix existing format or unreadable-place errors first via `adm check`.)*
2. **Edit `.adm/model.adm`**: Change the Entity's `repository` to the new built-in medium (e.g., `repository yaml` → `repository jsonl`, or `repository markdown { body content }`).
3. **Dry-run and import under the new declaration**:
   ```bash
   adm import <Entity> /tmp/<entity>.jsonl --dry-run
   adm import <Entity> /tmp/<entity>.jsonl
   ```
   - `adm import` is all-or-nothing, refuses overwriting existing IDs, and stops if a leftover `.adm/import-*` folder exists from an interrupted run.
   - If switching to `markdown` fails with `medium-unfit`, the diagnostic explains which `body` text cannot round-trip cleanly (e.g., leading `#`/`##` heading, `\r`, leading/trailing blank lines). Clean the text or stay on `yaml`/`jsonl`.
4. **Remove old medium files and verify**: Delete the old medium's files while keeping `<id>/` attachment folders intact (at default paths they stay in place automatically; if `path` changed, move `<id>/` folders to `<new-path-without-ext>/<id>/`). Run `adm check` (0 errors) and remove the temporary export file.

### Built-In ↔ `external`

Moving between a built-in file medium and `external` changes storage boundaries, access contracts, and often identifier schemes. It is **not** a lossless media switch—treat it as a **structural model revision** (§2).
