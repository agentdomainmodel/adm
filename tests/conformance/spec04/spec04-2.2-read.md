# spec04 2.2: adm read shows one Aggregate in its view unit

Depth 1 opens the first layer of child instances and folds the next (`# →` with what is inside and how to open it);
`--depth 0` folds the first layer; a place inside (`Day/day-2`) starts the view there; a kind alone pages that kind;
more than 50 child instances of a kind are cut with `→ truncated … · next: --offset`; an unknown address is `→ not found`;
an upstream address reads the upstream's instance. Text output over 32 KiB is cut with `→ truncated: output over 32 KiB`.

`````console
$ adm read Trip/osaka-2026
→ model root [CWD] (found from cwd)
# Trip/osaka-2026 · Trip (여행)
→ adm_instances/Trip/osaka-2026.yaml · modified [..] · depth 1 of 2
```yaml
name: 오사카 가족 여행
status: planning
guide: home.Contact/kim
travelers:
  - name: 김하나
    relation: 배우자
Day:
  day-1:
    date: 2026-05-03
    plan: 간사이 공항 도착 후 난바로 이동.
    Stop:
      namba: …   # → 2 fields · adm read Trip/osaka-2026 Day/day-1/Stop/namba
  day-2:
    date: 2026-05-04
    Stop:
      umeda: …   # → 2 fields · adm read Trip/osaka-2026 Day/day-2/Stop/umeda
      dotonbori: …   # → 2 fields · adm read Trip/osaka-2026 Day/day-2/Stop/dotonbori
Photo:
  p-1:
    caption: 공항
```

$ adm read Trip/osaka-2026 --depth 0
→ model root [CWD] (found from cwd)
# Trip/osaka-2026 · Trip (여행)
→ adm_instances/Trip/osaka-2026.yaml · modified [..] · depth 0 of 2
```yaml
name: 오사카 가족 여행
status: planning
guide: home.Contact/kim
travelers:
  - name: 김하나
    relation: 배우자
Day:
  day-1: …   # → 2 fields, Stop ×1 · adm read Trip/osaka-2026 Day/day-1
  day-2: …   # → 1 field, Stop ×2 · adm read Trip/osaka-2026 Day/day-2
Photo:
  p-1: …   # → 1 field · adm read Trip/osaka-2026 Photo/p-1
```

$ adm read Trip/osaka-2026 --depth all --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Trip/osaka-2026",
  "entity": "Trip",
  "title": "여행",
  "medium": "yaml",
  "source": {
    "file": "adm_instances/Trip/osaka-2026.yaml"
  },
  "modified": "[..]",
  "depth": {
    "shown": 2,
    "max": 2
  },
  "data": {
    "name": "오사카 가족 여행",
    "status": "planning",
    "guide": "home.Contact/kim",
    "travelers": [
      {
        "name": "김하나",
        "relation": "배우자"
      }
    ],
    "Day": {
      "day-1": {
        "date": "2026-05-03",
        "plan": "간사이 공항 도착 후 난바로 이동.",
        "Stop": {
          "namba": {
            "place": "난바",
            "note": "숙소 근처"
          }
        }
      },
      "day-2": {
        "date": "2026-05-04",
        "Stop": {
          "umeda": {
            "place": "우메다",
            "note": "전망대"
          },
          "dotonbori": {
            "place": "도톤보리",
            "note": "저녁"
          }
        }
      }
    },
    "Photo": {
      "p-1": {
        "caption": "공항"
      }
    }
  },
  "collapsed": {},
  "truncated": []
}

$ adm read Trip/osaka-2026 Day/day-2
→ model root [CWD] (found from cwd)
# Trip/osaka-2026 › Day/day-2 · Trip (여행)
→ adm_instances/Trip/osaka-2026.yaml · modified [..] · depth 1 of 1
```yaml
date: 2026-05-04
Stop:
  umeda:
    place: 우메다
    note: 전망대
  dotonbori:
    place: 도톤보리
    note: 저녁
```

$ adm read Trip/long Day --offset 55
→ model root [CWD] (found from cwd)
# Trip/long › Day · Trip (여행)
→ adm_instances/Trip/long.yaml · modified [..] · depth 1 of 1
→ truncated: showing Day 56-60 of 60
```yaml
Day:
  d-56:
    date: 2026-06-26
  d-57:
    date: 2026-06-27
  d-58:
    date: 2026-06-28
  d-59:
    date: 2026-06-29
  d-60:
    date: 2026-06-30
