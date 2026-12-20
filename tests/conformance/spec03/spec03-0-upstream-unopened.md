# spec03 0 · spec04 1.3 (D117): an upstream that cannot be opened is isolated

`upstream gone missing/home` has no model root. `adm check` reports it at the `upstream` line as
`upstream-invalid` but does not count it as a local declaration error: the instance checks still run, and
`search`, `read` and `brief` of the own Entities are not stopped. What an element takes from it is named as not shown (`adm model`, `adm impact`),
and a Specification that may be in it is not reported as missing.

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
- `use gone.Person`
  → from upstream gone · upstream gone cannot be read: no model root at [CWD]/missing/home: .adm/model.adm is missing

## Upstream
### `upstream gone missing/home`
→ upstream cannot be read: no model root at [CWD]/missing/home: .adm/model.adm is missing · its model policies are not shown here

$ adm model Trip
→ model root [CWD] (found from cwd)
# Trip (여행) · Aggregate root
→ declared at .adm/model.adm:6-13
→ upstream gone cannot be read: no model root at [CWD]/missing/home: .adm/model.adm is missing · what comes from it is not shown

## Declaration
```adm
entity Trip (여행) {
  summary 여행 하나
  identity 여행 하나
  repository yaml
  name (이름) text required
  guide (안내인) ref gone.Person
  use gone.Careful
}
```

## References (other Aggregates)
outgoing
- guide → gone.Person
incoming
→ none

## Repository
yaml · path omitted → adm_instances/Trip/<id>.yaml · 2 instances

## Instance Template
```yaml
name: |-  # required
  <text>
guide: gone.Person/<id>
```

$ adm impact gone.Person
→ model root [CWD] (found from cwd)
# impact of gone.Person · upstream element
→ models that use this one as upstream are not known to adm
→ upstream gone cannot be read: no model root at [CWD]/missing/home: .adm/model.adm is missing · what comes from it is not shown

## Declarations
- .adm/model.adm:11 `guide (안내인) ref gone.Person`
- .adm/model.adm:15 `use gone.Person`

## Text mentions (candidates)
→ none

$ adm search --spec gone.Person.Nope
? 2
error upstream-unavailable no Specification `gone.Person.Nope` found; not searched: gone.Person: upstream `gone` cannot be read: no model root at [CWD]/missing/home: .adm/model.adm is missing

`````
