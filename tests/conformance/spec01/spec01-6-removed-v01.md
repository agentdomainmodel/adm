# spec01 6: removed v0.1 constructs emit transition diagnostics in one pass

`upstream`, top-level `use`, entity `use`, top-level shared `policy`, and cross-model `ref` are all reported
as layer-1 `error` diagnostics pointing at `adm guide upgrade`, without stopping at the first syntax error
and without appearing in the IR.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:3:3 removed-upstream `upstream` was removed in adm 0.2: list other models in `.admaware` and query with `--root` · run adm guide upgrade
error .adm/model.adm:6:1 removed-shared-policy top-level shared `policy` was removed in adm 0.2: move it into the `model` block (model-wide) or an `entity` block (single Entity) · run adm guide upgrade
error .adm/model.adm:14:1 removed-use top-level `use` was removed in adm 0.2: list other models in `.admaware` and query with `--root` · run adm guide upgrade
error .adm/model.adm:16:1 removed-use top-level `use` was removed in adm 0.2: list other models in `.admaware` and query with `--root` · run adm guide upgrade
error .adm/model.adm:28:19 removed-cross-model-ref cross-model `ref` (`home.Contact`) was removed in adm 0.2: store the external address as `text` or model a local Entity · run adm guide upgrade
error .adm/model.adm:29:3 removed-use `use` inside an entity was removed in adm 0.2: move the policy into the `model` block or directly inside the `entity` block · run adm guide upgrade
→ instance checks skipped: declaration errors
→ 6 errors, 0 warnings

$ adm check --json
? 1
{
  "root": "[CWD]",
  "anchor": "cwd",
  "diagnostics": [
    {
      "severity": "error",
      "code": "removed-upstream",
      "file": ".adm/model.adm",
      "line": 3,
      "column": 3,
      "message": "`upstream` was removed in adm 0.2: list other models in `.admaware` and query with `--root` · run adm guide upgrade"
    },
    {
      "severity": "error",
      "code": "removed-shared-policy",
      "file": ".adm/model.adm",
      "line": 6,
      "column": 1,
      "message": "top-level shared `policy` was removed in adm 0.2: move it into the `model` block (model-wide) or an `entity` block (single Entity) · run adm guide upgrade"
    },
    {
      "severity": "error",
      "code": "removed-use",
      "file": ".adm/model.adm",
      "line": 14,
      "column": 1,
      "message": "top-level `use` was removed in adm 0.2: list other models in `.admaware` and query with `--root` · run adm guide upgrade"
    },
    {
      "severity": "error",
      "code": "removed-use",
      "file": ".adm/model.adm",
      "line": 16,
      "column": 1,
      "message": "top-level `use` was removed in adm 0.2: list other models in `.admaware` and query with `--root` · run adm guide upgrade"
    },
    {
      "severity": "error",
      "code": "removed-cross-model-ref",
      "file": ".adm/model.adm",
      "line": 28,
      "column": 19,
      "message": "cross-model `ref` (`home.Contact`) was removed in adm 0.2: store the external address as `text` or model a local Entity · run adm guide upgrade"
    },
    {
      "severity": "error",
      "code": "removed-use",
      "file": ".adm/model.adm",
      "line": 29,
      "column": 3,
      "message": "`use` inside an entity was removed in adm 0.2: move the policy into the `model` block or directly inside the `entity` block · run adm guide upgrade"
    }
  ],
  "errors": 6,
  "warnings": 0,
  "notes": [
    {
      "kind": "instance_checks_skipped"
    }
  ]
}

$ adm brief
# model trips (여행)
구버전 상류·공유 원칙 전환 진단을 시험한다.
→ root [CWD] (found from cwd) · declared in .adm/model.adm
→ 6 declaration errors · run adm check
→ instance data skipped: declaration errors

## Map
- `entity Trip (여행)` 여행 하나
  → yaml · adm_instances/Trip/

## Awareness
→ none · list other models' targets in .admaware

$ adm ir
{
  "root": "[CWD]",
  "anchor": "cwd",
  "declaration_errors": 6,
  "ir_version": "0.2.0",
  "model": {
    "name": "trips",
    "title": "여행",
    "summary": "구버전 상류·공유 원칙 전환 진단을 시험한다.",
    "span": {
      "file": ".adm/model.adm",
      "start_line": 1,
      "end_line": 4
    },
    "policies": []
  },
  "elements": [
    {
      "kind": "entity",
      "name": "Trip",
      "title": "여행",
      "summary": "여행 하나",
      "identity": "여행 하나",
      "role": "root",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 24,
        "end_line": 30
      },
      "repository": {
        "medium": "yaml",
        "resolved_path": "adm_instances/Trip",
        "ops": [],
        "span": {
          "file": ".adm/model.adm",
          "start_line": 27,
          "end_line": 27
        }
      },
      "fields": [
        {
          "key": "guide",
          "title": "안내인",
          "type": "ref",
          "targets": [
            "home.Contact"
          ],
          "many": false,
          "required": false,
          "span": {
            "file": ".adm/model.adm",
            "start_line": 28,
            "end_line": 28
          }
        }
      ],
      "invariants": [],
      "policies": [],
      "specs": [],
      "methods": [],
      "entities": []
    }
  ]
}

`````
