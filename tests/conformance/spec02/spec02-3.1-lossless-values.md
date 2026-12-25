# spec02 3.1: numbers that lose precision and empty `many` `group` elements are errors

Numbers that cannot round-trip without rounding (`9007199254740993`, `9007199254740993.0`, `1e-400`)
and `many` `group` elements whose sub-fields are all empty are reported as `type-mismatch` rather than
silently changing or disappearing.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Record/empty-many-group.yaml:3:5 type-mismatch `items` has an empty element: remove it
error adm_instances/Record/float-rounded.yaml:1:4 type-mismatch `n` cannot hold `9007199254740993.0` without rounding: store high-precision values as text
error adm_instances/Record/int-over.yaml:1:4 type-mismatch `n` holds integers up to 2^53 (9007199254740992) exactly, not `9007199254740993`
error adm_instances/Record/underflow.yaml:1:4 type-mismatch `n` cannot hold `1e-400` without rounding: store high-precision values as text
→ 4 errors, 0 warnings

```