```

$ adm read Trip/long Day --offset 58 --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Trip/long",
  "inside": "Day",
  "entity": "Trip",
  "title": "여행",
  "medium": "yaml",
  "source": {
    "file": "adm_instances/Trip/long.yaml"
  },
  "modified": "[..]",
  "depth": {
    "shown": 1,
    "max": 1
  },
  "data": {
    "Day": {
      "d-59": {
        "date": "2026-06-29"
      },
      "d-60": {
        "date": "2026-06-30"
      }
    }
  },
  "collapsed": {},
  "truncated": [
    {
      "kind": "Day",
      "shown_from": 59,
      "shown_to": 60,
      "total": 60,
      "next_by_place": false
    }
  ]
}

$ adm read Trip/long Day --offset 70
→ model root [CWD] (found from cwd)
# Trip/long › Day · Trip (여행)
→ adm_instances/Trip/long.yaml · modified [..] · depth 1 of 1
→ truncated: showing no Day of 60
```yaml
Day:
```

$ adm read Trip/long Day --limit 0
→ model root [CWD] (found from cwd)
# Trip/long › Day · Trip (여행)
→ adm_instances/Trip/long.yaml · modified [..] · depth 1 of 1
→ truncated: showing no Day of 60
```yaml
Day:
```

$ adm read Trip/long --depth 0
→ model root [CWD] (found from cwd)
# Trip/long · Trip (여행)
→ adm_instances/Trip/long.yaml · modified [..] · depth 0 of 1
→ truncated: showing Day 1-50 of 60 · next: --offset 50
```yaml
name: 긴 여행
Day:
  d-1: …   # → 1 field · adm read Trip/long Day/d-1
  d-2: …   # → 1 field · adm read Trip/long Day/d-2
  d-3: …   # → 1 field · adm read Trip/long Day/d-3
  d-4: …   # → 1 field · adm read Trip/long Day/d-4
  d-5: …   # → 1 field · adm read Trip/long Day/d-5
  d-6: …   # → 1 field · adm read Trip/long Day/d-6
  d-7: …   # → 1 field · adm read Trip/long Day/d-7
  d-8: …   # → 1 field · adm read Trip/long Day/d-8
  d-9: …   # → 1 field · adm read Trip/long Day/d-9
  d-10: …   # → 1 field · adm read Trip/long Day/d-10
  d-11: …   # → 1 field · adm read Trip/long Day/d-11
  d-12: …   # → 1 field · adm read Trip/long Day/d-12
  d-13: …   # → 1 field · adm read Trip/long Day/d-13
  d-14: …   # → 1 field · adm read Trip/long Day/d-14
  d-15: …   # → 1 field · adm read Trip/long Day/d-15
  d-16: …   # → 1 field · adm read Trip/long Day/d-16
  d-17: …   # → 1 field · adm read Trip/long Day/d-17
  d-18: …   # → 1 field · adm read Trip/long Day/d-18
  d-19: …   # → 1 field · adm read Trip/long Day/d-19
  d-20: …   # → 1 field · adm read Trip/long Day/d-20
  d-21: …   # → 1 field · adm read Trip/long Day/d-21
  d-22: …   # → 1 field · adm read Trip/long Day/d-22
  d-23: …   # → 1 field · adm read Trip/long Day/d-23
  d-24: …   # → 1 field · adm read Trip/long Day/d-24
  d-25: …   # → 1 field · adm read Trip/long Day/d-25
  d-26: …   # → 1 field · adm read Trip/long Day/d-26
  d-27: …   # → 1 field · adm read Trip/long Day/d-27
  d-28: …   # → 1 field · adm read Trip/long Day/d-28
  d-29: …   # → 1 field · adm read Trip/long Day/d-29
  d-30: …   # → 1 field · adm read Trip/long Day/d-30
  d-31: …   # → 1 field · adm read Trip/long Day/d-31
  d-32: …   # → 1 field · adm read Trip/long Day/d-32
  d-33: …   # → 1 field · adm read Trip/long Day/d-33
  d-34: …   # → 1 field · adm read Trip/long Day/d-34
  d-35: …   # → 1 field · adm read Trip/long Day/d-35
  d-36: …   # → 1 field · adm read Trip/long Day/d-36
  d-37: …   # → 1 field · adm read Trip/long Day/d-37
  d-38: …   # → 1 field · adm read Trip/long Day/d-38
  d-39: …   # → 1 field · adm read Trip/long Day/d-39
  d-40: …   # → 1 field · adm read Trip/long Day/d-40
  d-41: …   # → 1 field · adm read Trip/long Day/d-41
  d-42: …   # → 1 field · adm read Trip/long Day/d-42
  d-43: …   # → 1 field · adm read Trip/long Day/d-43
  d-44: …   # → 1 field · adm read Trip/long Day/d-44
  d-45: …   # → 1 field · adm read Trip/long Day/d-45
  d-46: …   # → 1 field · adm read Trip/long Day/d-46
  d-47: …   # → 1 field · adm read Trip/long Day/d-47
  d-48: …   # → 1 field · adm read Trip/long Day/d-48
  d-49: …   # → 1 field · adm read Trip/long Day/d-49
  d-50: …   # → 1 field · adm read Trip/long Day/d-50
