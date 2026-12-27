# spec04 2.4 (D116): without Entities, a value one Entity cannot take is a non-match there

`status` is a choice in both Entities with different options. `status = done` finds the Trip and leaves
the Bookings unmatched; only a value no Entity can take is an argument error.

`````console
$ adm search --where "status = done"
→ model root [CWD] (found from cwd)
→ 1 match
Trip/jeju · adm_instances/Trip/jeju.yaml
  status: done

$ adm search --where "status = confirmed"
→ model root [CWD] (found from cwd)
→ 1 match
Booking/b-1 · adm_instances/Booking.jsonl:1
  status: confirmed

$ adm search --where "status = nope"
? 2
error invalid-argument --where `status = nope`: `nope` is not an option of `status` · run adm model <Entity>

$ adm search Trip --where "status = nope"
? 2
error invalid-argument --where `status = nope`: `nope` is not an option of `status` · run adm model Trip

`````
