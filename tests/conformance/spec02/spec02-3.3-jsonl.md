# spec02 3.3: jsonl lines

One line is one Aggregate's canonical JSON with a top-level `"id"`; blank lines are ignored; JSON types are taken as
they are (`"2"` is not a number); `null`, `[]` for many and `{}` for choice·group are no value.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Booking.jsonl:4:37 type-mismatch `nights` is a number: write it without quotes
error adm_instances/Booking.jsonl:4:51 type-mismatch `checkin` is a date, not a number
error adm_instances/Booking.jsonl:4:67 type-mismatch `tags` is many: write a list, even for one value
error adm_instances/Booking.jsonl:5:1 parse-error a jsonl line holds one JSON object
error adm_instances/Booking.jsonl:6:23 parse-error JSON: unexpected end of the line
error adm_instances/Booking.jsonl:7:28 duplicate-key JSON: duplicate key `trip`
error adm_instances/Booking.jsonl:9:26 type-mismatch `trip` is text, not a boolean
error adm_instances/Booking.jsonl:10:51 type-mismatch `nights` holds integers up to 2^53 (9007199254740992) exactly, not `12345678901234567890`
→ 8 errors, 0 warnings

$ adm read Booking/edge-int
→ model root [CWD] (found from cwd)
# Booking/edge-int · Booking (예약)
→ adm_instances/Booking.jsonl:11 · depth 0 of 0
```jsonc
{
  "trip": "Trip/osaka-2026",
  "nights": 9007199254740992
}
```

$ adm read Booking/namba-hotel
→ model root [CWD] (found from cwd)
# Booking/namba-hotel · Booking (예약)
→ adm_instances/Booking.jsonl:1 · depth 0 of 0
```jsonc
{
  "trip": "Trip/osaka-2026",
  "nights": 2,
  "checkin": "2026-05-03",
  "payment": {
    "card": {
      "last4": "0482"
    }
  },
  "tags": [
    "가족"
  ]
}
```

`````
