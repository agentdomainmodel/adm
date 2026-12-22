# `.adm` Syntax, Instance Formats, and Diagnostics

Exact rules for writing `.adm/model.adm`, built-in file instances, and resolving `adm check` diagnostics.

---

## 1. Model Root, Paths, and Naming

- **Model root**: Any directory containing `.adm/model.adm`. There is no `adm init`—creating `.adm/model.adm` establishes the model root; `adm` creates `.adm/index.db` and `.adm/.gitignore` on first run.
- **Closed places** (only declared files allowed): `.adm/`, `adm_instances/`, and any custom `repository` `path`. Everything else in the model root is open workspace.
- **All relative paths are relative to the model root**: `repository` `path` (must stay inside the model root, outside `.adm/`, no case-insensitive overlap/nesting across Entities), `skill` path (must stay inside the model root; convention: `.adm/skills/<name>`), `run` working directory/paths (runs in the declaring model's root), `upstream` location (relative to model root, absolute, or `~/`), and attachment paths stored in fields.
- **Identifier characters (`NAME`)**: `[A-Za-z0-9_-]+`.
- **Naming conventions** *(not enforced by `adm`, recommended for clarity)*:
  - Entities, Policies, Specifications: `PascalCase` (`LodgingBooking`, `ConfirmBeforePay`, `FreeCancel`).
  - Fields, choice options, `op`s, methods, Services, upstream aliases, model name: `snake_case` or `kebab-case` (`checked_in`, `draft-reply`, `home`).
- **Uniqueness**:
  - Root Entities, Services, and model-level Policies (`model`-block and top-level shared) share one model-wide namespace. Built-in file root Entity names must also be **case-insensitively unique** (for case-insensitive filesystems).
  - Names inside an Entity (fields, Entity-local Policies, Specs, methods, `repository` `op`s, child Entities) must be unique within that Entity block. Duplicate `use` or duplicate `ref` union targets (`ref A | A`) are errors (`name-duplicate`).
- **No reserved keywords—only field key `id` is reserved**: Words like `from`, `to`, `none`, `status`, `summary`, or `policy` can all be used as field keys or option keys (because `(title)` distinguishes named items). Only the field key `id` is forbidden (reserved for instance identity).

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

- **Entity block item order is free**: Inside an `entity { … }` block, slots, fields, `invariant`, `use`, `policy`, `spec`, `method`, and child `entity` blocks can appear in any order. Only top-level declaration order carries meaning (it determines the order in `adm brief` `## Map`).
- **`ref` targets root Entities only**: You cannot `ref` a child Entity (neither in another Aggregate nor inside the same Aggregate).
- **Upstream `ref` requires top-level `use` first**: Before writing `ref home.Email`, declare `use home.Email` at top level. Referring to an un-used upstream Entity is an error (`ref-target-not-used`).
- **`date` accepts date or date-time**: Extended ISO 8601 `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.fff]][Z|±HH:MM]` (no space separator, no partial `YYYY-MM`).
- **`policy` always requires all three slots**: `summary`, `rule`, and `rationale` are mandatory regardless of placement (`model` block, Entity block, or top-level shared).
- **`repository markdown` requires `body`**: Every `body` field must be a root-level single `text` field (not `many`, not inside a child Entity).
- **Child Entities are data-only**: Only `summary`, `identity`, fields, and nested child Entities are allowed inside a child `entity`. Put `repository`, `invariant`, `use`, `policy`, `spec`, and `method` on the root.
- **`where` operators require surrounding spaces**: `<path> = <value>` (supported: `=`, `!=`, `>`, `>=`, `<`, `<=`, plus `<path> exists` and `<path> absent`). No quotes around `<value>`.
- **Skill `SKILL.md` frontmatter**: Must have `name` matching the skill directory's basename and a non-empty `description`.
- **Activities (`op` · `method` · `service`)**: All three share `<kind> <name> (<title>) { … }` with one of three forms: `description` (prose), `run` (+ optional `description`), or `skill` (alone; combining `skill` with `run` or `description` is `slot-conflict`). `run` commands execute without a shell (whitespace-split, single/double quotes group tokens, no pipes or variable expansion) via `adm run <target> [--] [args…]`.

### Slot Cardinality Summary

| Block | Required (exactly 1) | Optional (at most 1) | Repeatable (0+) |
|---|---|---|---|
| File | `model` (must be first) | — | top-level `entity`, `policy`, `service`, `use` |
| `model` | `summary` | — | `upstream`, `policy` |
| root `entity` | `summary`, `identity`, `repository` | — | field, `invariant`, `use <Policy>`, `policy`, `spec`, `method`, child `entity` |
| child `entity` | `summary`, `identity` | — | field, child `entity` |
| `policy` | `summary`, `rule`, `rationale` | — | — |
| `spec` | `criteria` | `where` (1+ conditions) | — |
| `op` · `method` · `service` | `skill` alone, or `run`/`description` (at least one; `skill` conflicts with `run` and `description`) | `run`, `skill`, `description` | — |
| top-level `use <alias>.<Entity>` block | — | — | `policy`, `use <Policy>`, `spec`, `method` *(no block on upstream Service)* |
| `text`·`number`·`date`·`ref` field | — | `description` | — |
| `group` field | 1+ sub-fields | `description` | sub-field |
| `choice` field | 1+ options | `description` | option |
| `choice` option | — | `description` | sub-field |
| `repository yaml`·`jsonl` | — | `path` | `op` |
| `repository markdown` | `body` | `path` | `op` |
| `repository external` | `id`, `op get` | — | `op` |

Field modifiers `many` and `required` may appear in either order (`text many required` or `text required many`).

---

## 3. Complete `.adm` Example

```adm
model travel-planner (Travel Planner) {
  summary Plans trips, manages bookings, and tracks budgets.
  upstream home ~/AgentHome

  policy ConfirmBeforePay (Confirm before paying) {
    summary Never finalize a payment without user confirmation.
    rule Present the total amount and cancellation terms and obtain explicit approval before booking.
    rationale Financial commitments are hard to reverse once confirmed.
  }
}

policy BudgetFirst (Budget first) {
  summary Keep bookings within the trip budget.
  rule Check remaining trip budget before adding a booking; align with the user if it would exceed the cap.
  rationale Discovering overruns after booking triggers cancellation fees.
}

use home.Email {
  spec BookingConfirmation (Booking confirmation email) {
    criteria Confirmation email from a hotel or airline containing a reservation number.
  }
  method draft-reply (Draft reply) {
    skill .adm/skills/draft-reply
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
  confirmation (Confirmation) ref home.Email

  invariant A confirmed booking must reference a confirmation email.
  use BudgetFirst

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

## 4. Instance Formats

Instance IDs for built-in media (`yaml`, `markdown`, `jsonl`) and child Entities must be **lowercase kebab-case** (`^[a-z0-9]+(-[a-z0-9]+)*$`).

### `yaml` (`adm_instances/<Entity>/<id>.yaml`)

- **No `id` key inside the file**—the filename without `.yaml` is the `id` (`.yml` is an error).
- **Child Entities are maps keyed by child `id`** under the child Entity's exact name (e.g., `Day: { day-1: { ... } }`)—**never** an anonymous YAML list.
- **`choice` is the option key**, or a single-key map `{ <option>: { <sub-fields> } }` when the option has sub-fields—**never** a discriminator field like `{ kind: card }`. If an option's sub-fields are all optional and omitted, either `card` or `card: {}` is valid.
- **`group many`** is a YAML list of maps.
- **Typed by declaration**: `adm` interprets values according to the declared type, ignoring YAML tags (`!!str`, `!!int`). Quote strings only when YAML syntax requires it (e.g., `"0482"` if you want explicit clarity, `: `, ` #`).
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
confirmation: home.Email/abc123@mail.gmail.com
```

```yaml
# adm_instances/LodgingBooking/kyoto-ryokan.yaml
trip: Trip/osaka-2026
checkin: 2026-05-05
status: confirmed
payment: onsite                # choice option without sub-fields
```

### `markdown` (`adm_instances/<Entity>/<id>.md`)

- Non-`body` root fields and all child Entities go in YAML frontmatter (`--- ... ---`). Omit frontmatter only when no frontmatter fields are set and none are `required`.
- Each `body` field becomes a `## <field_key>` section (subheadings inside must start at `###`).
- H1 (`#`), undeclared `##`, duplicate `##`, orphan text outside sections, and putting a `body` field inside frontmatter are all errors (`markdown-structure`).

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
{"id":"namba-hotel","trip":"Trip/osaka-2026","checkin":"2026-05-03","status":"confirmed","payment":{"card":{"last4":"0482"}},"confirmation":"home.Email/abc123@mail.gmail.com"}
{"id":"kyoto-ryokan","trip":"Trip/osaka-2026","checkin":"2026-05-05","status":"confirmed","payment":"onsite"}
```

### `external` (`op get`)

- `op get` prints one canonical JSON object (same shape as `jsonl`; top-level `"id"` is optional and, if present, must match the requested `<id>`).
- For a missing target, `op get` must print `null` and exit `0`. Non-zero exit indicates a runtime error.

---

## 5. Fixing `adm check` Diagnostics

`adm check` runs three layers in order. Local Layer 1 errors skip Layers 2–3 (upstream declaration errors are isolated to references touching that upstream).

| Layer | Common diagnostic codes | How to fix |
|---|---|---|
| **1. Declarations** | `syntax-error`, `slot-missing`, `slot-duplicate`, `slot-conflict`, `root-only-item`, `name-duplicate`, `reserved-key` | Fix syntax/spacing, missing/conflicting slots (e.g., `skill` cannot combine with `run` or `description`), remove root-only items from child Entities, rename duplicates (including `op`/`method` collisions) or `id` field. |
| **1. References & Links** | `ref-target-unknown`, `ref-target-not-root`, `ref-target-not-used`, `ref-cycle`, `policy-unknown`, `policy-unused` | Target a root Entity; add top-level `use <alias>.<Entity>` before `ref`; break Entity-kind `ref` cycles; attach or remove unused top-level Policies. |
| **1. Paths & Skills** | `path-invalid`, `path-overlap`, `body-invalid`, `skill-invalid`, `run-command-missing`, `upstream-invalid`, `use-target-unknown`, `use-block-invalid`, `where-invalid` | Keep `path` inside model root and outside `.adm/` (`.jsonl` suffix for `jsonl`); keep `skill` inside model root (convention: `.adm/skills/<name>`) with `SKILL.md` frontmatter `name` matching folder name; verify executable on `PATH` or relative to model root; fix `where` field path/operator/value type. |
| **1. Warnings** | `text-leading-quote`, `activity-description-long` | Remove leading `"`/`:` if unintentional; move >10-line activity (`op`·`method`·`service`) `description` to a Skill. |
| **2. Closed Places** | `undeclared-entry`, `orphan-attachment` *(warning)* | Move stray files/symlinks/dotfiles out of `adm_instances/` or custom `path` (only `.DS_Store`, `._*`, `.gitkeep` are ignored); rename `.yml` to `.yaml`; clean up or restore body for orphan `<id>/` folders. |
| **3. Instances** | `parse-error`, `duplicate-key`, `markdown-structure`, `id-invalid`, `id-duplicate`, `undeclared-key`, `required-missing`, `type-mismatch`, `choice-unknown`, `ref-invalid`, `ref-missing`, `upstream-unavailable` | Fix malformed YAML/JSONL/Markdown, lowercase kebab-case IDs, remove undeclared keys, fill required fields, match declared type/choice/ref target, or check upstream health. |
| **Import / External** | `id-exists`, `medium-unfit`, `external-get-failed`, `external-get-skipped` *(warning)* | Remove conflicting IDs before `adm import`; for `medium-unfit` on `markdown`, clean incompatible body lines (`#`/`##` at line start, `\r`, leading/trailing blank lines) or keep `yaml`/`jsonl`; fix failing `op get`. |
