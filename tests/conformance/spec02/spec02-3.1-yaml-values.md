# spec02 3.1: YAML values read through the declaration

Written text is kept as written (`001234`, `yes` are text); empty values (no key, empty, unquoted `null`·`~`,
`""`, `[]` for many, `{}` for group·choice) mean no value; quoted `"null"` is text; the rest are layer-3 errors.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Booking/bad-refs.yaml:1:1 ref-missing `trip` points at Trip/osaka-2027, which does not exist
error adm_instances/Booking/bad-refs.yaml:2:10 required-missing required field `last4` of `payment.card` has no value
error adm_instances/Booking/bad-refs.yaml:3:24 undeclared-key `reason` is not a sub-field of `status.confirmed`
error adm_instances/Booking/broken.yaml:2:1 parse-error YAML: while parsing a flow sequence, expected ',' or ']'
error adm_instances/Booking/dup-key.yaml:2:1 duplicate-key YAML: duplicate key `trip` (first at line 1)
error adm_instances/Booking/not-address.yaml:1:7 ref-invalid `osaka-2026` is not an address `<Entity>/<id>`
error adm_instances/Booking/wrong-kind.yaml:1:7 ref-invalid `Booking/kyoto-ryokan` points at Booking, but `trip` takes Trip
error adm_instances/Booking/wrong-kind.yaml:3:3 type-mismatch `payment` is a choice: pick one option
error adm_instances/Trip/no-status.yaml:1:1 required-missing required field `status` of Trip has no value
error adm_instances/Trip/no-status.yaml:2:9 type-mismatch `budget` is a number, not `1_000`
error adm_instances/Trip/wrong-values.yaml:2:7 type-mismatch `code` is text, not an empty list
error adm_instances/Trip/wrong-values.yaml:3:9 type-mismatch `budget` is a number: write it without quotes
error adm_instances/Trip/wrong-values.yaml:4:8 type-mismatch `start` is an ISO 8601 date (YYYY-MM-DD[THH:MM]), not `2026-05`
error adm_instances/Trip/wrong-values.yaml:5:7 type-mismatch `tags` is many: write a list, even for one value
error adm_instances/Trip/wrong-values.yaml:6:9 choice-unknown `paused` is not an option of `status`: planning | done
error adm_instances/Trip/wrong-values.yaml:8:5 required-missing required field `name` of `travelers` has no value
error adm_instances/Trip/wrong-values.yaml:9:5 type-mismatch `travelers` has an empty element: remove it
error adm_instances/Trip/wrong-values.yaml:11:3 id-invalid `Day-One` is not a valid name: use lowercase letters, digits and `-` between them
error adm_instances/Trip/wrong-values.yaml:12:11 type-mismatch `date` is an ISO 8601 date (YYYY-MM-DD[THH:MM]), not `5월 3일`
error adm_instances/Trip/wrong-values.yaml:13:5 undeclared-key `weather` is not a field or an Entity of Day
error adm_instances/Trip/wrong-values.yaml:14:1 undeclared-key `color` is not a field or an Entity of Trip
→ 21 errors, 0 warnings

$ adm read Trip/osaka-2026 --json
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
    "shown": 1,
    "max": 1
  },
  "data": {
    "name": "오사카 가족 여행",
    "code": "001234",
    "answer": "yes",
    "budget": 2000000,
    "start": "2026-05-03T10:00+09:00",
    "tags": [
      "가족"
    ],
    "status": "planning",
    "travelers": [
      {
        "name": "김하나",
        "relation": "배우자"
      }
    ],
    "Day": {
      "day-1": {
        "date": "2026-05-03",
        "plan": "간사이 공항 도착 후 난바로 이동./n오후에는 숙소에서 쉰다./n"
      },
      "day-2": {
        "date": "2026-05-04"
      },
      "day-3": {}
    }
  },
  "collapsed": {},
  "truncated": []
}

$ adm read Trip/empty-values
→ model root [CWD] (found from cwd)
# Trip/empty-values · Trip (여행)
→ adm_instances/Trip/empty-values.yaml · modified [..] · depth 0 of 0
```yaml
name: 빈 값 모음
status: done
```

$ adm read Booking/namba-hotel --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Booking/namba-hotel",
  "entity": "Booking",
  "title": "예약",
  "medium": "yaml",
  "source": {
    "file": "adm_instances/Booking/namba-hotel.yaml"
  },
  "modified": "[..]",
  "depth": {
    "shown": 0,
    "max": 0
  },
  "data": {
    "trip": "Trip/osaka-2026",
    "payment": {
      "card": {
        "last4": "0482"
      }
    },
    "status": "cancelled"
  },
  "collapsed": {},
  "truncated": []
}

`````
