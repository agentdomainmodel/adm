# spec01 2: `id` is reserved only for Entity direct fields and child Entity names

`id` is forbidden as a direct field of root or child Entities and as a child Entity name (preventing
`adm export` from clobbering the instance `id`), while `group` and `choice` sub-fields may be named `id`.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:26:10 reserved-key `id` is reserved for the instance name: choose another entity name
error .adm/model.adm:35:5 reserved-key `id` is reserved for the instance name: choose another field key
→ instance checks skipped: declaration errors
→ 2 errors, 0 warnings

```
