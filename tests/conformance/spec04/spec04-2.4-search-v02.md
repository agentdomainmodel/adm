# spec04 2.4 (v0.2): container-existence where, date many !=, --in, --show, id where, and grep habit guards

`where` sub-paths require their enclosing container/branch to exist, `date many !=` skips incomparable offset mixes,
`--show` projects scalar/id values (deduplicating against evidence in text while keeping full typed JSON),
`--where` supports `id` / `<Child>.id` with `=` and `!=`, and grep habits (`\|` with 0 matches, `-i`, missing spaces) are guarded.

`````console
$ adm search Trip --where "contact.email absent" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka · adm_instances/Trip/osaka.yaml
  contact.email: (absent)

$ adm search Trip --where "contact.email != busan@example.com" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka · adm_instances/Trip/osaka.yaml
  contact.email: (absent)

$ adm search Trip --where "contact absent" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/jeju · adm_instances/Trip/jeju.yaml
  contact: (absent)

$ adm search Trip --where "payment.card.last4 absent" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka · adm_instances/Trip/osaka.yaml
  payment.card.last4: (absent)

$ adm search Trip --where "payment.card.last4 != 0482" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka · adm_instances/Trip/osaka.yaml
  payment.card.last4: (absent)

$ adm search Trip --where "payments.card.amount absent" --sort id
→ model root [CWD] (found from cwd)
→ 0 matches

$ adm search Trip --where "dates != 2026-05-03T10:00+09:00" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 instance skipped (mixed date offsets)
Trip/jeju · adm_instances/Trip/jeju.yaml
  dates: 2026-05-04T10:00+09:00

$ adm search --where "id = osaka" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka · adm_instances/Trip/osaka.yaml
  id: osaka

$ adm search Trip --where "id != osaka" --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
Trip/busan · adm_instances/Trip/busan.yaml
  id: busan
Trip/jeju · adm_instances/Trip/jeju.yaml
  id: jeju

$ adm search Trip --where "Day.id = day-2" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka › Day/day-2 · adm_instances/Trip/osaka.yaml
  Day/day-2 › id: day-2

$ adm search Trip --where "Day.id != day-1" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka › Day/day-2 · adm_instances/Trip/osaka.yaml
  Day/day-2 › id: day-2

$ adm search Trip --where "id exists"
? 2
error invalid-argument --where `id exists`: `id` is an instance id: use = or !=

$ adm search Trip --where "Day.id > day-1"
? 2
error invalid-argument --where `Day.id > day-1`: `Day.id` is an instance id: use = or !=

$ adm search Trip --where "status=planning"
? 2
error invalid-argument --where `status=planning`: invalid field path `status=planning`: put spaces around the operator (e.g. `status = value`)

$ adm search Trip --values id
? 2
error invalid-argument --values: no Entity searched has the field path `id` · run adm model Trip

$ adm search Trip --where "status = planning" --show status --show budget --show tags --show Day.id --show summary_note --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
Trip/jeju · adm_instances/Trip/jeju.yaml
  status: planning
  budget: (absent)
  tags: (absent)
  Day.id: day-1
  summary_note: (absent)
Trip/osaka · adm_instances/Trip/osaka.yaml
  status: planning
  budget: 2000000
  tags: 가족, 봄
  Day.id: day-1, day-2
  summary_note: 첫째 줄은 간사이 공항에서 난바까지 이동하는 일정을 적습니다. 둘째 줄은 도톤보리와 구로몬 시장에서 저녁을 먹고 숙소에 체크인하는 아주 긴 설명으로 120자를 훌쩍 넘기도록 길게 작성한 테스트 문장입니다. 여기 뒤는…

$ adm search --show budget --sort id
→ model root [CWD] (found from cwd)
→ 4 matches
Note/memo · adm_instances/Note/memo.md
Trip/busan · adm_instances/Trip/busan.yaml
  budget: 500000
Trip/jeju · adm_instances/Trip/jeju.yaml
  budget: (absent)
Trip/osaka · adm_instances/Trip/osaka.yaml
  budget: 2000000

$ adm search --where "id = osaka" --show id --show status --show status --show budget --show tags --show payments.card.amount --show Day.id --show contact.email --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "total": 1,
  "offset": 0,
  "results": [
    {
      "address": "Trip/osaka",
      "location": {
        "file": "adm_instances/Trip/osaka.yaml"
      },
      "evidence": [
        {
          "field": "id",
          "text": "osaka"
        }
      ],
      "shown": [
        {
          "path": "id",
          "value": "osaka"
        },
        {
          "path": "status",
          "value": "planning"
        },
        {
          "path": "budget",
          "value": 2000000
        },
        {
          "path": "tags",
          "value": [
            "가족",
            "봄"
          ]
        },
        {
          "path": "payments.card.amount",
          "value": [
            50000
          ]
        },
        {
          "path": "Day.id",
          "value": [
            "day-1",
            "day-2"
          ]
        },
        {
          "path": "contact.email",
          "value": null
        }
      ]
    }
  ],
  "notes": []
}

$ adm search Trip --show contact
? 2
error invalid-argument --show: `contact` is a group: name one of its sub-fields (`contact.email`)

$ adm search Trip --show Day
? 2
error invalid-argument --show: `Day` is an Entity, not a field: name one of its fields (`Day.date`)

$ adm search Trip --show budget --count
? 2
error invalid-argument --show cannot be used with --count or --values

$ adm search Trip --show budget --values status
? 2
error invalid-argument --show cannot be used with --count or --values

$ adm search Trip --pattern "오사카\|제주" --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "total": 0,
  "offset": 0,
  "results": [],
  "notes": [
    {
      "kind": "pattern_escaped_or"
    }
  ]
}

$ adm search Trip --pattern "오사카|제주" -i --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
Trip/jeju · adm_instances/Trip/jeju.yaml
  name: 제주 여행
Trip/osaka · adm_instances/Trip/osaka.yaml
  name: 오사카 여행

$ adm search Trip --pattern "오사카" -i --case-sensitive --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "invalid-argument",
    "message": "the argument '-i' cannot be used with '--case-sensitive'"
  }
}

$ adm search Trip --pattern osaka --field name --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "invalid-argument",
    "message": "unexpected argument '--field' found"
  }
}

$ adm search Trip --pattern osaka --in id --sort id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka · adm_instances/Trip/osaka.yaml
  id: osaka

$ adm search --where "budget > 0" --where "text exists" --show budget
→ model root [CWD] (found from cwd)
→ 0 matches

$ adm search Trip --where "id = osaka" --where "id = jeju"
→ model root [CWD] (found from cwd)
→ 0 matches

$ adm search Trip --where "Day.id = day-2" --show Day.id
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka › Day/day-2 · adm_instances/Trip/osaka.yaml
  Day/day-2 › id: day-2
  Day.id: day-1, day-2

$ adm search Trip --where "Day.plan absent" --show Day.plan
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka › Day/day-2 · adm_instances/Trip/osaka.yaml
  Day.plan: (absent)
  Day.plan: 도착

$ adm search Trip --show payment.card
? 2
error invalid-argument --show: `payment.card` ends at an option: write `<choice> = <option>`

$ adm search Trip --show nope
? 2
error invalid-argument --show: no Entity searched has the field path `nope` · run adm model Trip

$ adm search --show nope
? 2
error invalid-argument --show: no Entity searched has the field path `nope` · run adm model <Entity>

$ adm search --spec HasDay2
→ model root [CWD] (found from cwd)
→ 1 match
Trip/osaka › Day/day-2 · adm_instances/Trip/osaka.yaml
  Day/day-2 › id: day-2

$ adm model Trip.id
? 1
→ model root [CWD] (found from cwd)
→ no element `Trip.id` · adm brief

$ adm impact Trip.id
? 1
→ model root [CWD] (found from cwd)
→ no element `Trip.id` · adm brief

`````
