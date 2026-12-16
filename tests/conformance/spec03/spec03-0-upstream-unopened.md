# spec03 0 · spec04 1.3 (D117): an upstream that cannot be opened is isolated

`upstream gone missing/home` has no model root. `adm check` reports it at the `upstream` line as
`upstream-invalid` but does not count it as a local declaration error: the instance checks still run, and
`search`, `read` and `brief` of the own Entities are not stopped.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:3:17 upstream-invalid no model root at [CWD]/missing/home: .adm/model.adm is missing
error adm_instances/Trip/broken.yaml:1:1 required-missing required field `name` of Trip has no value
error adm_instances/Trip/broken.yaml:1:1 undeclared-key `note` is not a field or an Entity of Trip
→ 3 errors, 0 warnings

$ adm search Trip --sort id
→ model root [CWD] (found from cwd)
→ 2 matches
Trip/broken · adm_instances/Trip/broken.yaml
Trip/osaka · adm_instances/Trip/osaka.yaml

$ adm read Trip/osaka
→ model root [CWD] (found from cwd)
# Trip/osaka · Trip (여행)
→ adm_instances/Trip/osaka.yaml · modified [..] · depth 0 of 0
```yaml
name: 오사카
```

$ adm search --count
→ model root [CWD] (found from cwd)
→ 2 matches

$ adm brief
# model trips (여행)
여행을 다룬다.
→ root [CWD] (found from cwd) · declared in .adm/model.adm

## Map
- `entity Trip (여행)` 여행 하나
  → yaml · adm_instances/Trip/ · 2 instances

## Upstream
### `upstream gone missing/home`
→ upstream cannot be read: no model root at [CWD]/missing/home: .adm/model.adm is missing · its model policies are not shown here

`````
