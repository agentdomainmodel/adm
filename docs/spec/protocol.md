# `adm` Protocol & Machine Contracts Specification

- **Document**: `docs/spec/protocol.md`
- **Target Baseline**: `adm v0.3` (`protocol_version = "0.3"`, `ir_version = "0.2.0"`)
- **Related Specs**: [Index](index.md) · [CLI Contract](cli.md) · [Versioning & Compatibility](versioning.md)

This document specifies the `adm serve` stdio JSON-RPC 2.0 wire protocol, the Intermediate Representation (`adm ir`), dynamic Entity instance JSON Schema generation (`adm schema`), and the authoritative mapping of all 13 JSON Schema files in [`schemas/`](../../schemas/).

---

## 1. `adm serve` Transport & Framing

`adm serve` is a **pure synchronous request–response server** over standard input (`stdin`) and standard output (`stdout`). It does NOT maintain file watchers, subscriptions, or server-initiated notifications. Every request opens its target model root afresh using lightweight one-level `stat` validation against `adm`'s derived index cache (stored outside the model root in the user cache directory).

### 1.1 Wire Framing (`Content-Length`)

Messages MUST use LSP-style HTTP header framing over UTF-8 byte streams:

```http
Content-Length: <byte-length>\r\n
\r\n
<UTF-8 JSON payload of exact length <byte-length> bytes>
```

Normative framing rules:
- Header names are matched ASCII case-insensitively (`Content-Length`). Unknown headers are ignored.
- Blank lines before the first header of a message are ignored.
- The header block terminates at the first empty line (`\r\n` or `\n`).
- `Content-Length` is REQUIRED and MUST parse as a non-negative integer in bytes.
- **Message size limit**: `Content-Length` MUST NOT exceed `MAX_MESSAGE_BYTES` (`67,108,864` bytes / `64 MiB`).
- The body MUST be valid UTF-8.
- **Framing failure behavior**: On missing/invalid `Content-Length`, oversized body, unexpected EOF inside headers/body, or invalid UTF-8 body, the server MUST emit a single JSON-RPC `-32700` parse error response with `"id": null` and terminate with exit code **`1`**.
- **Clean EOF**: Reaching EOF between messages terminates the server cleanly with exit code **`0`**.
- Responses MUST be framed with `Content-Length: <bytes>\r\n\r\n<body>` and flushed immediately.

### 1.2 JSON-RPC 2.0 Envelope Rules

- Every message MUST be a single JSON object (`{ ... }`). **JSON-RPC batches (JSON arrays) and non-object values MUST be rejected** with `-32600` (`invalid request: send one JSON object per message (no batches)`).
- `method` MUST be a JSON string (`-32600` otherwise).
- `id`: If `id` is omitted, the message is treated as a **notification** and receives no response (except for invalid JSON/missing `method` parse/envelope errors).
- `params`: Defaults to `null` when omitted.

---

## 2. Lifecycle Methods

| Method | Parameters | Response `result` | Server Behavior |
|---|---|---|---|
| `initialize` | *(ignored)* | `{ "protocol_version": "0.3", "ir_version": "0.2.0", "adm_version": "<semver>", "methods": [ ... ] }` | Returns the 3 contract versions and the list of 14 supported command methods. Does NOT include a `watch` field. |
| `shutdown` | *(ignored)* | `null` (when `id` is present) | Sends response (if request has `id`) and exits cleanly with code `0`. |
| `exit` | *(ignored)* | *(none)* | Terminates immediately with exit code `0`. |

Any unrecognized method name (including legacy `watch` or `unwatch`) MUST return JSON-RPC error **`-32601`** (`method not found: <method>`).

---

## 3. Command Methods (14 Methods)

The `initialize.methods` array in `protocol_version = "0.3"` lists exactly 14 command methods:

```json
["brief", "model", "read", "search", "check", "impact", "export", "import", "run", "ir", "schema", "guide", "prompt", "init"]
```

### 3.1 Common Parameter Validation Rules

