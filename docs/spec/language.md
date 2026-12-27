# `adm` Declaration Language Specification

- **Document**: `docs/spec/language.md`
- **Target Baseline**: `adm v0.2.0`
- **Related Specs**: [Index](index.md) · [Storage & Awareness](storage-and-awareness.md) · [Diagnostics](diagnostics.md) · [Protocol](protocol.md)

This document specifies the syntax, scoping, type system, `ref` rules, `where` query semantics, rules, and activities of `.adm` declaration files (`.adm/model.adm`).

---

## 1. File Location, Encoding, and Blank State

1. A model's declaration file MUST reside at `<model-root>/.adm/model.adm`.
2. The file MUST be valid UTF-8. An optional leading UTF-8 Byte Order Mark (`U+FEFF`) MUST be stripped before parsing. Invalid UTF-8 bytes MUST be reported as `syntax-error` at the 1-based line and column of the first invalid byte.
3. Line endings MAY be LF (`\n`) or CRLF (`\r\n`). A trailing `\r` before `\n` MUST be stripped from every line.
4. **Undeclared (blank) file**: A file containing only blank lines (spaces/tabs) and `#` comment lines is a valid **undeclared** state (as created by `adm init`), NOT a `syntax-error`. Commands MUST treat it according to their undeclared-model contract (for example, `brief` sets `model_declared: false`, `check` emits `Note::NoModelDeclared` with exit code `0`, and strict commands fail with `no-model-declared`).

---

## 2. Lexical Structure

`.adm` is a **line-oriented** language. Every structural declaration begins on its own line; statements are never separated by semicolons.

### 2.1 Whitespace and Comments

- Horizontal whitespace (`WS`) consists strictly of ASCII space (`0x20`) and horizontal tab (`0x09`).
- A line whose first non-`WS` character is `#` is a comment line and MUST be ignored outside of multi-line `"""` text blocks.
- Blank lines (containing only `WS`) MUST be ignored outside of multi-line `"""` text blocks.
- Inline `#` comments at the end of declaration lines are **NOT** supported: `#` inside a text slot or title is literal content.

### 2.2 Tokens

```ebnf
NAME        = ( ALPHA | DIGIT | "_" | "-" ) { ALPHA | DIGIT | "_" | "-" } ;
QNAME       = NAME [ "." NAME ] ;
PATH        = NAME { "." NAME } ;
TITLE       = "(" TITLE_INNER ")" ;
OPEN        = WS "{" [ WS ] ;
CLOSE       = [ WS ] "}" [ WS ] ;
```

- **`NAME`**: Non-empty ASCII sequence matching `[A-Za-z0-9_-]+`. Used for model names, Entity names, field keys, choice option keys, Policy/Spec/Method/Service/Op names.
- **`TITLE`**: Enclosed in `(` and `)`. Nested balanced parentheses `( ... )` inside `TITLE` MUST be supported. Leading and trailing whitespace inside the outer parentheses MUST be trimmed; an empty trimmed title MUST be rejected with `syntax-error`.
- **`REST`**: The remainder of the line after at least one `WS` character, with trailing `WS` trimmed. Must be non-empty.

### 2.3 Text Slots (`TEXT` and `ONE_LINE_TEXT`)

Text slots (`summary`, `identity`, `description`, `rule`, `rationale`, `criteria`, `invariant`, `id`) come in two forms:

1. **Single-line text**: `<keyword> <WS> <non-empty rest of line>`.
   - Trailing `WS` is trimmed.
   - Quotes are NOT delimiters. If a single-line text value starts with `"` or `:`, the parser MUST accept it and emit a `text-leading-quote` warning.
