# `.admaware` warnings in `adm check` and non-fatal degradation in `adm brief`

Every `.admaware` problem (`awareness-syntax`, `awareness-model-invalid`,
`awareness-target-invalid`, `awareness-duplicate`) is reported as a `warning` (exit code 0) in full
`adm check`, omitted from single-instance `adm check <Entity>/<id>`, and never fails `adm brief`.
Duplicate targets appear once in `brief`; self-references are omitted from `## Awareness`.

```console
$ adm check
→ model root [CWD] (found from cwd)
warning .admaware:3 awareness-duplicate duplicate awareness target `Contact` for [CWD]/models/home (first listed on line 2)
warning .admaware:6 awareness-target-invalid cannot list the current model itself in .admaware
warning .admaware:9:12 awareness-syntax missing target: expected `<model-path> <Entity | Entity/id>`
warning .admaware:10:21 awareness-syntax unexpected extra text: expected `<model-path> <Entity | Entity/id>`
warning .admaware:11:1 awareness-syntax unclosed quote in model path
warning .admaware:12:13 awareness-syntax `home.Contact` is not a valid target `<Entity>` or `<Entity>/<id>`
warning .admaware:15 awareness-model-invalid no model root at [CWD]/models/missing
warning .admaware:16 awareness-model-invalid [CWD]/models/broken has 1 declaration error
warning .admaware:19 awareness-target-invalid [CWD]/models/home: no root Entity `Unknown`
warning .admaware:20 awareness-target-invalid [CWD]/models/home: `Day` is a child Entity, not a root Entity
warning .admaware:21 awareness-target-invalid [CWD]/models/home: `sync` is a Service, not a root Entity
warning .admaware:22 awareness-target-invalid [CWD]/models/home: instance `Contact/nobody` not found
→ 0 errors, 12 warnings

```

```console
$ adm check Note/a
→ model root [CWD] (found from cwd)
# Note/a · Note (메모)
→ adm_instances/Note/a.yaml
→ 0 errors, 0 warnings

## Invariants
→ no invariants declared

## References
outgoing
→ none
incoming
→ none

```

```console
$ adm brief
# model app (앱 모델)
인지 목록 경고 시험용 모델.
→ root [CWD] (found from cwd) · declared in .adm/model.adm

## Map
- `entity Note (메모)` 메모 한 건.
  → yaml · adm_instances/Note/ · 1 instance

## Awareness
### `model home (홈 모델)` · [CWD]/models/home
유효한 원천 모델.
- `entity Contact (연락처)` 연락처 한 사람.
  → yaml · adm_instances/Contact/ · 1 instance · adm --root [CWD]/models/home model Contact
- `Unknown`
  → cannot be read: no root Entity `Unknown` · run adm check
- `Day`
  → cannot be read: `Day` is a child Entity, not a root Entity · run adm check
- `sync`
  → cannot be read: `sync` is a Service, not a root Entity · run adm check
- `Contact/nobody` · Contact (연락처)
  → cannot be read: instance `Contact/nobody` not found · run adm check
### [CWD]/models/missing
→ cannot be read: no model root at [CWD]/models/missing · run adm check
### `model broken (깨진 모델)` · [CWD]/models/broken
선언 오류가 있는 원천 모델.
→ cannot be read: source model has 1 declaration error · run adm check
- `entity Thing (대상)` 대상 하나.
  → yaml · adm_instances/Thing/ · adm --root [CWD]/models/broken model Thing
→ 6 additional warnings in .admaware · run adm check

```

```console
$ adm brief --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "declared_in": ".adm/model.adm",
  "model_source": "model app (앱 모델)",
  "summary": "인지 목록 경고 시험용 모델.",
  "model_declared": true,
  "declaration_errors": 0,
  "instance_data_skipped": false,
  "notes": [],
  "map": [
    {
      "kind": "entity",
      "source": "entity Note (메모)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 5,
        "end_line": 5
      },
      "name": "Note",
      "title": "메모",
      "summary": "메모 한 건.",
      "medium": "yaml",
      "place": "adm_instances/Note/",
      "path": "[CWD]/adm_instances/Note",
      "count": 1
    }
  ],
  "policies": [],
  "awareness_warnings": 12,
  "awareness": [
    {
      "root": "[CWD]/models/home",
      "configured_path": "models/home",
      "model_source": "model home (홈 모델)",
      "name": "home",
      "title": "홈 모델",
      "summary": "유효한 원천 모델.",
      "targets": [
        {
          "kind": "entity",
          "target": "Contact",
          "entity": "Contact",
          "entity_title": "연락처",
          "source": "entity Contact (연락처)",
          "summary": "연락처 한 사람.",
          "medium": "yaml",
          "place": "adm_instances/Contact/",
          "count": 1
        },
        {
          "kind": "entity",
          "target": "Unknown",
          "warning": "no root Entity `Unknown`"
        },
        {
          "kind": "entity",
          "target": "Day",
          "warning": "`Day` is a child Entity, not a root Entity"
        },
        {
          "kind": "entity",
          "target": "sync",
          "warning": "`sync` is a Service, not a root Entity"
        },
        {
          "kind": "instance",
          "target": "Contact/nobody",
          "entity": "Contact",
          "entity_title": "연락처",
          "summary": "연락처 한 사람.",
          "medium": "yaml",
          "warning": "instance `Contact/nobody` not found"
        }
      ]
    },
    {
      "root": "[CWD]/models/missing",
      "configured_path": "models/missing",
      "warning": "no model root at [CWD]/models/missing",
      "targets": []
    },
    {
      "root": "[CWD]/models/broken",
      "configured_path": "models/broken",
      "model_source": "model broken (깨진 모델)",
      "name": "broken",
      "title": "깨진 모델",
      "summary": "선언 오류가 있는 원천 모델.",
      "declaration_errors": 1,
      "warning": "source model has 1 declaration error",
      "targets": [
        {
          "kind": "entity",
          "target": "Thing",
          "entity": "Thing",
          "entity_title": "대상",
          "source": "entity Thing (대상)",
          "summary": "대상 하나.",
          "medium": "yaml",
          "place": "adm_instances/Thing/"
        }
      ]
    }
  ]
}

```
