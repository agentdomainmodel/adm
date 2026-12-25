# spec03 4.2 and spec04 2.5: single check

`adm check <address>` shows the instance's own problems, its Invariants as written, and its outgoing and incoming
references with their places.

`````console
$ adm check Trip/osaka-2026
? 1
→ model root [CWD] (found from cwd)
# Trip/osaka-2026 · Trip (여행)
→ adm_instances/Trip/osaka-2026.yaml
error adm_instances/Trip/osaka-2026.yaml:7:5 ref-missing `Day.stay` points at Hotel/gone, which does not exist
→ 1 error, 0 warnings

## Invariants
.adm/model.adm:11
```adm
invariant 끝난 여행에는 일차가 하나 이상 있다.
```
.adm/model.adm:12-15
```adm
invariant """
  일차의 날짜는 서로 겹치지 않는다.
  일차는 날짜 순으로 적는다.
  """
```

## References
→ incoming refs from external Entity Mail are not indexed
outgoing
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

$ adm check Trip/osaka-2027
? 1
→ model root [CWD] (found from cwd)
→ not found: Trip/osaka-2027 · adm search Trip

`````
