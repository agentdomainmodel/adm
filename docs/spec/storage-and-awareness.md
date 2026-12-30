# `adm` Storage, Canonical Form & Awareness Specification

- **Document**: `docs/spec/storage-and-awareness.md`
- **Target Baseline**: `adm v0.3`
- **Related Specs**: [Index](index.md) · [Declaration Language](language.md) · [CLI Contract](cli.md) · [Diagnostics](diagnostics.md)

This document specifies the model root filesystem layout, closed-place rules, canonical instance data model, the four repository media (`yaml`, `markdown`, `jsonl`, `external`), `<id>/` attachment folders, symbolic link prohibition, atomic `import`/`export`, the derived index, and `.admaware` cross-model awareness.

---

## 1. Model Root Layout

A directory is an `adm` **model root** if and only if it contains a `.adm/` subdirectory.

| Path inside `<model-root>` | Classification | Normative Rules |
|---|---|---|
| `.adm/model.adm` | Closed (Declaration) | Single source of truth for model declarations ([Declaration Language](language.md)). |
| `.adm/import-<pid>-<seq>/` | Transient staging | Temporary `0700` staging directory created during `adm import`. Leftovers from interrupted runs emit `stale-import`. |
| `.adm/skills/`, `.adm/scripts/` | Model assets | Convention for Skill packages and `run` scripts (not closed instance places). |
| `adm_instances/` | Closed (Default places) | Default root for built-in file media. MUST hold **only** declared Entity places and their `jsonl` attachment base folders. |
| Custom `repository` `path` | Closed (Declared place) | Resolved model-relative folder (`yaml`/`markdown`) or `.jsonl` file (`jsonl`) plus its `<path-without-.jsonl>/` attachment base. MUST NOT reside inside `.adm/`. |
| `.admaware` | Open (Local awareness) | Optional plain-text file at the model root listing read-only targets in other models. Outside `.adm/`; MUST NOT be bundled when sharing a model. |
| All other paths | Open world | Ignored by `adm` storage validation. |

---

## 2. Instance Identifiers and Addresses

### 2.1 Built-In Instance Identifiers (`is_instance_name`)

Every root instance stored in a built-in file medium (`yaml`, `markdown`, `jsonl`) and every child `entity` instance key inside any Aggregate MUST satisfy lowercase kebab-case:

```ebnf
INSTANCE_ID = SEGMENT { "-" SEGMENT } ;
SEGMENT     = ( "a".."z" | "0".."9" ) { "a".."z" | "0".."9" } ;
```

Equivalently: non-empty, ASCII lowercase letters (`a-z`), ASCII digits (`0-9`), and single hyphens (`-`) between segments—no leading `-`, no trailing `-`, no consecutive `--`, no uppercase, no underscores. Violations emit `id-invalid`.

### 2.2 Instance Addresses (`<Entity>/<id>`)

An intra-model instance address has the form `<Entity>/<id>`, split at the **first** `/`:
- `<Entity>` MUST match `NAME` (`[A-Za-z0-9_-]+`) and MUST refer to a declared **root `entity`** of the current model.
- `<id>` MUST be non-empty.
- For built-in file media, `<id>` MUST satisfy `INSTANCE_ID`.
- For `external` media, `<id>` MAY contain any characters including `/` (for example, `Issue/org/repo#42` or `Receipt/2026/05-hotel.pdf`), governed by the repository's `id` prose specification.

---

## 3. Canonical Data Model & Normalization

All media parse into a raw tree and pass through **one** canonical interpreter (`Interp`) guided by the Entity's declaration.

### 3.1 Empty-Value Normalization

The following raw values normalize to **absent** (omitted from canonical form) in every type:
- Unquoted YAML `null`, `~`, or empty scalar (`key:`); JSON `null`.
- Whitespace-only strings (for scalar/ref/choice fields).
- Empty sequences (`[]`) for `many` fields.
- Empty maps (`{}`) for `group` and `choice` fields.
- A `group` whose sub-fields all normalize to absent (and had no invalid values).

