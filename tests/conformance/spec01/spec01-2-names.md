# spec01 2·5.2: unique names and the reserved key

Root Entities and model-level Policies share one scope; file-medium root Entities are also unique ignoring case;
names inside an Entity block share one scope; `id` is reserved.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:10:8 name-duplicate `Order` is already declared as a Policy in this model
error .adm/model.adm:14:3 reserved-key `id` is reserved for the instance name: choose another field key
error .adm/model.adm:17:5 name-duplicate option `open` is declared twice in field `status`
error .adm/model.adm:21:5 name-duplicate field `to` is declared twice in `ship`
error .adm/model.adm:23:8 name-duplicate `status` is already a field in entity `Order`
error .adm/model.adm:28:8 name-duplicate `order` differs from Entity `Order` only in case: their files would collide
→ instance checks skipped: declaration errors
→ 6 errors, 0 warnings

```