2. **Multi-line text (`"""`)**: Allowed on all text slots **except `summary`**, which is strictly `ONE_LINE_TEXT` (writing `summary """` MUST produce `syntax-error`).
   - The opening line MUST end with `"""` (after `WS`).
   - The closing line MUST consist solely of optional leading `WS` followed by `"""` and optional trailing `WS`.
   - **Dedent rule**: Let `indent` be the exact leading `WS` prefix of the closing `"""` line. Every non-blank line inside the block MUST begin with `indent` (otherwise `syntax-error`), and `indent` MUST be stripped from each non-blank line. Blank lines become empty strings `""`.
   - The resulting text MUST NOT be empty or whitespace-only (`syntax-error`).
   - Unclosed `"""` MUST produce `syntax-error`.

### 2.4 Nesting Safety Limit

Opening a `{ ... }` block when current block nesting depth has reached `MAX_DEPTH` (`128`) MUST fail with `syntax-error`.

---

## 3. Concrete Grammar (EBNF)

```ebnf
file          = model_block { top_item } ;

model_block   = "model" WS NAME WS TITLE OPEN EOL
                  { model_item }
                CLOSE EOL ;
model_item    = "summary" WS ONE_LINE_TEXT EOL
              | policy_block ;

top_item      = entity_block
              | service_block ;

entity_block  = "entity" WS NAME WS TITLE OPEN EOL
                  { entity_item }
                CLOSE EOL ;
entity_item   = "summary" WS ONE_LINE_TEXT EOL
              | "identity" WS TEXT EOL
              | "invariant" WS TEXT EOL
              | repository_stmt
              | field_stmt
              | policy_block
              | spec_block
              | method_block
              | entity_block ;

repository_stmt = "repository" WS MEDIUM [ OPEN EOL { repo_item } CLOSE ] EOL ;
MEDIUM          = "yaml" | "markdown" | "jsonl" | "external" ;
repo_item       = "path" WS REST EOL                      (* yaml, markdown, jsonl *)
                | "body" WS NAME { WS NAME } EOL          (* markdown only *)
                | "id" WS TEXT EOL                        (* external only *)
                | op_block ;                              (* all media *)

field_stmt    = NAME WS TITLE WS type_expr { WS field_mod }
                [ OPEN EOL { field_item } CLOSE ] EOL ;
type_expr     = "text"
              | "number"
              | "date"
              | "choice"
              | "group"
              | "ref" WS QNAME { [ WS ] "|" [ WS ] QNAME } ;
field_mod     = "many" | "required" ;

(* field_item depends on type_expr: *)
(*   scalar/ref: "description" WS TEXT EOL *)
(*   group:      "description" WS TEXT EOL | field_stmt *)
(*   choice:     "description" WS TEXT EOL | option_stmt *)

option_stmt   = NAME WS TITLE [ OPEN EOL { option_item } CLOSE ] EOL ;
option_item   = "description" WS TEXT EOL
              | field_stmt ;

policy_block  = "policy" WS NAME WS TITLE OPEN EOL
                  { "summary" WS ONE_LINE_TEXT EOL
                  | "rule" WS TEXT EOL
                  | "rationale" WS TEXT EOL }
                CLOSE EOL ;

spec_block    = "spec" WS NAME WS TITLE OPEN EOL
                  { "criteria" WS TEXT EOL
                  | where_block }
                CLOSE EOL ;

where_block   = "where" OPEN EOL
                  { condition_line EOL }
                CLOSE EOL ;
condition_line = PATH WS ( "exists" | "absent" )
               | PATH WS ( "=" | "!=" | ">" | ">=" | "<" | "<=" ) WS REST ;

method_block  = "method"  WS NAME WS TITLE OPEN EOL { activity_item } CLOSE EOL ;
service_block = "service" WS NAME WS TITLE OPEN EOL { activity_item } CLOSE EOL ;
op_block      = "op"      WS NAME WS TITLE OPEN EOL { activity_item } CLOSE EOL ;
activity_item = "description" WS TEXT EOL
              | "run" WS REST EOL
              | "skill" WS REST EOL ;
```

### 3.1 Keyword vs. Field/Option Disambiguation

Inside `entity`, `group`, `choice`, and option blocks, a field key or choice option key MAY coincide with a slot keyword (`summary`, `identity`, `invariant`, `description`) or a declaration keyword (`policy`, `spec`, `method`, `entity`, `repository`, `use`). Disambiguation MUST follow these rules:

