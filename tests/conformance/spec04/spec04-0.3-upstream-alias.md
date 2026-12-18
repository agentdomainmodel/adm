# spec04 0.3 · spec03 0: one rule for upstream aliases in every command

An alias that is not registered is an argument error (exit 2) in `model`, `ir`, `run` and `read` alike.
`home` has declaration errors: its declarations still show (`adm model home.Note`), its instances do not
(`adm read home.Note/a` is unavailable).

`````console
$ adm model zz.Thing
? 2
error invalid-argument no upstream `zz` in this model · adm brief

$ adm ir --instance-schema zz.Thing
? 2
error invalid-argument no upstream `zz` in this model · adm brief

$ adm run zz.Thing.get
? 2
error invalid-argument no upstream `zz` in this model · adm brief

$ adm read zz.Thing/a
? 2
error invalid-argument no upstream `zz` in this model · adm brief

$ adm model home.Note
→ model root [CWD] (found from cwd)
# home.Note (메모) · Aggregate root from upstream home
→ declared at home/.adm/model.adm:5-10
→ not used in this model: add "use home.Note" to use it

## Declaration (upstream home)
home/.adm/model.adm:5-10
```adm
entity Note (메모) {
  summary 메모 하나
  identity 메모 하나
  repository yaml
  use NoSuchPolicy
}
```

## References (other Aggregates)
outgoing
→ none
incoming
→ none

## Repository
yaml · path omitted → home/adm_instances/Note/<id>.yaml

## Instance Template
```yaml
```

$ adm read home.Note/a
? 2
error upstream-unavailable upstream `home` has declaration errors: run adm check

`````