1. **Strict unknown-key rejection**: Every method MUST reject any unrecognized parameter key inside `params` with JSON-RPC error `-32602` (`data.code = "invalid-argument"`). Typos or removed `v0.1` keys (such as `with_rules` on `brief` or `field` on `search`) MUST NOT fall back to defaults.
2. **Type strictness**: Wrong JSON types (e.g., passing a string where a boolean or non-negative integer is required) MUST fail with `-32602` (`invalid-argument`), never coerce or default. Explicit `null` for an optional parameter is treated as omitted.
3. **`root` handling**:
   - `prompt` and `guide` do **NOT** accept `root` (`params` may be `null` or `{}`).
   - `init` REQUIRES non-empty string `root` (the directory to initialize; `.adm/` need not exist yet).
   - All other 11 methods REQUIRE non-empty string `root` pointing to a directory containing `.adm/` (expanded with `$HOME` for `~` / `~/` and resolved relative to server `cwd`). Empty `root: ""` MUST fail with `-32602` (`invalid-argument`); missing `.adm/` MUST fail with `-32000` (`data.code = "no-model-root"`). All model-targeting requests execute with `anchor: "explicit"`.

### 3.2 Per-Method Parameter & Return Table

| Method | Allowed `params` Keys (*required* in bold) | Return `result` Shape / Schema |
|---|---|---|
| `prompt` | *(none)* | [`schemas/prompt.json`](../../schemas/prompt.json) (`PromptReport`) |
| `guide` | `topic` (str), `part` (str), `from` (SemVer str) | [`schemas/guide.json`](../../schemas/guide.json) (`GuideReport`) |
| `init` | **`root`** (str) | [`schemas/init.json`](../../schemas/init.json) (`InitReport`) |
| `brief` | **`root`** (str) | [`schemas/brief.json`](../../schemas/brief.json) (`BriefReport`) |
| `model` | **`root`** (str), **`target`** (str) | [`schemas/model.json`](../../schemas/model.json) (`ModelReport`) |
| `read` | **`root`** (str), **`address`** (str), `inside` (str), `depth` (u32 \| `"all"`, default `1`), `offset` (usize, default `0`), `limit` (usize), `all` (bool) | [`schemas/read.json`](../../schemas/read.json) (`ReadReport`) |
| `search` | **`root`** (str), `entities` (str \| str[]), `where` (str \| str[]), `spec` (str), `pattern` (str), `case_sensitive` (bool), `in` (str), `show` (str \| str[]), `ref_to` (str), `related_to` (str), `values` (str), `count` (bool), `sort` (`"updated"` \| `"id"` \| `"relevance"`), `offset` (usize, default `0`), `limit` (usize), `all` (bool) | [`schemas/search.json`](../../schemas/search.json) (`SearchReport`) |
| `check` | **`root`** (str), `address` (str), `check_external` (bool), `all` (bool) | [`schemas/check.json`](../../schemas/check.json) (`CheckReport`) |
| `impact` | **`root`** (str), **`target`** (str), `all` (bool) | [`schemas/impact.json`](../../schemas/impact.json) (`ImpactReport`) |
| `export` | **`root`** (str), **`entity`** (str), `out` (str, path relative to `root` or absolute) | Without `out`: JSON array of canonical objects (each with `"id"` first). With `out`: `{ "root", "anchor": "explicit", "out", "count" }`. |
| `import` | **`root`** (str), **`entity`** (str), `instances` (object[]) **or** `file` (str), `dry_run` (bool) | [`schemas/import.json`](../../schemas/import.json) (`ImportReport`). When both `instances` and `file` are provided, `instances` takes precedence. |
| `run` | **`root`** (str), **`target`** (str), `args` (str \| str[]) | [`schemas/run.json`](../../schemas/run.json) (`RunReport`). Always runs in captured mode (`30s` timeout, `1 MiB` `stdout`, `1 MiB` `stderr` cap). |
| `ir` | **`root`** (str) | [`schemas/ir.json`](../../schemas/ir.json) (`IrReport`) |
| `schema` | **`root`** (str), **`entity`** (str) | Draft 2020-12 JSON Schema object (§4.2) |