1. In `entity`, `group`, `choice`, and option blocks, if the first word is followed by `WS` and `(`, the parser attempts to parse a `field_stmt` (or `option_stmt` in a `choice` block).
2. If the first word is a text-slot keyword for that block (`summary`, `identity`, `invariant` in `entity`; `description` in `group`/`choice`/option) and is followed by `(`, it is parsed as a field/option if the full field/option header parses cleanly; otherwise it is treated as the text slot whose text begins with `(`.
3. Inside a `choice` block, writing a field header (`key (Title) type`) instead of an option (`key (Title)`) MUST produce `syntax-error` directing sub-fields into an option block.

### 3.2 `v0.1` Removed Construct Recognition

To report clear upgrade diagnostics in a single pass without cascading syntax errors, the parser MUST recognize the following removed `v0.1` forms and record them for Layer 1 transition errors instead of stopping with `syntax-error`:

- `upstream ...` inside `model { ... }` → `removed-upstream`
- Top-level `use ... [ { ... } ]` → `removed-use`
- `use ...` inside `entity { ... }` → `removed-use`
- Top-level `policy ... { ... }` → `removed-shared-policy`
- Dotted `ref <alias>.<Entity>` target (`QNAME` containing `.`) → `removed-cross-model-ref`

---

## 4. Element Structure, Slots, and Cardinality

Cardinality of slots is enforced in **Layer 1** (not during parsing) so all declaration errors are reported together. Missing required slots emit `slot-missing`; duplicate single-occurrence slots emit `slot-duplicate`; mutually exclusive slots emit `slot-conflict`.

### 4.1 `model` Block

- MUST appear first in the file and MUST appear **exactly once** (a second `model` block is a `syntax-error`).
- `summary`: **required, exactly 1** (single-line).
- `policy`: **0 or more** (model-wide policies, `scope: "model"`).

### 4.2 Root `entity` vs. Child `entity`

Role is determined strictly by nesting position:
- Top-level `entity` → **Aggregate root** (`role: "root"`).
- Nested `entity` inside another `entity` (at any depth) → **Child Entity** (`role: "child"`).

| Slot / Member | Root `entity` | Child `entity` |
|---|---|---|
| `summary` | required (1, one-line) | required (1, one-line) |
| `identity` | required (1) | required (1) |
| `repository` | required (1) | **forbidden** (`root-only-item`) |
| Fields | 0 or more | 0 or more |
| Nested `entity` | 0 or more | 0 or more |
| `invariant` | 0 or more | **forbidden** (`root-only-item`) |
| `policy` | 0 or more (`scope: "entity"`) | **forbidden** (`root-only-item`) |
| `spec` | 0 or more | **forbidden** (`root-only-item`) |
| `method` | 0 or more | **forbidden** (`root-only-item`) |

### 4.3 `repository` Declaration

Allowed sub-items per medium (disallowed sub-items are `syntax-error`):

| Medium | Allowed Sub-Items | Required Sub-Items |
|---|---|---|
| `yaml` | `path` (0..1), `op` (0..*) | none (block optional) |
| `markdown` | `path` (0..1), `body` (1), `op` (0..*) | `body` (`slot-missing` if omitted) |
| `jsonl` | `path` (0..1), `op` (0..*) | none (block optional) |
| `external` | `id` (1), `op` (1..*) | `id` and `op get` (`slot-missing` if omitted) |

