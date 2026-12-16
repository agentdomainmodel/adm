# spec03 4.2 and spec04 2.5: single check

`adm check <address>` shows the instance's own problems, its Invariants as written, and its outgoing and incoming
references with their places. An upstream address is checked against the upstream's declaration (its own upstream
is not followed).

`````console
$ adm check Trip/osaka-2026
? 1
→ model root [CWD] (found from cwd)
# Trip/osaka-2026 · Trip (여행)
→ adm_instances/Trip/osaka-2026.yaml
error adm_instances/Trip/osaka-2026.yaml:7:5 ref-missing `Day.stay` points at Hotel/gone, which does not exist
→ 1 error, 0 warnings

## Invariants
.adm/model.adm:14
```adm
invariant 끝난 여행에는 일차가 하나 이상 있다.
```
.adm/model.adm:15-18
```adm
invariant """
  일차의 날짜는 서로 겹치지 않는다.
  일차는 날짜 순으로 적는다.
  """
```

## References
→ incoming refs from external Entity Mail are not indexed
outgoing
- guide → home.Contact/kim · home/adm_instances/Contact/kim.yaml
- Day/day-1 › stay → Hotel/namba · adm_instances/Hotel/namba.yaml
- Day/day-2 › stay → Hotel/gone · not found
incoming
- Booking/namba-hotel › trip · adm_instances/Booking/namba-hotel.yaml:1
- Booking/second › trip · adm_instances/Booking/second.yaml:1

$ adm check Booking/namba-hotel --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "target": "Booking/namba-hotel",
  "diagnostics": [],
  "errors": 0,
  "warnings": 0,
  "notes": [],
  "instance": {
    "address": "Booking/namba-hotel",
    "entity": "Booking",
    "title": "예약",
    "location": {
      "file": "adm_instances/Booking/namba-hotel.yaml"
    },
    "invariants": [],
    "outgoing": [
      {
        "address": "Trip/osaka-2026",
        "field": "trip",
        "location": {
          "file": "adm_instances/Trip/osaka-2026.yaml"
        },
        "status": "found"
      }
    ],
    "incoming": [],
    "notes": []
  }
}

$ adm check home.Contact/kim
→ model root [CWD] (found from cwd)
# home.Contact/kim · home.Contact (연락처)
→ home/adm_instances/Contact/kim.yaml
warning home/adm_instances/Contact/kim.yaml:2:1 ref-unchecked `lives` → far.Place/seoul points into an upstream of an upstream: not checked
→ 0 errors, 1 warning

## Invariants
home/.adm/model.adm:14
```adm
invariant 연락처에는 연락할 길이 하나 이상 있다.
```

## References
outgoing
- lives → far.Place/seoul · upstream of an upstream: not followed
incoming
- Trip/osaka-2026 › guide · adm_instances/Trip/osaka-2026.yaml:2

$ adm check Trip/osaka-2027
? 1
→ model root [CWD] (found from cwd)
→ not found: Trip/osaka-2027 · adm search Trip

`````