If a `required` field normalizes to absent, Layer 3 MUST emit `required-missing` (at the key's location if written empty, or at the enclosing instance/container's location if omitted). A field whose written value was invalid emits its type/ref/choice error **once** and MUST NOT additionally emit `required-missing`.

### 3.2 Canonical JSON Representation

The canonical JSON object of an Entity instance (root or child) MUST satisfy:
- **No `"id"` inside the canonical body**: Instance identity lives in the filename (`yaml`/`markdown`), the parent child-Entity map key, or the `"id"` field added alongside canonical fields in `jsonl` / `adm export`.
- **Declaration order**: Fields appear in declared order, followed by child `entity` maps in declared order.
- **`text`**: String with trailing `\r` and `\n` characters stripped.
- **`number`**: Finite JSON decimal (matches RFC 8259 number grammar: no leading `+`, no leading zeros like `01`, no underscores, no `0x`, no `NaN`/`Infinity`). Integers within `[-2^53, 2^53]` (`±9007199254740992`) serialize as JSON integers. Any integer outside `±2^53` or any decimal that cannot round-trip through IEEE-754 `f64` without rounding (such as `9007199254740993`, `9007199254740993.0`, `1e-400`) MUST be rejected with `type-mismatch`. In YAML, quoted number strings (`"42"`) MUST be rejected with `type-mismatch` (numbers MUST be unquoted).
- **`date`**: String matching `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.f{1,9}]][Z|±HH:MM]` with valid Gregorian calendar date, valid wall-clock time (`00:00:00`–`23:59:59`), and valid offset (`±00:00`–`±23:59`). Written string is preserved verbatim.
- **`ref`**: String `<Entity>/<id>` whose `<Entity>` is in the field's declared target list (`ref-invalid` otherwise). Existence of the target is checked separately (`ref-missing`).
- **`choice`**:
  - Option without populated sub-fields: JSON string `"<option>"`.
  - Option with populated sub-fields: single-key JSON object `{ "<option>": { <sub-fields> } }`.
  - Unknown option key emits `choice-unknown`. Map with >1 keys emits `type-mismatch`.
- **`group`**: JSON object `{ <sub-fields> }`.
- **`many`**: Non-empty JSON array `[ ... ]` (`minItems: 1`). Every element MUST be non-empty; blank strings, `null`, empty maps, or `group` elements whose sub-fields are all empty MUST emit `type-mismatch`.
- **Child `entity`**: Keyed by the child Entity's `NAME`, value is a JSON object mapping `<child-id>` (satisfying `INSTANCE_ID`) to that child's canonical JSON object.
- **Closed keys**: Any key not declared as a field or direct child `entity` MUST emit `undeclared-key`.

### 3.3 Invalid-Slot Tracking

When a declared field or child-Entity slot holds an invalid written value and is omitted from canonical form, the interpreter MUST record its `(child_path, field_path)` in `invalid_slots` (persisted in the derived index) so queries and reference lookups do not treat dropped invalid values as genuinely absent.

---

## 4. Built-In File Media

All built-in files MUST be valid UTF-8. An optional leading UTF-8 BOM (`U+FEFF`) MUST be stripped on read. Invalid UTF-8 MUST emit `parse-error` at the 1-based line and column of the first invalid byte.

### 4.1 `yaml` Medium

- **Default place**: `adm_instances/<Entity>/`
- **File naming**: `<place>/<id>.yaml` (strictly `.yaml`; `.yml` files emit `undeclared-entry` with a hint to rename to `.yaml`).
- **Parsing rules**:
  - Exactly **one** YAML document per file (multiple documents emit `parse-error`). An empty document parses as an empty map.
  - **No type coercion**: YAML tags (such as `!!str`, `!!int`) are ignored; scalars keep their raw written text and style (`Plain`, `Quoted`, `Block`), so `"yes"`, `001234`, and `2026-05-03` stay strings under `text`/`date`, while `null`/`~`/empty plain scalars are null only when unquoted (`"null"` is the string `"null"`).
  - **Duplicate keys**: Any duplicate mapping key at any depth MUST emit `duplicate-key`.
  - **Non-scalar map keys**: MUST emit `parse-error`.
  - **Safety limits**: Nesting past `MAX_DEPTH` (`128`) or alias unfolding past `MAX_ALIAS_NODES` (`100,000`) MUST emit `parse-error`.