### 3.3 JSON-RPC Error Codes

| JSON-RPC `code` | Meaning | `error.data` |
|---|---|---|
| `-32700` | Framing error, oversized message (`> 64 MiB`), invalid UTF-8, or invalid JSON | omitted |
| `-32600` | Invalid Request (non-object / batch, or missing/non-string `method`) | omitted |
| `-32601` | Method not found | omitted |
| `-32602` | Invalid params (`CmdError.code == "invalid-argument"`) | `{ "code": "invalid-argument", "message": "<reason>" }` |
| `-32000` | Command execution or domain error (any other `CmdError`) | `{ "code": "<CmdError.code>", "message": "<reason>" }` |

Note: `check` diagnostics (`errors > 0`), `import` validation failures, and `brief` syntax/declaration errors are returned as **normal JSON-RPC `result` objects** (not JSON-RPC errors), matching their CLI `--json` report documents.

---

## 4. Intermediate Representation (`adm ir`) and Schemas

### 4.1 `IrReport` (`schemas/ir.json`)

`adm ir` (and `adm serve` `ir`) emits an `IrReport` containing:
- `root`: resolved absolute model root path.
- `anchor`: `"adm_root"` | `"cwd"` | `"explicit"`.
- `declaration_errors`: Layer 1 error count (when `> 0`, the IR is best-effort).
- `ir_version`: `"0.2.0"`.
- `model`: `{ name, title, summary, span, policies }` where `policies` holds model-wide policies (`scope: "model"`).
- `elements`: ordered array of top-level tagged elements (`{ "kind": "entity", ... }` and `{ "kind": "service", ... }`).
  - Each `Entity` carries `name`, `title`, `summary`, `identity`, `role` (`"root"` | `"child"`), `span`, optional `repository` (roots only, with `medium`, optional `path`, optional `resolved_path`, `body`, `id`, `ops`, `span`), `fields`, `invariants`, `policies` (`scope: "entity"`), `specs`, `methods`, and nested `entities`.
  - Each `Activity` (`op`, `method`, `service`) shares `{ name, title, description?, run?, skill?, span }`.
  - Every declaration node carries a `Span` (`{ file, start_line, end_line }`) with 1-based inclusive line numbers.

### 4.2 Entity Instance Schema (`adm schema`)

`adm schema <Entity>` (and `adm serve` `schema({ root, entity: "<Entity>" })`) generates a **JSON Schema Draft 2020-12** document describing the canonical JSON object of `<Entity>` (excluding `"id"`, which is outside canonical body form):

- `$schema`: `"https://json-schema.org/draft/2020-12/schema"`
- `title`: `<Entity>.title`, `description`: `<Entity>.summary`.
- **Fieldless `external` passthrough**: If `<Entity>` has `repository external` and declares **no** `fields` and **no** child `entities`, the schema is `{ "$schema", "title", "description", "type": "object" }` (accepting any JSON object).
- **Standard closed object**: Otherwise, `type: "object"`, `additionalProperties: false`, `properties` for every declared field and child Entity, and `required` listing every `required` field:
  - `text`: `{ "type": "string" }`
  - `number`: `{ "type": "number" }`
  - `date`: `{ "type": "string", "pattern": "^\\d{4}-\\d{2}-\\d{2}(T\\d{2}:\\d{2}(:\\d{2}(\\.\\d{1,9})?)?(Z|[+-]\\d{2}:\\d{2})?)?$" }`
  - `ref`: `{ "type": "string", "pattern": "^(<target1>|<target2>|...)/.+$" }` where target literals are escaped for **ECMA-262** regex compatibility (not escaping `-` so JavaScript `u`-mode validators accept the pattern).
  - `group`: closed nested `object` of its sub-fields.
  - `choice`: `oneOf` containing `{ "const": "<opt>" }` for each option with no required sub-fields, and `{ "type": "object", "properties": { "<opt>": <sub-fields-object> }, "required": ["<opt>"], "additionalProperties": false }` for each option declaring sub-fields.
  - `many`: wraps the item schema in `{ "type": "array", "minItems": 1, "items": <item> }`.
  - Child `entity`: `{ "type": "object", "propertyNames": { "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$" }, "additionalProperties": <child-object-schema> }`.