Additional Layer 1 rules for `repository`:
- **`path`**: MUST be a valid model-root relative path (not starting with `/` or `~`, must not traverse above root via `..`, must not resolve to root itself, and its first segment MUST NOT be `.adm` case-insensitively). For `jsonl`, the normalized path MUST end with `.jsonl`. Violations emit `path-invalid`.
- **Non-overlapping places**: Resolved instance places of distinct root Entities (including a `jsonl` Entity's `<path-without-.jsonl>` attachment base) MUST NOT be equal or nested one inside another, compared **case-insensitively**. Violations emit `path-overlap`.
- **`body`** (`markdown` only): Lists one or more unique direct root field keys of the Entity. Each named field MUST exist on the root Entity, MUST have type `text`, and MUST NOT have `many`. Violations emit `body-invalid`.

### 4.4 `policy` Block

`adm v0.2.0` has a **two-tier Policy scope**:
1. Inside `model { ... }`: applies model-wide (`scope: "model"`).
2. Inside a root `entity { ... }`: applies to that Aggregate (`scope: "entity"`).

Every `policy` block MUST contain:
- `summary`: required (1, single-line)
- `rule`: required (1)
- `rationale`: required (1)

### 4.5 `spec` Block

Every `spec` block MUST contain:
- `criteria`: required (1)
- `where`: optional (0..1). When present, the `where` block MUST contain at least one condition (`slot-missing` if empty), and every condition MUST pass static condition checking (`where-invalid`).

### 4.6 Activities (`op`, `method`, `service`)

All three activity forms share one symmetric syntax and validation contract:
- Allowed slots: `description` (0..1), `run` (0..1), `skill` (0..1).
- At least one of `description`, `run`, or `skill` MUST be present (`slot-missing`).
- `skill` is mutually exclusive with both `run` and `description` (`slot-conflict`); a Skill package supplies its own description in `SKILL.md`.
- `run` and `description` MAY appear together (`run` defines the executable command; `description` explains purpose/usage).
- **Long description warning**: If a `description` spans more than 10 source lines (`line_count > 10`), the parser MUST emit an `activity-description-long` warning.
- **`skill` validation**: `<path>` MUST be a valid model-root relative path; `<root>/<path>/SKILL.md` MUST exist, be valid UTF-8, have YAML frontmatter with non-empty scalar `name` and `description`, and `name` MUST equal the final folder segment of the normalized `<path>`. Violations emit `skill-invalid`.
- **`run` validation**: The command string is tokenized (whitespace-separated with `'...'` and `"..."` grouping, no shell expansion). If the first token contains `/`, `<root>/<program>` MUST be an existing file. Otherwise, when a caller provides `PATH`, the program MUST be found as a file in one of the `PATH` directories (if `PATH` is not provided, bare program names are not judged). Tokenization errors or missing programs emit `run-command-missing`.

---

## 5. Naming Scopes and Reserved Keys

### 5.1 Scopes

| Scope | Members Sharing the Namespace | Duplicate Error |
|---|---|---|
| **Model top-level** | Root `entity` names, `service` names, model-level `policy` names | `name-duplicate` |
| **File-medium root Entities (case-insensitive)** | Root `entity` names whose `repository` is not `external` | `name-duplicate` (prevents filesystem collisions on case-insensitive filesystems) |
| **Inside an `entity` block** | Direct fields, direct child `entity` names, `policy` names, `spec` names, `method` names, and (for root Entities) `repository` `op` names | `name-duplicate` |
| **Inside a `group` block** | Direct sub-field keys of that `group` | `name-duplicate` |
| **Inside a `choice` block** | Option keys of that `choice` | `name-duplicate` |
| **Inside a `choice` option block** | Direct sub-field keys of that option | `name-duplicate` |
| **Inside a `ref` target list** | Target Entity names listed with `\|` | `name-duplicate` |

### 5.2 Reserved Key: `id`

- The identifier `id` is reserved for the instance identifier in canonical JSONL (`adm export`/`import` and `jsonl` files).
- Declaring a **direct field** named `id` on a root `entity` or child `entity` MUST emit `reserved-key`.
- Declaring a **child `entity`** named `id` MUST emit `reserved-key`.
- Sub-fields named `id` inside a `group` or `choice` option are **ALLOWED** (they do not collide with the enclosing Entity's instance `id`).

---

## 6. Type System

Every field has a `key`, `(title)`, one base `type`, optional `many` modifier (at most once; duplicate emits `slot-duplicate`), optional `required` modifier (at most once; duplicate emits `slot-duplicate`), and optional `description` (0..1).

| Type | Kind | Block Allowed? | Canonical Value Shape |
|---|---|---|---|
| `text` | Scalar | Optional (`description` only) | Non-blank UTF-8 string (trailing `\r`/`\n` stripped) |
| `number` | Scalar | Optional (`description` only) | Finite JSON decimal representable exactly in IEEE-754 `f64` (integers up to `±2^53 = ±9007199254740992`) |
| `date` | Scalar | Optional (`description` only) | ISO 8601 date (`YYYY-MM-DD`) or date-time (`YYYY-MM-DDTHH:MM[:SS[.f{1,9}]][Z\|±HH:MM]`) |
| `ref T1 [\| T2 ...]` | Reference | Optional (`description` only) | String `<Entity>/<id>` where `<Entity>` is one of the declared target root Entities |
| `choice` | Tagged union | **Required** (≥1 options; `slot-missing` if empty) | Option key string, or single-key map `{ "<option>": { <sub-fields> } }` |
| `group` | Structured record | **Required** (≥1 sub-fields; `slot-missing` if empty) | Map `{ <sub-fields> }` |

- **`many`**: Wraps the field's value into a non-empty ordered list (`minItems: 1` in canonical form). Empty lists normalize to absent. Empty elements inside a non-empty list are `type-mismatch`.
- **`required`**: The field MUST have a non-empty canonical value whenever its enclosing Entity, `group`, or chosen `choice` option is present.

### 6.1 `ref` Declaration Rules

1. Every target in `ref T1 | T2 ...` MUST be a **root `entity`** declared in the **same model**.
   - Target containing `.` (v0.1 cross-model `ref`) → `removed-cross-model-ref`.
   - Target is a child `entity` inside some Aggregate → `ref-target-not-root`.
   - Target does not exist as a root `entity` → `ref-target-unknown`.
2. **Type-level cycle prohibition**: Consider the directed graph whose vertices are root Entities and which has an edge `A → B` whenever `A` (at any nesting depth, including inside child Entities, `group`s, and `choice` options) declares a `ref` targeting `B`, with **self-loops `A → A` excluded**.
   - Self-references (`A → A`) are **ALLOWED**.
   - Any strongly connected component with 2 or more distinct root Entities MUST emit `ref-cycle` (one diagnostic per strongly connected component, reported on the closing edge of a shortest cycle from the component's lexicographically first member).

---

## 7. Path Resolution and `where` Semantics

`spec where` and `adm search --where` share the **exact same** path resolver, static checker, and runtime evaluator.

### 7.1 Dotted Path Resolution

Starting from a root Entity `E`, a dotted path `s_1.s_2...s_k` is resolved step by step:

1. From an `entity` scope:
   - In query contexts (`spec where`, `adm search --where`, `adm search --show`), `id` resolves to that Entity's instance identifier (`QueryTarget::Id`) and cannot be traversed further.
   - A direct field key resolves to that field.
   - A direct child `entity` name resolves to that child Entity scope.
2. From a `group` field scope: resolves a direct sub-field key.
3. From a `choice` field scope: resolves an option key, entering that option's sub-field scope. A path MUST NOT end at an option key (write `<choice> = <option>` instead).
4. From a scalar or `ref` field scope: no further traversal is allowed.

### 7.2 Operators and Static Compatibility

Supported operators (spaces MUST surround every operator):

| Operator | Arity | Allowed Target Types | Static Value Validation |
|---|---|---|---|
| `exists`, `absent` | Unary (no value) | Any field (`text`, `number`, `date`, `ref`, `choice`, `group`) or child `entity`; **NOT** `id` / `<Child>.id` | Must have no value |
| `=`, `!=` | Binary | `id`, `<Child>.id`, `text`, `number`, `date`, `ref`, `choice`; **NOT** `group` or child `entity` | `number`: valid JSON decimal; `date`: valid ISO 8601 date; `choice`: declared option key; `ref`: valid `<Entity>/<id>` whose `<Entity>` is in the field's declared targets |
| `>`, `>=`, `<`, `<=` | Binary | `number`, `date` only | `number`: valid JSON decimal; `date`: valid ISO 8601 date |

In `spec where`, any invalid path, operator, or value emits `where-invalid`. In `adm search --where`, it returns an `invalid-argument` error (exit `2`).

### 7.3 Evaluation Semantics

All conditions in a `where` block (and all `--where` / `--spec` conditions in `adm search`) are combined by logical **AND**. There is no `OR` operator.

#### 7.3.1 Grouping and Existential Witnessing

Conditions sharing the same leading segment are grouped together so that multiple conditions traversing the **same** child `entity` or structured `many` field (`many group` or `many choice` with option sub-fields) MUST be satisfied by the **same element**:
- For a child `entity` `C` with nested conditions `C.a = 1` and `C.b = 2`: true iff there exists at least one instance of `C` satisfying both `a = 1` and `b = 2`.
- For a structured `many` field `items`: true iff there exists at least one element of `items` satisfying all nested conditions on `items`.
- For a `many` scalar field with multiple range operators (`>`, `>=`, `<`, `<=`): all range conditions on that field MUST be satisfied by the **same element**.
- For a `many` scalar field with `=`: true iff **at least one** element equals the value (`∃`).
- For a `many` scalar field with `!=`: true iff **no** element equals the value (`¬∃`), including when the list is empty/absent.

#### 7.3.2 Container-Existence Premise

For every nested path (across `group`, `choice` option sub-fields, `many` structs, and child `entity`):
- Inner conditions are evaluated **only if** the enclosing container exists (and for a `choice` branch, only if that exact option is chosen).
- If the enclosing `group` is absent, the `choice` is absent or selects a different option, the `many` list is empty, or the child `entity` has no instances, **every condition on a sub-path evaluates to `false`**—including `absent` and `!=`.
- To test absence of the container itself, write `<container> absent`.

#### 7.3.3 Open-Slot `!=` Semantics

When the enclosing container **exists** (including the root Entity itself):
- On a single-valued field, `f != X` evaluates to `true` when `f` is absent/empty, as well as when `f` holds a valid value not equal to `X`.
- On a `many` scalar field, `f != X` evaluates to `true` when `f` is absent/empty or when no element equals `X`.
- To require a present value different from `X`, combine `f exists` and `f != X`.

#### 7.3.4 Scalar Comparison Rules

- **`text`, `ref`, `choice`, `id`**: Exact UTF-8 string equality (`=` / `!=`).
- **`number`**: Numeric `f64` ordering (`10 = 10.0` is true).
- **`date`**: Three date kinds exist: `Date` (`YYYY-MM-DD`), `Local` (`YYYY-MM-DDTHH:MM...` without offset), and `Offset` (`YYYY-MM-DDTHH:MM...Z|±HH:MM`):
  - `Date` vs. `Date`, `Date` vs. `Local`, `Date` vs. `Offset`: compared strictly by the written calendar date (`YYYY-MM-DD`).
  - `Local` vs. `Local`: compared by local date-time.
  - `Offset` vs. `Offset`: compared by UTC instant (`2026-05-03T10:00+09:00 = 2026-05-03T01:00Z` is true).
  - `Local` vs. `Offset`: **incomparable** (cannot be ordered without assuming a timezone). The comparison MUST NOT match and MUST flag the instance as `incomparable` (reported via `Note::IncomparableDates`), unless another condition in the `AND` conjunction is definitively `false` (or for `many !=`, another element is definitively equal).

#### 7.3.5 Invalid-Slot Honesty

If a field or ancestor container in an instance held an invalid written value (dropped during Layer 3 canonicalization):
- The instance MUST NOT falsely satisfy `absent`, `!=`, or non-matching conditions on that path.
- Unless another condition is definitively `false`, the evaluation MUST return `matched: false` with `invalid: true`, causing callers to report `Note::InvalidValues`.