- **Canonical serialization** (used by `adm import` and `adm read`):
  - Multi-line `text` without control/BOM/Unicode-line-separator characters serializes as a literal block scalar (`|-`, `|`, `|+`, with explicit indentation indicator `2` if leading spaces/newlines require it).
  - Single-line `text` serializes plain when round-trip safe, otherwise double-quoted with escapes.

### 4.2 `markdown` Medium

- **Default place**: `adm_instances/<Entity>/`
- **File naming**: `<place>/<id>.md`
- **Document structure**:
  1. **Optional YAML frontmatter**: Begins on line 1 with `---` (trailing whitespace allowed) and closes on a subsequent line `---`. Unclosed frontmatter emits `parse-error`. Parsed with the `yaml` rules above (line numbers shifted by the opening `---`). Frontmatter MUST be a YAML mapping (or empty/null).
  2. **Body sections (`## <key>`)**: Everything after the closing `---` (or from line 1 if no frontmatter) is parsed as CommonMark (`pulldown-cmark`) to identify top-level headings outside fenced code blocks and nested containers:
     - **H1 headings (`# ...`)**: Forbidden anywhere at top level; MUST emit `markdown-structure`.
     - **Orphan text / blocks before the first `##`**: Forbidden (including paragraphs, lists, rules, HTML, H3+, and link reference definitions before the first `##`); MUST emit `markdown-structure`.
     - **H2 headings (`## <key>` or Setext H2)**: Each H2 starts a body field section. The key is extracted verbatim from the raw heading text (preserving inline markup, escapes, and entities; ATX optional closing `#` sequences preceded by whitespace are stripped) so headings like `## **a**` or `## a\_b` are NEVER silently mangled into matching a field key.
     - Leading and trailing blank lines inside each section are trimmed. Content inside a section (including `###` subheadings, fenced code blocks containing `##`, and link reference definitions) is preserved verbatim.
  3. **Frontmatter vs. `body` partition**:
     - Every field listed in `repository markdown { body ... }` MUST appear only as a `## <key>` section; placing a `body` field in frontmatter MUST emit `markdown-structure`.
     - Every `## <key>` section MUST name a declared `body` field; unknown section keys MUST emit `markdown-structure`.
     - Duplicate `## <key>` sections MUST emit `markdown-structure`.
- **Canonical serialization**: Frontmatter (omitted if empty) containing non-`body` fields and child Entities in YAML form, followed by `## <key>\n<text>\n` sections in declared `body` order for each non-empty `body` field.

### 4.3 `jsonl` Medium

- **Default place**: `adm_instances/<Entity>.jsonl` (custom `path` MUST end in `.jsonl`).
- **Structure**:
  - One UTF-8 JSON object per non-blank line (`\n` or `\r\n` terminated; blank/whitespace-only lines are ignored).
  - Leading UTF-8 BOM on line 1 MUST be stripped before parsing and excluded from byte-offset indexing.
  - Each line MUST parse as a strict JSON object (`parse-error` otherwise; duplicate keys emit `duplicate-key`; nesting > `MAX_DEPTH` emits `parse-error`; non-UTF-8 lines emit `parse-error` and are recorded as unread lines).
  - Every JSON object MUST contain `"id"` as a JSON string satisfying `INSTANCE_ID` (`id-invalid` otherwise; missing or non-string `"id"` drops the line as unread).
  - Duplicate `"id"` values across lines of the same file MUST emit `id-duplicate` on subsequent occurrences (the first occurrence owns the `id`).
  - Canonical export (`adm export`) writes `"id"` first, followed by canonical fields and child Entities in declared order, sorted ascending by `id`.

### 4.4 `external` Medium

An `external` Entity delegates instance storage to an outside system declared via `repository external { id ... op get { ... } ... }`.

