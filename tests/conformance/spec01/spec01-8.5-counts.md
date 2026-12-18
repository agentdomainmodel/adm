# spec01 8.5: how many of each slot

Missing and repeated slots are check errors (layer 1), not syntax errors; root-only items inside a boundary are errors (5.1).

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:3:11 slot-duplicate the model block has more than one `summary`
error .adm/model.adm:6:8 slot-missing entity `Order` needs `identity`
error .adm/model.adm:9:3 slot-missing group field `items` needs a block with one or more sub-fields
error .adm/model.adm:11:3 slot-missing choice field `status` needs a block with one or more options
error .adm/model.adm:12:3 slot-duplicate field `tags` has `many` more than once
error .adm/model.adm:14:17 slot-duplicate field `tags` has more than one `description`
error .adm/model.adm:16:10 slot-missing policy `Careful` needs `rule`
error .adm/model.adm:22:14 slot-duplicate spec `Big` has more than one `criteria`
error .adm/model.adm:24:10 slot-missing method `ship` needs `description`, `run` or `skill`
error .adm/model.adm:29:16 root-only-item `repository` belongs to the Aggregate root: entity `Line` is inside a boundary
error .adm/model.adm:30:15 root-only-item `invariant` belongs to the Aggregate root: entity `Line` is inside a boundary
error .adm/model.adm:37:14 slot-missing `repository external` of `Mail` needs `id`
error .adm/model.adm:37:14 slot-missing `repository external` of `Mail` needs `op get`
error .adm/model.adm:38:8 slot-missing op `list` needs `description`, `run` or `skill`
→ instance checks skipped: declaration errors
→ 14 errors, 0 warnings

```
