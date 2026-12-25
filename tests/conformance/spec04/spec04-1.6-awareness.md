# `.admaware` and `## Awareness`

A clean `.admaware` groups targets by source model in `adm brief`, shows Entity summaries/counts and
root instance locations with `adm --root <path> model/read` hints, supports quoted paths with spaces
and `external` targets without invoking `op get`, never exposes source `Model Policies` or
`policies`/`methods`, and passes `adm check` with 0 errors and 0 warnings.

```console
$ adm brief
# model app (앱 모델)
다른 모델의 대상을 인지하며 일하는 모델.
→ root [CWD] (found from cwd) · declared in .adm/model.adm

## Map
- `entity Task (할 일)` 이 모델의 할 일 하나.
  → yaml · adm_instances/Task/ · 0 instances

## Awareness
### `model home (홈 모델)` · [CWD]/models/home
모든 업무가 참고하는 공통 모델.
- `entity Contact (연락처)` 연락처 한 사람.
  → yaml · adm_instances/Contact/ · 2 instances · adm --root [CWD]/models/home model Contact
- `Contact/kim` · Contact (연락처) · 연락처 한 사람.
  → yaml · adm_instances/Contact/kim.yaml · adm --root [CWD]/models/home read Contact/kim
- `MailLog/m-1` · MailLog (메일 기록) · 보낸 메일 한 통.
  → jsonl · adm_instances/MailLog.jsonl:1 · adm --root [CWD]/models/home read MailLog/m-1
- `entity Vault (외부 금고)` 외부 저장소의 비밀 항목.
  → external · adm --root [CWD]/models/home model Vault
- `Vault/prod` · Vault (외부 금고) · 외부 저장소의 비밀 항목.
  → external · adm --root [CWD]/models/home read Vault/prod
### `model team (팀 모델)` · [CWD]/models/my team
공백이 포함된 경로의 모델.
- `entity Member (구성원)` 팀 구성원 한 명.
  → yaml · adm_instances/Member/ · 1 instance · adm --root "[CWD]/models/my team" model Member

```

```console
$ adm brief --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "declared_in": ".adm/model.adm",
  "model_source": "model app (앱 모델)",
  "summary": "다른 모델의 대상을 인지하며 일하는 모델.",
  "model_declared": true,
  "declaration_errors": 0,
  "instance_data_skipped": false,
  "notes": [],
  "map": [
    {
      "kind": "entity",
      "source": "entity Task (할 일)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 5,
        "end_line": 5
      },
      "name": "Task",
      "title": "할 일",
      "summary": "이 모델의 할 일 하나.",
      "medium": "yaml",
      "place": "adm_instances/Task/",
      "path": "[CWD]/adm_instances/Task",
      "count": 0
    }
  ],
  "policies": [],
  "awareness": [
    {
      "root": "[CWD]/models/home",
      "configured_path": "models/home",
      "model_source": "model home (홈 모델)",
      "name": "home",
      "title": "홈 모델",
      "summary": "모든 업무가 참고하는 공통 모델.",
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
          "count": 2
        },
        {
          "kind": "instance",
          "target": "Contact/kim",
          "entity": "Contact",
          "entity_title": "연락처",
          "summary": "연락처 한 사람.",
          "medium": "yaml",
          "location": {
            "file": "adm_instances/Contact/kim.yaml"
          }
        },
        {
          "kind": "instance",
          "target": "MailLog/m-1",
          "entity": "MailLog",
          "entity_title": "메일 기록",
          "summary": "보낸 메일 한 통.",
          "medium": "jsonl",
          "location": {
            "file": "adm_instances/MailLog.jsonl",
            "line": 1
          }
        },
        {
          "kind": "entity",
          "target": "Vault",
          "entity": "Vault",
          "entity_title": "외부 금고",
          "source": "entity Vault (외부 금고)",
          "summary": "외부 저장소의 비밀 항목.",
          "medium": "external"
        },
        {
          "kind": "instance",
          "target": "Vault/prod",
          "entity": "Vault",
          "entity_title": "외부 금고",
          "summary": "외부 저장소의 비밀 항목.",
          "medium": "external"
        }
      ]
    },
    {
      "root": "[CWD]/models/my team",
      "configured_path": "models/my team",
      "model_source": "model team (팀 모델)",
      "name": "team",
      "title": "팀 모델",
      "summary": "공백이 포함된 경로의 모델.",
      "targets": [
        {
          "kind": "entity",
          "target": "Member",
          "entity": "Member",
          "entity_title": "구성원",
          "source": "entity Member (구성원)",
          "summary": "팀 구성원 한 명.",
          "medium": "yaml",
          "place": "adm_instances/Member/",
          "count": 1
        }
      ]
    }
  ]
}

```

```console
$ adm check
→ model root [CWD] (found from cwd)
→ 0 errors, 0 warnings

```