- `adm` does NOT manage files, closed places, or derived index rows for `external` Entities.
- **`op get` machine contract** (when `op get` declares `run`):
  - Executed via `adm`'s shell-free runner with working directory and `ADM_ROOT` set to `<model-root>`, passing `<id>` as the sole appended argument, under the captured execution guards (`30s` timeout, `1 MiB` `stdout`, `1 MiB` `stderr`).
  - Exit code MUST be `0`; `stdout` MUST be valid UTF-8.
  - `stdout` trimmed MUST be either:
    - Literal `null` → instance does not exist (`not-found` on `read`/`check`, `ref-missing` on `--check-external`).
    - A single JSON object (strict JSON, no duplicate keys).
  - If the returned JSON object includes `"id"`, it MUST be a string strictly equal to the requested `<id>` (`id-invalid` otherwise) and is stripped before field interpretation.
  - **Typed vs. Pass-through**:
    - If the Entity declares at least one field or child `entity`, the returned object is validated and canonicalized through `Interp` (Layer 3 diagnostics reported under location `op get <Entity>/<id>`).
    - If the Entity declares **no** fields and **no** child Entities, the JSON object is passed through as-is.
  - Any execution error, non-zero exit, non-UTF-8 output, non-JSON output, or non-object JSON value fails with `run-failed` (`adm read`) or `external-get-failed` (`adm check`).
- When `op get` declares `skill` or prose `description` only (no `run`), `adm` MUST NOT attempt execution: `adm read` returns `agent-activity` (exit `1`), and `adm check` emits warning `external-get-skipped`.

---

## 5. Closed Places, Attachments, and Symbolic Link Prohibition

### 5.1 Ignored OS/Git Metadata

Inside closed places, the exact names `.DS_Store`, `.gitkeep`, and any name starting with `._` MUST be silently ignored.

### 5.2 Refused Entries in Closed Places