```

$ adm read Trip/huge --depth 0
→ model root [CWD] (found from cwd)
# Trip/huge · Trip (여행)
→ adm_instances/Trip/huge.yaml · modified [..] · depth 0 of 1
```yaml
name: 큰 여행
Day:
  d-1: …   # → 1 field · adm read Trip/huge Day/d-1
  d-2: …   # → 1 field · adm read Trip/huge Day/d-2
  d-3: …   # → 1 field · adm read Trip/huge Day/d-3
  d-4: …   # → 1 field · adm read Trip/huge Day/d-4
  d-5: …   # → 1 field · adm read Trip/huge Day/d-5
  d-6: …   # → 1 field · adm read Trip/huge Day/d-6
  d-7: …   # → 1 field · adm read Trip/huge Day/d-7
  d-8: …   # → 1 field · adm read Trip/huge Day/d-8
  d-9: …   # → 1 field · adm read Trip/huge Day/d-9
  d-10: …   # → 1 field · adm read Trip/huge Day/d-10
  d-11: …   # → 1 field · adm read Trip/huge Day/d-11
  d-12: …   # → 1 field · adm read Trip/huge Day/d-12
  d-13: …   # → 1 field · adm read Trip/huge Day/d-13
  d-14: …   # → 1 field · adm read Trip/huge Day/d-14
  d-15: …   # → 1 field · adm read Trip/huge Day/d-15
  d-16: …   # → 1 field · adm read Trip/huge Day/d-16
  d-17: …   # → 1 field · adm read Trip/huge Day/d-17
  d-18: …   # → 1 field · adm read Trip/huge Day/d-18
  d-19: …   # → 1 field · adm read Trip/huge Day/d-19
  d-20: …   # → 1 field · adm read Trip/huge Day/d-20
  d-21: …   # → 1 field · adm read Trip/huge Day/d-21
  d-22: …   # → 1 field · adm read Trip/huge Day/d-22
  d-23: …   # → 1 field · adm read Trip/huge Day/d-23
  d-24: …   # → 1 field · adm read Trip/huge Day/d-24
  d-25: …   # → 1 field · adm read Trip/huge Day/d-25
  d-26: …   # → 1 field · adm read Trip/huge Day/d-26
  d-27: …   # → 1 field · adm read Trip/huge Day/d-27
  d-28: …   # → 1 field · adm read Trip/huge Day/d-28
  d-29: …   # → 1 field · adm read Trip/huge Day/d-29
  d-30: …   # → 1 field · adm read Trip/huge Day/d-30
  d-31: …   # → 1 field · adm read Trip/huge Day/d-31
  d-32: …   # → 1 field · adm read Trip/huge Day/d-32
  d-33: …   # → 1 field · adm read Trip/huge Day/d-33
  d-34: …   # → 1 field · adm read Trip/huge Day/d-34
  d-35: …   # → 1 field · adm read Trip/huge Day/d-35
  d-36: …   # → 1 field · adm read Trip/huge Day/d-36
  d-37: …   # → 1 field · adm read Trip/huge Day/d-37
  d-38: …   # → 1 field · adm read Trip/huge Day/d-38
  d-39: …   # → 1 field · adm read Trip/huge Day/d-39
  d-40: …   # → 1 field · adm read Trip/huge Day/d-40
```

$ adm read Trip/osaka-2027
? 1
→ model root [CWD] (found from cwd)
→ not found: Trip/osaka-2027 · adm search Trip

$ adm read Trip/osaka-2027 --json
? 1
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "not-found",
    "message": "not found: Trip/osaka-2027 · adm search Trip"
  }
}

$ adm read home.Contact/kim
→ model root [CWD] (found from cwd)
# home.Contact/kim · home.Contact (연락처)
→ home/adm_instances/Contact/kim.yaml · modified [..] · depth 0 of 0
```yaml
name: 김하나
```

$ adm read Day/day-1
? 2
error invalid-argument `Day` is inside Aggregate Trip: address the root and give the place inside

$ adm read not-an-address
? 2
error invalid-argument `not-an-address` is not an address `<Entity>/<id>` or `<alias>.<Entity>/<id>`

`````