---

## 5. Authoritative Mapping of `schemas/*.json` (13 Schemas)

All 13 files in [`schemas/`](../../schemas/) are generated directly from the Rust report types and pinned by `cargo test -p adm --test schemas` (regenerated via `ADM_WRITE_SCHEMAS=1 cargo test -p adm --test schemas`):

| Schema File | Root Rust Type | Required Top-Level Properties | Shared `$defs` Highlight |
|---|---|---|---|
| [`schemas/ir.json`](../../schemas/ir.json) | `IrReport` | `root`, `anchor`, `declaration_errors`, `ir_version`, `model`, `elements` | `Entity`, `Field`, `Repository`, `Activity`, `Policy`, `Spec`, `Condition`, `Span` |
| [`schemas/brief.json`](../../schemas/brief.json) | `BriefReport` | `root`, `anchor`, `declared_in`, `model_declared`, `declaration_errors`, `instance_data_skipped`, `notes`, `map`, `policies`, `awareness` | `MapItem`, `ServiceBrief`, `AwarenessModel`, `AwarenessTarget`, `Note`, `Diagnostic` |
| [`schemas/model.json`](../../schemas/model.json) | `ModelReport` | `root`, `anchor`, `target`, `kind`, `notes`, `declaration`, `methods` | `ModelKind`, `OutRef`, `InRef`, `MethodView`, `RepoView`, `OpView`, `TemplateView`, `PolicyReach`, `Note` |
| [`schemas/read.json`](../../schemas/read.json) | `ReadReport` | `root`, `anchor`, `address`, `entity`, `title`, `medium`, `source`, `depth`, `data`, `collapsed`, `truncated` | `Source`, `DepthInfo`, `Collapsed`, `Truncation` |
| [`schemas/search.json`](../../schemas/search.json) | `SearchReport` | `root`, `anchor`, `total`, `offset`, `results`, `notes` | `Hit`, `Evidence`, `Shown`, `ValueCount`, `Location`, `Note` |
| [`schemas/check.json`](../../schemas/check.json) | `CheckReport` | `root`, `anchor`, `diagnostics`, `errors`, `warnings`, `notes` | `Diagnostic`, `Severity`, `InstanceCheck`, `RefLine`, `RefStatus`, `Source`, `Note` |
| [`schemas/impact.json`](../../schemas/impact.json) | `ImpactReport` | `root`, `anchor`, `target`, `kind`, `title`, `notes`, `declarations`, `candidates` | `ImpactKind`, `AddressList`, `ListKind`, `AddressLine`, `Mention`, `Note` |
| [`schemas/import.json`](../../schemas/import.json) | `ImportReport` | `root`, `anchor`, `entity`, `input`, `dry_run`, `checked`, `imported`, `diagnostics`, `files`, `notes` | `Diagnostic`, `Severity`, `Note` |
| [`schemas/run.json`](../../schemas/run.json) | `RunReport` | `root`, `anchor`, `exit_code`, `stdout`, `stderr` | `Anchor` |
| [`schemas/init.json`](../../schemas/init.json) | `InitReport` | `root`, `declared_in`, `status` | `InitStatus` (`created` \| `undeclared` \| `declared`) |
| [`schemas/prompt.json`](../../schemas/prompt.json) | `PromptReport` | `adm_version`, `text` | *(none)* |
| [`schemas/guide.json`](../../schemas/guide.json) | `GuideReport` | tagged `oneOf` (`kind: "list"` \| `kind: "guide"`) | `GuideEntry`, `GuidePartEntry`, `UpgradeInfo`, `UpgradeMilestone`, `UpgradeImpact`, `UpgradeTrack` |
| [`schemas/error.json`](../../schemas/error.json) | `ErrorReport` | `error` (optional `root`, `anchor`) | `CmdError`, `Anchor` |