Inside `adm_instances/`, any `yaml`/`markdown` Entity folder, or any `jsonl` attachment base folder (`<place-without-.jsonl>/`), the following entries MUST be refused with `undeclared-entry`:
- Any **symbolic link** (see §5.4).
- Any entry whose filename is not valid UTF-8.
- Any other hidden entry (starting with `.`).
- Inside `adm_instances/`: any file or folder that is not a declared Entity place (or a declared `jsonl` Entity's attachment base folder).
- Inside a `yaml` or `markdown` Entity folder: any file not ending in `.yaml` / `.md`, or any subdirectory whose name does not satisfy `INSTANCE_ID`.
- Inside a `jsonl` attachment base folder: any non-directory entry, or any directory whose name does not satisfy `INSTANCE_ID`.

### 5.3 `<id>/` Attachment Folders

- Instance-owned attachments live in `<place>/<id>/` for `yaml`/`markdown` (e.g., `adm_instances/Trip/osaka-2026/`) and `<place-without-.jsonl>/<id>/` for `jsonl` (e.g., `adm_instances/Log/entry-1/`).
- Child Entity attachments live inside the root's `<id>/` folder (e.g., `<id>/<Child>/<child-id>/`). `adm` does not police files inside `<id>/` itself.
- An `<id>/` directory satisfying `INSTANCE_ID` for which no corresponding instance `<id>` exists MUST emit a warning `orphan-attachment`.

### 5.4 Symbolic Link Prohibition

`adm` MUST NOT follow symbolic links anywhere inside closed places—including:
- `adm_instances` itself,
- any path component along a custom `repository` `path` or `jsonl` attachment base (`symlink_along`),
- any instance file (`.yaml`, `.md`, `.jsonl`) or `<id>/` folder inside a closed place.

Consequences of a detected symbolic link in a closed place:
- **`adm check`**: Emits `undeclared-entry` error on the symlink path.
- **`adm read` / `adm search` / `adm brief` / `adm model` / `adm impact`**: Skips reading the symlinked place/file and records it in `unreadable_places` (`Note::UnreadablePlaces`); `adm read` / single `adm check` MUST report `parse-error` rather than `not-found`.
- **`adm export`**: Refuses with `export-blocked` (exit `1`).
- **`adm import`**: Refuses to read through or overwrite the symlink (`undeclared-entry` or `io-error`).

---

## 6. Atomic `import` and Lossless `export`

### 6.1 `adm export`

- Supports built-in file media only (`external` returns `external`, exit `2`).
- Requires 0 declaration errors (`declaration-errors`, exit `2`).
- MUST refuse with `export-blocked` (exit `1`) if the Entity has any symlinked place/file, unreadable place, or Layer 3 format error—preventing silent data loss.
- Emits canonical JSONL sorted ascending by `id`, with `"id"` as the first key of each object.

### 6.2 `adm import`

- Supports built-in file media only (`external` returns `external`, exit `2`).
- Requires 0 declaration errors (`declaration-errors`, exit `2`).
- **Serialization lock**: Acquires a per-model exclusive lock file in the OS temporary directory (`adm-import-<hash16>.lock`) to serialize concurrent imports without adding files under `.adm/`.
- **Stale staging check**: If any `.adm/import-*` directory exists from an interrupted run, `adm import` MUST abort immediately with error code `stale-import` (exit `2`).
- **Validation pass (all-or-nothing)**:
  1. Checks existing IDs directly on disk (not the cache). Existing IDs MUST NOT be overwritten (`id-exists`). Unreadable existing `jsonl` lines or symlinked places block the import.
  2. Parses every non-blank input line (stripping optional leading UTF-8 BOM), checking strict JSON (`parse-error`, `duplicate-key`), valid `INSTANCE_ID` (`id-invalid`), no duplicate IDs within the batch (`id-duplicate`), and full Layer 3 schema interpretation.
  3. Checks all `ref` values against existing instances in the model AND the incoming batch itself (`ref-missing` if absent; `parse-error` if target existence is blocked by an unreadable place; `external` targets validated by syntax and target Entity only).
  4. **Medium round-trip verification** (`yaml` and `markdown`): Serializes each valid instance to its target medium and re-parses it; if the canonical JSON differs or re-parsing reports errors (for example, a `markdown` `body` field containing `# ` / `## ` lines, Setext underlines, or leading whitespace/blank lines), MUST emit `medium-unfit` (or the underlying error) and write nothing.
- **Atomic staging & commit** (when 0 errors and not `--dry-run`):
  - Creates a `0700` staging directory `.adm/import-<pid>-<seq>/`.
  - For `yaml` / `markdown`: Writes all files into staging first, then places each into destination without overwriting (via hard link + unlink, falling back to existence check + rename on filesystems without hard links). If any placement fails, all previously placed files in the batch MUST be removed (rolled back) and staging deleted.
  - For `jsonl`: Captures a `FileStamp` (`exists`, `len`, `mtime`, and on Unix `ino`/`dev`) before reading, builds the appended file in staging preserving existing file permissions, re-verifies the `FileStamp` immediately before commit (aborting with `io-error` if another process modified or created the file concurrently), and commits atomically via rename (or non-overwriting placement for new files).
  - After a successful write, checks for leftover files of other media in the Entity's default places and attaches `Note::OldFilesRemain` if found.

---

## 7. Derived Index (User Cache Directory)

- **External cache location**: `adm` stores each model's derived SQLite index **outside the model root** under `<cache-root>/index/<blake3-prefix-32>.db` (keyed by the canonicalized model root path). Format version is `"11"` (recording `format_version`, `adm_version`, `model_fingerprint`, and `root_path` in `meta`).
  - `<cache-root>` resolves in order: non-empty `ADM_CACHE_DIR` (`~` expanded against `$HOME`) > OS standard user cache directory (macOS `$HOME/Library/Caches/adm`, Linux/other Unix `$XDG_CACHE_HOME/adm` or `$HOME/.cache/adm`, Windows `%LOCALAPPDATA%\adm` or `%USERPROFILE%\AppData\Local\adm`).
- **Zero-mutation guarantee**: Read and check operations (`check`, `brief`, `model`, `read`, `search`, `impact`, `export`) and `.admaware` cross-model evaluations MUST NOT create or modify any file inside the target model root (including `.adm/index.db` or `.adm/.gitignore`).
- **Zero-instance optimization**: When a model has no built-in file instances and no unreadable places and no existing cache file yet (such as declaration-only bundles), `adm` serves the call from an in-memory SQLite index without creating an on-disk cache file.
- **Freshness**: On every open, `adm` compares the declaration file's BLAKE3 fingerprint and performs a one-level `stat` comparison (`mtime_ns`, `size`, `ino`) against every file in each file-medium Entity's place, updating only changed files (or rebuilding automatically when `FORMAT_VERSION`, `adm_version`, or the declaration fingerprint changes).
- **Unwritable cache fallback**: If no cache root is configured or the cache directory/database cannot be created or written (e.g., read-only environment or strict sandbox), `adm` MUST fall back transparently to an in-memory SQLite index rather than failing read-only queries.
- **Corrupt database recovery**: If a cache database is corrupt or not a database, `adm` MUST remove it (along with its `-wal`/`-shm` sidecars) and rebuild it automatically.
- **Legacy `.adm/index.db` and `.adm/.gitignore`**: Files left inside `.adm/` by older `adm` versions are ignored non-destructively (never read, modified, or reported as errors) and may be deleted safely.
- **Role**: The index narrows query candidates and caches counts/references/problems/unreadable places/invalid slots; final `where` and `pattern` judgments are always performed against canonical instance values.

---

## 8. Cross-Model Awareness (`.admaware`)

`.admaware` provides read-only visibility into other independent models without creating declaration-level coupling or cross-model `ref` dependencies.

### 8.1 File Location and Syntax

- Optional plain-text file at `<model-root>/.admaware`.
- MUST be valid UTF-8 (leading BOM stripped; LF or CRLF accepted).
- Blank lines (spaces/tabs) and lines whose first non-whitespace character is `#` are ignored.
- Every other line MUST have exactly two tokens:

```ebnf
aware_line   = [ WS ] MODEL_PATH WS TARGET [ WS ] ;
MODEL_PATH   = QUOTED_PATH | UNQUOTED_PATH ;
TARGET       = ENTITY_NAME | ENTITY_NAME "/" INSTANCE_ID_OR_EXT_ID ;
```

- **`MODEL_PATH`**:
  - Unquoted: runs until `WS`.
  - Single-quoted `'...'`: literal contents until closing `'`.
  - Double-quoted `"..."`: supports `\"` and `\\` escapes; cannot be empty; MUST be followed by `WS`.
  - Path resolution: leading `~` or `~/` expands against `$HOME`; relative paths resolve against `<own-model-root>`; paths are lexically cleaned.
- **`TARGET`**: Either a root Entity `NAME`, or `<Entity>/<id>` (split at first `/`, non-empty `<id>`). Dotted `alias.Entity` forms are invalid (`awareness-syntax`).

### 8.2 Evaluation and Isolation Guarantees

1. **Warning-only invariant**: Every problem in `.admaware` (unreadable file, directory, dangling symlink, invalid UTF-8, bad syntax, self-reference, duplicate target, invalid/missing source model, declaration errors in source model, missing root Entity or instance) MUST emit a **`warning`** (`awareness-syntax`, `awareness-model-invalid`, `awareness-target-invalid`, or `awareness-duplicate`), NEVER an `error`. `.admaware` MUST NOT cause `adm check` to exit non-zero.
2. **Self-reference exclusion**: If a resolved `MODEL_PATH` equals the current model root (directly or after `canonicalize`), emit `awareness-target-invalid` warning and omit it.
3. **Deduplication & Grouping**: Entries targeting the same canonical model root are grouped together in first-seen order. Duplicate `(canonical_root, target)` pairs emit `awareness-duplicate` warning and are omitted.
4. **No policy/method leakage**: `adm brief`'s `## Awareness` output MUST NOT expose the source model's model-wide `policies` or an Entity's `policies`/`methods`. It exposes only model identity, listed Entity summaries/counts or instance locations, and `adm --root <path>` lookup hints.
5. **External instance targets**: For an instance target `<Entity>/<id>` whose source Entity has `repository external`, `.admaware` evaluation MUST NOT execute `op get`; it records the target metadata without probing the external store.
