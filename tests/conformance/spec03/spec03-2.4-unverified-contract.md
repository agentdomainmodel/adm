# spec03 2.4 (v0.2): unified unverified-place & invalid-value Note contract, single-check parity, and 1-hop --check-external

Unreadable places and invalid field values surface through common `Note`s (`unreadable_places`,
`invalid_values`, `incomparable_dates`, `external_outgoing_not_listed`) across `brief`, `model`,
`search`, `impact`, and single `check`; single `check` reports `jsonl` duplicate ids and honors
`--check-external`; `--check-external` validates local file `ref`s returned by `op get` without
recursively invoking `op get` on external-to-external references.

`````console
$ adm brief
# model unverified (미확인 계약)
읽지 못한 곳과 형 오류, 외부 참조 경계를 검증하는 모델.
→ root [CWD] (found from cwd) · declared in .adm/model.adm
→ 2 unreadable places skipped · run adm check

## Map
- `entity Trip (여행)` 여행 하나
  → yaml · adm_instances/Trip/ · 2 instances
- `entity Booking (예약)` 여행 예약 하나
  → yaml · adm_instances/Booking/ · 2 instances
- `entity Log (기록)` 로그 한 줄
  → jsonl · adm_instances/Log.jsonl · 1 instance
- `entity Place (장소)` 장소 하나
  → yaml · adm_instances/Place/ · 0 instances
- `entity Ticket (외부 티켓)` 외부 시스템의 티켓 하나
  → external

## Awareness
→ none · list other models' targets in .admaware

$ adm brief --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "declared_in": ".adm/model.adm",
  "model_source": "model unverified (미확인 계약)",
  "summary": "읽지 못한 곳과 형 오류, 외부 참조 경계를 검증하는 모델.",
  "model_declared": true,
  "declaration_errors": 0,
  "instance_data_skipped": false,
  "notes": [
    {
      "kind": "unreadable_places",
      "count": 2
    }
  ],
  "map": [
    {
      "kind": "entity",
      "source": "entity Trip (여행)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 5,
        "end_line": 5
      },
      "name": "Trip",
      "title": "여행",
      "summary": "여행 하나",
      "medium": "yaml",
      "place": "adm_instances/Trip/",
      "path": "[CWD]/adm_instances/Trip",
      "count": 2
    },
    {
      "kind": "entity",
      "source": "entity Booking (예약)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 17,
        "end_line": 17
      },
      "name": "Booking",
      "title": "예약",
      "summary": "여행 예약 하나",
      "medium": "yaml",
      "place": "adm_instances/Booking/",
      "path": "[CWD]/adm_instances/Booking",
      "count": 2
    },
    {
      "kind": "entity",
      "source": "entity Log (기록)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 25,
        "end_line": 25
      },
      "name": "Log",
      "title": "기록",
      "summary": "로그 한 줄",
      "medium": "jsonl",
      "place": "adm_instances/Log.jsonl",
      "path": "[CWD]/adm_instances/Log.jsonl",
      "count": 1
    },
    {
      "kind": "entity",
      "source": "entity Place (장소)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 32,
        "end_line": 32
      },
      "name": "Place",
      "title": "장소",
      "summary": "장소 하나",
      "medium": "yaml",
      "place": "adm_instances/Place/",
      "path": "[CWD]/adm_instances/Place",
      "count": 0
    },
    {
      "kind": "entity",
      "source": "entity Ticket (외부 티켓)",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 39,
        "end_line": 39
      },
      "name": "Ticket",
      "title": "외부 티켓",
      "summary": "외부 시스템의 티켓 하나",
      "medium": "external"
    }
  ],
  "policies": [],
  "awareness": []
}

$ adm search Trip --where "budget = 500"
→ model root [CWD] (found from cwd)
→ 0 matches
→ 1 instance skipped (invalid values) · run adm check

$ adm search Trip --where "budget absent"
→ model root [CWD] (found from cwd)
→ 0 matches
→ 1 instance skipped (invalid values) · run adm check

$ adm search Trip --where "budget != 1000"
→ model root [CWD] (found from cwd)
→ 0 matches
→ 1 instance skipped (invalid values) · run adm check

$ adm search Trip --where "status = planning" --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
Trip/bad-budget · adm_instances/Trip/bad-budget.yaml
  status: planning
Trip/osaka · adm_instances/Trip/osaka.yaml
  status: planning

$ adm search Trip --where "status = done" --where "budget = 500"
→ model root [CWD] (found from cwd)
→ 0 matches

$ adm search Trip --values budget
→ model root [CWD] (found from cwd)
→ values of budget in 2 matches
→ 1 instance skipped (invalid values) · run adm check
- 1000 · 1

$ adm search Trip --pattern 500 --in budget --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "total": 0,
  "offset": 0,
  "results": [],
  "notes": [
    {
      "kind": "invalid_values",
      "count": 1
    }
  ]
}

$ adm search --related-to Trip/osaka --sort id
→ model root [CWD] (found from cwd)
→ 1 match
→ 2 unreadable places skipped · run adm check
→ 1 instance skipped (invalid values) · run adm check
→ outgoing refs to external Entity Ticket are not listed (external stores are not searched)
Booking/ok · adm_instances/Booking/ok.yaml
  trip: Trip/osaka

$ adm search --related-to Trip/osaka --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "total": 1,
  "offset": 0,
  "results": [
    {
      "address": "Booking/ok",
      "location": {
        "file": "adm_instances/Booking/ok.yaml"
      },
      "evidence": [
        {
          "field": "trip",
          "text": "Trip/osaka"
        }
      ]
    }
  ],
  "notes": [
    {
      "kind": "unreadable_places",
      "count": 2
    },
    {
      "kind": "invalid_values",
      "count": 1
    },
    {
      "kind": "external_outgoing_not_listed",
      "entity": "Ticket"
    }
  ]
}

$ adm search Booking --related-to Trip/osaka --sort id
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 unreadable place skipped · run adm check
→ 1 instance skipped (invalid values) · run adm check
Booking/ok · adm_instances/Booking/ok.yaml
  trip: Trip/osaka

$ adm search --related-to Ticket/t-1 --sort id
→ model root [CWD] (found from cwd)
→ 1 match
→ 2 unreadable places skipped · run adm check
→ incoming refs from external Entity Ticket are not indexed
→ Ticket is external: its outgoing refs are not known
Trip/osaka · adm_instances/Trip/osaka.yaml
  ticket: Ticket/t-1

$ adm check Trip/osaka
→ model root [CWD] (found from cwd)
# Trip/osaka · Trip (여행)
→ adm_instances/Trip/osaka.yaml
→ 0 errors, 0 warnings

## Invariants
→ no invariants declared

## References
→ 1 unreadable place skipped · run adm check
→ 1 instance skipped (invalid values) · run adm check
outgoing
- ticket → Ticket/t-1 · external store: adm read runs its op get
incoming
- Booking/ok › trip · adm_instances/Booking/ok.yaml:1

$ adm check Trip/osaka --check-external
? 1
→ model root [CWD] (found from cwd)
# Trip/osaka · Trip (여행)
→ adm_instances/Trip/osaka.yaml
error op get Ticket/t-1:1:31 ref-missing `place` points at Place/missing, which does not exist
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
→ 1 unreadable place skipped · run adm check
→ 1 instance skipped (invalid values) · run adm check
outgoing
- ticket → Ticket/t-1 · external store: adm read runs its op get
incoming
- Booking/ok › trip · adm_instances/Booking/ok.yaml:1

$ adm check Ticket/t-1 --check-external
? 1
→ model root [CWD] (found from cwd)
# Ticket/t-1 · Ticket (외부 티켓)
→ op get: sh .adm/scripts/get-ticket.sh t-1
error op get Ticket/t-1:1:31 ref-missing `place` points at Place/missing, which does not exist
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
→ incoming refs from external Entity Ticket are not indexed
outgoing
- place → Place/missing · not found
- parent → Ticket/t-loop · external store: adm read runs its op get
incoming
- Trip/osaka › ticket · adm_instances/Trip/osaka.yaml:3

$ adm check Trip/bad-budget --check-external
? 1
→ model root [CWD] (found from cwd)
# Trip/bad-budget · Trip (여행)
→ adm_instances/Trip/bad-budget.yaml
error adm_instances/Trip/bad-budget.yaml:2:9 type-mismatch `budget` is a number: write it without quotes
error adm_instances/Trip/bad-budget.yaml:3:1 ref-missing `ticket` points at Ticket/t-missing: op get returned null
→ 2 errors, 0 warnings

## Invariants
→ no invariants declared

## References
→ 1 unreadable place skipped · run adm check
→ 1 instance skipped (invalid values) · run adm check
outgoing
- ticket → Ticket/t-missing · not found
incoming
→ none

$ adm check --check-external
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Booking/bad-ref.yaml:1:7 ref-invalid `123` is not an address `<Entity>/<id>`
error adm_instances/Booking/broken.yaml:2:1 parse-error YAML: while parsing a flow sequence, expected ',' or ']'
error adm_instances/Log.jsonl:2:1 id-duplicate id `dup` is already used on line 1
error adm_instances/Trip/bad-budget.yaml:2:9 type-mismatch `budget` is a number: write it without quotes
error adm_instances/Trip/bad-budget.yaml:3:1 ref-missing `ticket` points at Ticket/t-missing: op get returned null
error op get Ticket/t-1:1:31 ref-missing `place` points at Place/missing, which does not exist
→ 6 errors, 0 warnings

$ adm check Log/dup
? 1
→ model root [CWD] (found from cwd)
# Log/dup · Log (기록)
→ adm_instances/Log.jsonl:1
error adm_instances/Log.jsonl:2:1 id-duplicate id `dup` is already used on line 1
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
outgoing
→ none
incoming
→ none

$ adm read Log/dup
→ model root [CWD] (found from cwd)
# Log/dup · Log (기록)
→ adm_instances/Log.jsonl:1 · depth 0 of 0
→ 1 problem in this instance · adm check Log/dup
```jsonc
{
  "msg": "first"
}
```

$ adm impact Trip.budget
→ model root [CWD] (found from cwd)
# impact of Trip.budget (예산) · field
→ 1 instance skipped (invalid values) · run adm check

## Declarations
→ none

## Instances
→ 1 instance with Trip.budget
- Trip/osaka › 1000 · adm_instances/Trip/osaka.yaml

## Text mentions (candidates)
→ none

$ adm impact Trip/osaka
→ model root [CWD] (found from cwd)
# impact of Trip/osaka (여행) · instance
→ 1 unreadable place skipped · run adm check
→ 1 instance skipped (invalid values) · run adm check

## Declarations
→ none

## Instances
→ 1 reference to Trip/osaka
- Booking/ok › trip → Trip/osaka · adm_instances/Booking/ok.yaml:1

## Text mentions (candidates)
→ none

`````
