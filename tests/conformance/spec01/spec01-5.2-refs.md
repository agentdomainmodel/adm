# spec01 5.2: ref targets are root Entities without cycles between kinds

Self references are fine; `Trip` ↔ `Booking` is a cycle; `Day` is inside an Aggregate; `Person` does not exist.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:10:20 ref-cycle references form a cycle: Booking → Trip → Booking
error .adm/model.adm:23:16 ref-target-not-root `Day` is inside Aggregate Trip: ref points at root Entities only
error .adm/model.adm:24:17 ref-target-unknown no root Entity `Person` in this model
→ instance checks skipped: declaration errors
→ 3 errors, 0 warnings

```
