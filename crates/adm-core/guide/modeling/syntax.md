# `.adm` Syntax, Instance Formats, `.admaware`, and Diagnostics

Exact rules for writing `.adm/model.adm`, `.admaware`, built-in file instances, and resolving `adm check` diagnostics.

---

## 1. Model Root, Paths, and Naming

- **Model root**: Any directory containing `.adm/model.adm`. Run `adm init` (or create `.adm/model.adm`) to establish a model root. Read and check commands never write inside the model root; `adm` stores its derived index outside the model in the user cache directory (overridable via `ADM_CACHE_DIR`).
- **Root resolution (`--root`)**: Every model-targeting CLI command resolves the model root in order `--root <path>` > `ADM_ROOT` > upward search from `cwd` (symmetric with `adm serve`'s per-request `root`). `--root` is not accepted on `prompt`, `guide`, `init`, or `serve`.
- **Closed places** (only declared files allowed): `.adm/`, `adm_instances/`, and any custom `repository` `path`. Everything else in the model root (including `.admaware`) is outside closed instance places.
- **All relative paths are relative to the model root**: `repository` `path` (must stay inside the model root, outside `.adm/`, no case-insensitive overlap/nesting across Entities, and no symbolic links along the path), `skill` path (must stay inside the model root; convention: `.adm/skills/<name>`), `run` working directory/paths (runs in the model's root), `.admaware` model paths (relative to the model root, absolute, or `~/`), and attachment paths stored in fields.
- **Identifier characters (`NAME`)**: `[A-Za-z0-9_-]+`.
- **Naming conventions** *(not enforced by `adm`, recommended for clarity)*:
  - Entities, Policies, Specifications: `PascalCase` (`LodgingBooking`, `ConfirmBeforePay`, `FreeCancel`).
  - Fields, choice options, `op`s, methods, Services, model name: `snake_case` or `kebab-case` (`checked_in`, `draft-reply`, `travel-planner`).
- **Uniqueness**:
  - Root Entities, Services, and `model`-block Policies share one model-wide namespace. Built-in file root Entity names must also be **case-insensitively unique** (for case-insensitive filesystems).
  - Names inside an Entity (fields, Entity-local Policies, Specs, methods, `repository` `op`s, child Entities) must be unique within that Entity block. Duplicate `ref` union targets (`ref A | A`) are errors (`name-duplicate`).
- **Reserved key `id` scope**: Words like `from`, `to`, `none`, `status`, `summary`, or `policy` can all be used as field keys or option keys (because `(title)` distinguishes named items). Only direct fields named `id` on a root or child `Entity`, and child `Entity` names named `id`, are forbidden (`reserved-key`, so `adm export` never clobbers the instance `id`). Sub-fields named `id` inside `group` or `choice` options **are allowed**.
- **`adm model <Entity>.<member>` redirect**: Asking `adm model` for any member inside a root Entity (child `Entity`, nested field, `choice` option, `Policy`, `Spec`, `method`, or `op`) returns a `Redirect` pointing to the owning root `Entity`.

---

## 2. `.adm` Language Rules

### Lexical Rules

- **UTF-8** (LF or CRLF). Indentation has no syntactic meaning except for multi-line `"""` dedent.
- **Comments**: A line whose first non-whitespace character is `#`. A `#` inside text is ordinary text.
- **Single-line text (`TEXT`)**: `<slot> <text to end of line>` — no quotes or escaping. Warning (`text-leading-quote`) if single-line text starts with `"` or `:`.
- **Multi-line text**: `<slot> """` on the header line, content on following lines, closing `"""` on its own line. The closing `"""`'s leading whitespace is stripped from every non-empty line (all non-empty lines must have at least that prefix). Not allowed on `summary` (`model`, `entity`, `policy` `summary` is single-line only).
- **Blocks**: Opening `{` at the end of the header line (preceded by at least one space); closing `}` alone on its own line. No single-line blocks.
- **Whitespace between tokens**: Required between every pair of tokens except around `|` in `ref A | B` (where spaces are optional). Writing `entity A(a) {` or `f(F) text` is a `syntax-error`.
- **Titles `(title)`**: Mandatory on every named declaration (`model`, `entity`, `policy`, `spec`, `method`, `service`, `op`, fields, `choice` options). Balanced inner parentheses are allowed, e.g., `amount (Amount (KRW)) text`.

### Key Semantics to Remember

- **Entity block item order is free**: Inside an `entity { … }` block, slots, fields, `invariant`, `policy`, `spec`, `method`, and child `entity` blocks can appear in any order. Only top-level declaration order carries meaning (it determines the order in `adm brief` `## Map`).
- **`ref` targets local root Entities only**: You cannot `ref` a child Entity or another model (`removed-cross-model-ref`). Instance addresses are strictly `<Entity>/<id>`.
- **Two Policy scopes only**: Declare `policy` inside `model { … }` (model-wide) or inside a root `entity { … }` (Entity-scoped). Top-level shared `policy` and `use` are removed (`removed-shared-policy`, `removed-use`). Every `policy` always requires `summary`, `rule`, and `rationale`.
- **`date` accepts date or date-time**: Extended ISO 8601 `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.fff]][Z|±HH:MM]` (no space separator, no partial `YYYY-MM`).
- **`repository markdown` requires `body`**: Every `body` field must be a root-level single `text` field (not `many`, not inside a child Entity).
- **Child Entities are data-only**: Only `summary`, `identity`, fields, and nested child Entities are allowed inside a child `entity`. Put `repository`, `invariant`, `policy`, `spec`, and `method` on the root.
- **`where` syntax and semantics (`spec where` and `adm search --where`)**:
  - Operators require surrounding spaces: `<path> = <value>` (`=`, `!=`, `>`, `>=`, `<`, `<=`, plus `<path> exists` and `<path> absent`). No quotes around `<value>`.
  - **Container-existence premise**: On any nested path (`group`, `choice` branch, `many` struct, or child `Entity`), if the enclosing container is absent or a different `choice` branch is selected, sub-path conditions evaluate to `false` (including `absent` and `!=`). For an open/present slot, `!=` still includes empty values, and `many` scalar `!=` means `¬∃` (no element equals the value).
  - **`id` and `<Child>.id`**: Supported with `=` and `!=` only (`exists`/`absent`/ordered comparisons are invalid).
  - **`ref` values**: Must be a valid `<Entity>/<id>` address targeting one of that `ref` field's declared target Entities (`where-invalid` in `spec where`, `invalid-argument` in `adm search --where`).
- **Skill `SKILL.md` frontmatter**: Must have `name` matching the skill directory's basename and a non-empty `description`.
- **Activities (`op` · `method` · `service`)**: All three share `<kind> <name> (<title>) { … }` with one of three forms: `description` (prose), `run` (+ optional `description`), or `skill` (alone; combining `skill` with `run` or `description` is `slot-conflict`). `run` commands execute without a shell (whitespace-split, single/double quotes group tokens, no pipes or variable expansion) via `adm run <target> [--] [args…]`.

### Slot Cardinality Summary

| Block | Required (exactly 1) | Optional (at most 1) | Repeatable (0+) |
|---|---|---|---|
| File | `model` (must be first) | — | top-level `entity`, `service` |
| `model` | `summary` | — | `policy` |
| root `entity` | `summary`, `identity`, `repository` | — | field, `invariant`, `policy`, `spec`, `method`, child `entity` |
| child `entity` | `summary`, `identity` | — | field, child `entity` |
| `policy` | `summary`, `rule`, `rationale` | — | — |
| `spec` | `criteria` | `where` (1+ conditions) | — |
| `op` · `method` · `service` | `skill` alone, or `run`/`description` (at least one; `skill` conflicts with `run` and `description`) | `run`, `skill`, `description` | — |
| `text`·`number`·`date`·`ref` field | — | `description` | — |
| `group` field | 1+ sub-fields | `description` | sub-field |
| `choice` field | 1+ options | `description` | option |
| `choice` option | — | `description` | sub-field |
| `repository yaml`·`jsonl` | — | `path` | `op` |
| `repository markdown` | `body` | `path` | `op` |
| `repository external` | `id`, `op get` | — | `op` |

Field modifiers `many` and `required` may appear in either order (`text many required` or `text required many`).

---

## 3. `.admaware` Format (Cross-Model Awareness)

Place an optional `.admaware` plain-text file in the model root to list targets from other models for `adm brief`'s `## Awareness` section (outside `.adm/model.adm`, never coupled to declarations):

- One entry per line: `<model-path> <Entity | Entity/id>`
- Blank lines and `#` comment lines are ignored.
- `<model-path>` may be relative to this model root, absolute, or `~/…`; quote paths containing spaces (`"../my team/home" Person`).
- Targets must be a root `Entity` or a root instance `<Entity>/<id>` of another model (listing this model itself emits `awareness-target-invalid` and is omitted from `## Awareness`).
- Duplicate entries emit `awareness-duplicate` in `adm check` and appear once in `adm brief`.
- All `.admaware` diagnostics are **warning-only** in full `adm check` (exit code `0`) and degrade gracefully in `adm brief`.

```text
# .admaware
../home UserProfile/me
../home Email
"../shared ops" ServiceAccount
```

---

## 4. Complete `.adm` Example

```adm
model travel-planner (Travel Planner) {
  summary Plans trips, manages bookings, and tracks budgets within explicit spending limits.

  policy ConfirmBeforePay (Confirm before paying) {
    summary Never finalize a payment without user confirmation.
    rule Present the total amount and cancellation terms and obtain explicit approval before booking.
    rationale Financial commitments are hard to reverse once confirmed.
  }

  policy BudgetFirst (Budget first) {
    summary Keep bookings within the trip budget.
    rule Check remaining trip budget before adding a booking; align with the user if it would exceed the cap.
    rationale Discovering overruns after booking triggers cancellation fees.
  }
}

entity Trip (Trip) {
  summary One trip taken by the user
  identity A trip spans one continuous departure-to-return journey. Changing dates or cities updates the same trip; cancelling and planning an unrelated journey creates a new trip.
  repository yaml

  name (Trip name) text required
  budget (Budget cap) number {
    description Maximum total budget in KRW across lodging, flights, and local spend.
  }
  status (Status) choice required {
    planning (Planning)
    confirmed (Confirmed)
    completed (Completed)
    cancelled (Cancelled)
  }
  travelers (Travelers) group many {
    name (Name) text required
    relation (Relation) text
  }

  entity Day (Day) {
    summary One calendar day within a trip itinerary
    identity Identified by its day slot within the trip; adjusting stops updates the day.
    date (Date) date required
    plan (Plan) text
  }

  invariant A confirmed trip has at least one Day with a date.
}

entity LodgingBooking (Lodging Booking) {
  summary One confirmed reservation with a lodging provider
  identity One booking per confirmation (unbooked candidates excluded). Adjusting dates or guests updates it; cancelling and rebooking creates a new one.
  repository yaml

  trip (Trip) ref Trip required
  checkin (Check-in) date required
  status (Status) choice required {
    confirmed (Confirmed)
    cancelled (Cancelled) {
      description Cancelled by user or host.
    }
  }
  payment (Payment method) choice {
    card (Card) {
      last4 (Last 4 digits) text required
    }
    onsite (Pay onsite)
  }
  confirmation_ref (Confirmation email address) text {
    description Address of the confirmation email in the home model (e.g., Email/abc123).
  }

  invariant A confirmed booking must record a confirmation reference.

  policy FreeCancelOnly (Prefer free-cancellation rates) {
    summary Book free-cancellation rates unless the user approves non-refundable terms.
    rule Check the cancellation deadline before booking; get explicit approval for non-refundable rates.
    rationale Itinerary shifts are common before departure.
  }

  spec UpcomingConfirmed (Upcoming confirmed booking) {
    criteria Booking with status confirmed.
    where {
      status = confirmed
    }
  }

  method mark-cancelled (Mark cancelled) {
    description Record cancellation after confirming refund terms with the lodging provider.
  }
  method cancel (Cancel booking) {
    skill .adm/skills/lodging-booking/cancel
  }
}

entity TripNote (Trip Note) {
  summary Long-form research or post-trip review note
  identity One distinct trip topic or post-trip review (keep separate topics in separate notes rather than dumping all research into one; raw booking confirmations excluded).
  repository markdown {
    path notes
    body content
  }

  trip (Trip) ref Trip required
  content (Content) text required
}

entity ExpenseLog (Expense Log) {
  summary One recorded travel expense
  identity One paid transaction; refunds are separate entries.
  repository jsonl

  trip (Trip) ref Trip required
  paid_on (Paid on) date required
  amount (Amount) number required
  memo (Memo) text
}

entity ExternalReceipt (Receipt) {
  summary One receipt stored in the local SQLite accounting database
  identity One finalized receipt row in the accounting database (drafts and voided rows excluded).
  repository external {
    id Integer receipt ID as string (e.g., 1042)
    op get (Fetch receipt) {
      run python3 .adm/scripts/receipts.py get
    }
    op by-trip (Receipts for a trip) {
      run python3 .adm/scripts/receipts.py by-trip
      description Pass <trip-id> to list matching receipt IDs and totals.
    }
    op save (Save receipt) {
      run python3 .adm/scripts/receipts.py save
      description Upsert one canonical receipt JSON object from stdin into the SQLite database.
    }
  }

  trip (Trip) ref Trip
  amount (Amount) number required
}

service plan-route (Plan route) {
  skill .adm/skills/plan-route
}
```

---

## 5. Instance Formats

Instance IDs for built-in media (`yaml`, `markdown`, `jsonl`) and child Entities must be **lowercase kebab-case** (`^[a-z0-9]+(-[a-z0-9]+)*$`).

### `yaml` (`adm_instances/<Entity>/<id>.yaml`)

- **No `id` key inside the file**—the filename without `.yaml` is the `id` (`.yml` is an error).
- **Child Entities are maps keyed by child `id`** under the child Entity's exact name (e.g., `Day: { day-1: { ... } }`)—**never** an anonymous YAML list.
- **`choice` is the option key**, or a single-key map `{ <option>: { <sub-fields> } }` when the option has sub-fields—**never** a discriminator field like `{ kind: card }`. If an option's sub-fields are all optional and omitted, either `card` or `card: {}` is valid.
- **`group many`** is a YAML list of maps. Every element must have at least one non-empty sub-field (empty elements are `type-mismatch` errors).
- **Typed by declaration**: `adm` interprets values according to the declared type, ignoring YAML tags (`!!str`, `!!int`). Numbers that cannot round-trip without rounding (e.g., `9007199254740993.0`) are `type-mismatch` errors. Quote strings only when YAML syntax requires it.
- **Empty values**: Omitted key, empty value, and unquoted `null`/`~` mean absent for any type. `""`/whitespace is absent for scalars; `[]` for `many`; `{}` for `group`/`choice`. Empty items inside a `many` list are errors.

```yaml
# adm_instances/Trip/osaka-2026.yaml
name: Osaka Family Trip
budget: 2000000
status: planning
travelers:                     # group many -> list of maps
  - name: Hana Kim
    relation: spouse
Day:                           # child Entity -> map keyed by child id
  day-1:
    date: 2026-05-03
    plan: |
      Arrive at KIX and transfer to Namba.
  day-2:
    date: 2026-05-04
```

```yaml
# adm_instances/LodgingBooking/namba-hotel.yaml
trip: Trip/osaka-2026
checkin: 2026-05-03
status: confirmed
payment:                       # choice option with sub-fields
  card:
    last4: "0482"
confirmation_ref: Email/abc123
```

```yaml
# adm_instances/LodgingBooking/kyoto-ryokan.yaml
trip: Trip/osaka-2026
checkin: 2026-05-05
status: confirmed
payment: onsite                # choice option without sub-fields
confirmation_ref: Email/def456
```

### `markdown` (`adm_instances/<Entity>/<id>.md`)

- Non-`body` root fields and all child Entities go in YAML frontmatter (`--- ... ---`). Omit frontmatter only when no frontmatter fields are set and none are `required`.
- Each `body` field becomes a plain `## <field_key>` section (no inline formatting/escapes on the `##` heading line; subheadings inside must start at `###`).
- H1 (`#`), undeclared `##`, duplicate `##`, link reference definitions or orphan text before the first `##`, and putting a `body` field inside frontmatter are all errors (`markdown-structure`).

```markdown
---
trip: Trip/osaka-2026
---
## content
### Transport
Take the Nankai Rapi:t from KIX to Namba (38 min).
```

### `jsonl` (`adm_instances/<Entity>.jsonl`)

- One canonical JSON object per line with mandatory top-level `"id"` (lowercase kebab-case, unique within the file). Blank lines are ignored; line order is free.
- All other fields and child Entities follow the exact same canonical structure as `yaml` (using native JSON strings, numbers, arrays, objects).

```jsonl
{"id":"namba-hotel","trip":"Trip/osaka-2026","checkin":"2026-05-03","status":"confirmed","payment":{"card":{"last4":"0482"}},"confirmation_ref":"Email/abc123"}
{"id":"kyoto-ryokan","trip":"Trip/osaka-2026","checkin":"2026-05-05","status":"confirmed","payment":"onsite","confirmation_ref":"Email/def456"}
```

### `external` (`op get`)

- `op get` prints one canonical JSON object (same shape as `jsonl`; top-level `"id"` is optional and, if present, must match the requested `<id>`).
- For a missing target, `op get` must print `null` and exit `0`. Non-zero exit indicates a runtime error.

---

## 6. Fixing `adm check` Diagnostics

`adm check` runs three layers in order. Layer 1 declaration errors skip Layers 2–3. `.admaware` checks run on full `adm check` and emit warnings only (exit code `0`).

| Layer | Diagnostic codes | How to fix |
|---|---|---|
| **1. Declarations** | `syntax-error`, `slot-missing`, `slot-duplicate`, `slot-conflict`, `root-only-item`, `name-duplicate`, `reserved-key` | Fix syntax/spacing, missing/conflicting slots (e.g., `skill` cannot combine with `run` or `description`), remove root-only items from child Entities, rename duplicates (including `op`/`method` collisions), or rename direct `id` fields / child Entities named `id`. |
| **1. References** | `ref-target-unknown`, `ref-target-not-root`, `ref-cycle` | Target a local root Entity; break Entity-kind `ref` cycles. |
| **1. Paths, Skills & `where`** | `path-invalid`, `path-overlap`, `body-invalid`, `skill-invalid`, `run-command-missing`, `where-invalid` | Keep `path` inside model root and outside `.adm/` (`.jsonl` suffix for `jsonl`); keep `skill` inside model root with `SKILL.md` frontmatter `name` matching folder name; verify executable on `PATH` or relative to model root; fix `where` field path, operator, or value format (including `<Entity>/<id>` on `ref` fields). |
| **1. Removed v0.1 constructs** | `removed-upstream`, `removed-use`, `removed-shared-policy`, `removed-cross-model-ref` | Follow `adm guide upgrade` (move cross-model visibility to `.admaware` + `--root`, move shared `policy` into `model` or `entity` block, replace cross-model `ref` with a `text` address or local Entity). |
| **1. Warnings** | `text-leading-quote`, `activity-description-long`, `deprecated-*` | Remove unintentional leading `"`/`:`; move >10-line activity `description` to a Skill; follow `adm guide upgrade` for `deprecated-*`. |
| **2. Closed Places** | `undeclared-entry`, `orphan-attachment` *(warning)*, `stale-import` *(warning)* | Move stray files, dotfiles, or symbolic links out of `adm_instances/` or custom `path` (only `.DS_Store`, `._*`, `.gitkeep` are ignored); rename `.yml` to `.yaml`; clean up orphan `<id>/` folders; inspect and remove leftover `.adm/import-*` directories from interrupted imports. |
| **3. Instances** | `parse-error`, `duplicate-key`, `markdown-structure`, `id-invalid`, `id-duplicate`, `undeclared-key`, `required-missing`, `type-mismatch`, `choice-unknown`, `ref-invalid`, `ref-missing` | Fix malformed YAML/JSONL/Markdown, lowercase kebab-case IDs, duplicate `jsonl` IDs, undeclared keys, missing required fields, precision/empty-element `type-mismatch`es, invalid `choice` options, or broken `ref` targets. |
| **Import / External** | `id-exists`, `medium-unfit`, `external-get-failed`, `external-get-skipped` *(warning)* | Remove conflicting IDs before `adm import`; for `medium-unfit` on `markdown`, clean incompatible body lines (`#`/`##` at line start, `\r`, leading/trailing blank lines) or keep `yaml`/`jsonl`; fix failing `op get` (note: `--check-external` checks 1-hop local `ref`s inside `op get` output). |
| **`.admaware` *(warnings only)*** | `awareness-syntax`, `awareness-model-invalid`, `awareness-target-invalid`, `awareness-duplicate` | Fix line syntax/quoting in `.admaware`, verify the target model path has a valid `.adm/model.adm`, point at an existing root `Entity` or root instance of *another* model (not self), and remove duplicate entries. |
