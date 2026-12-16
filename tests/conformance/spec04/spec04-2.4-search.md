# spec04 2.3·2.4 and spec03 2·3: adm search

Conditions use the field-path rules of 2.3 (the same element for structured paths, `!=` true when empty and "not in" for lists,
dates by written date when one side is date-only, offsets not mixed). Without Entities the search covers the own file Entities
and the used upstream ones. Files that failed to parse are reported, not hidden.

`````console
$ adm search --where "status = planning" --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/jeju · adm_instances/Trip/jeju.yaml
  status: planning
Trip/osaka-2026 · adm_instances/Trip/osaka-2026.yaml
  status: planning

$ adm search Trip --where "Day.date >= 2026-05-04" --where "Day.plan exists"
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
Trip/jeju › Day/day-1 · adm_instances/Trip/jeju.yaml
  Day/day-1 › date: 2026-05-05
  Day/day-1 › plan: 한라산

$ adm search Trip --where "travelers.name = 박둘" --where "travelers.age < 10"
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
Trip/osaka-2026 › travelers[1] · adm_instances/Trip/osaka-2026.yaml
  travelers[1] › name: 박둘
  travelers[1] › age: 7

$ adm search Trip --where "payments = card" --where "payments.card.amount >= 10000"
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
Trip/osaka-2026 › payments[0] · adm_instances/Trip/osaka-2026.yaml
  payments[0]: card
  payments[0] › card.amount: 50000

$ adm search Trip --where "payments != card" --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/jeju · adm_instances/Trip/jeju.yaml
  payments: (absent)
Trip/tokyo-2025 · adm_instances/Trip/tokyo-2025.yaml
  payments[0]: cash

$ adm search Trip --where "tags != 업무" --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/jeju · adm_instances/Trip/jeju.yaml
  tags: (absent)
Trip/osaka-2026 · adm_instances/Trip/osaka-2026.yaml
  tags: 가족
  tags: 봄

$ adm search Trip --where "status != done" --where "budget absent"
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
Trip/jeju · adm_instances/Trip/jeju.yaml
  status: planning
  budget: (absent)

$ adm search Trip --where "Day.date < 2026-01-01T00:00+09:00"
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
→ 1 instances skipped (date offset mismatch)
Trip/tokyo-2025 › Day/day-1 · adm_instances/Trip/tokyo-2025.yaml
  Day/day-1 › date: 2025-11-02T09:00+09:00

$ adm search --spec Upcoming
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/jeju › Day/day-1 · adm_instances/Trip/jeju.yaml
  Day/day-1 › date: 2026-05-05
Trip/osaka-2026 › Day/day-1 · adm_instances/Trip/osaka-2026.yaml
  Day/day-1 › date: 2026-05-03T10:00

$ adm search --spec Done
? 2
error invalid-argument `Done` is a Specification of Trip, Booking: write <Entity>.Done

$ adm search --spec Trip.Done --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "total": 1,
  "offset": 0,
  "results": [
    {
      "address": "Trip/tokyo-2025",
      "location": "adm_instances/Trip/tokyo-2025.yaml",
      "evidence": [
        {
          "field": "status",
          "text": "done"
        }
      ]
    }
  ],
  "not_indexed": 1,
  "skipped": 0,
  "notes": []
}

$ adm search --spec Pleasant
? 1
→ model root [CWD] (found from cwd)
→ Pleasant has no where: judge by criteria: 모두가 즐거웠다고 말한 여행.

$ adm search --pattern 측 --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Note/weather · adm_instances/Note/weather.md
  text: 오사카에서 측정한 날씨 메모. Osaka Weather
Trip/tokyo-2025 › Day/day-1 · adm_instances/Trip/tokyo-2025.yaml
  Day/day-1 › plan: 관측 결과 공유

$ adm search --pattern "osaka weather" --sort id
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
Note/weather · adm_instances/Note/weather.md
  text: 오사카에서 측정한 날씨 메모. Osaka Weather

$ adm search --pattern "osaka weather" --case-sensitive
→ model root [CWD] (found from cwd)
→ 0 matches
→ 1 file not indexed (parse errors) · run adm check

$ adm search --pattern 김하 --field travelers.name --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/osaka-2026 › travelers[0] · adm_instances/Trip/osaka-2026.yaml
  travelers[0] › name: 김하나
Trip/tokyo-2025 › travelers[0] · adm_instances/Trip/tokyo-2025.yaml
  travelers[0] › name: 김하나

$ adm search --pattern "도착|공유" --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/osaka-2026 › Day/day-1 · adm_instances/Trip/osaka-2026.yaml
  Day/day-1 › plan: 간사이 공항 도착 후 난바로 이동
Trip/tokyo-2025 › Day/day-1 · adm_instances/Trip/tokyo-2025.yaml
  Day/day-1 › plan: 관측 결과 공유

$ adm search --ref-to Trip/osaka-2026 --sort id
→ model root [CWD] (found from cwd)
→ 3 matches
→ 1 file not indexed (parse errors) · run adm check
→ incoming refs from external Entity Mail are not indexed
Booking/kyoto-ryokan · adm_instances/Booking.jsonl:2
  trip: Trip/osaka-2026
Booking/namba-hotel · adm_instances/Booking.jsonl:1
  trip: Trip/osaka-2026
Note/weather · adm_instances/Note/weather.md
  about: Trip/osaka-2026

$ adm search --ref-to home.Contact/kim
→ model root [CWD] (found from cwd)
→ 1 match
→ 1 file not indexed (parse errors) · run adm check
Trip/osaka-2026 · adm_instances/Trip/osaka-2026.yaml
  guide: home.Contact/kim

$ adm search --ref-to home.Place/seoul --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
home.Contact/kim · home/adm_instances/Contact/kim.yaml
  lives: Place/seoul
home.Contact/park · home/adm_instances/Contact/park.yaml
  lives: Place/seoul

$ adm search Trip --pattern 한 --field nope
? 2
error invalid-argument --field: no Entity searched has the field path `nope`

$ adm search Trip --values Day
? 2
error invalid-argument --values: `Day` is an Entity, not a field: name one of its fields (`Day.date`)

$ adm search Trip --values travelers
? 2
error invalid-argument --values: `travelers` is a group: name one of its sub-fields (`travelers.name`)

$ adm search --related-to home.Contact/kim --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
→ 1 file not indexed (parse errors) · run adm check
Trip/osaka-2026 · adm_instances/Trip/osaka-2026.yaml
  guide: home.Contact/kim
home.Place/seoul · home/adm_instances/Place/seoul.yaml
  ← home.Contact/kim lives

$ adm search --related-to Trip/osaka-2026 --sort id
→ model root [CWD] (found from cwd)
→ 4 matches
→ 1 file not indexed (parse errors) · run adm check
→ incoming refs from external Entity Mail are not indexed
Booking/kyoto-ryokan · adm_instances/Booking.jsonl:2
  trip: Trip/osaka-2026
Booking/namba-hotel · adm_instances/Booking.jsonl:1
  trip: Trip/osaka-2026
Note/weather · adm_instances/Note/weather.md
  about: Trip/osaka-2026
home.Contact/kim · home/adm_instances/Contact/kim.yaml
  ← Trip/osaka-2026 guide

$ adm search Trip --values tags
→ model root [CWD] (found from cwd)
→ values of tags in 3 matches
→ 1 file not indexed (parse errors) · run adm check
- 가족 · 1
- 봄 · 1
- 업무 · 1

$ adm search --where "nights exists" --count
→ model root [CWD] (found from cwd)
→ 2 matches

$ adm search Trip --values tags --count
? 2
error invalid-argument --values and --count cannot be used together

$ adm search --where "weather = 맑음"
? 2
error invalid-argument no Entity searched has the field path `weather`

$ adm search --where "budget > 많이"
? 2
error invalid-argument --where `budget > 많이`: `많이` is not a number

$ adm search Mail
→ model root [CWD] (found from cwd)
→ 0 matches
→ Mail is external: use its Repository ops (adm model Mail)

$ adm search Day
? 2
error invalid-argument `Day` is inside Aggregate Trip: search its root

$ adm search home.Contact --where "name = 박둘"
→ model root [CWD] (found from cwd)
→ 1 match
home.Contact/park · home/adm_instances/Contact/park.yaml
  name: 박둘

$ adm search --sort id --limit 2
→ model root [CWD] (found from cwd)
→ 9 matches · showing 1-2 · next: --offset 2
→ 1 file not indexed (parse errors) · run adm check
Booking/kyoto-ryokan · adm_instances/Booking.jsonl:2
Booking/namba-hotel · adm_instances/Booking.jsonl:1

$ adm search --sort id --limit 2 --offset 2 --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "total": 9,
  "offset": 2,
  "results": [
    {
      "address": "Booking/shinjuku",
      "location": "adm_instances/Booking.jsonl:3",
      "evidence": []
    },
    {
      "address": "Note/weather",
      "location": "adm_instances/Note/weather.md",
      "evidence": []
    }
  ],
  "not_indexed": 1,
  "skipped": 0,
  "notes": []
}

`````
