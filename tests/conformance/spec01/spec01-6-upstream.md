# spec01 6: upstream models

`upstream` registers a model by alias; `use` brings in Entities and Services only; a Service takes no block;
a use block only adds; `ref` reaches used upstream Entities only. An upstream's own declaration errors are
reported with its file and stay isolated.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:6:17 upstream-invalid no model root at [CWD]/nowhere: .adm/model.adm is missing
error .adm/model.adm:7:12 name-duplicate upstream alias `home` is declared twice
error .adm/model.adm:14:8 use-block-invalid `Unread` is already declared in upstream home.Email: a use block only adds
error .adm/model.adm:18:7 policy-unknown `home.NoPlainSecret` is a model-wide Policy of upstream `home` and already applies here: only top-level policies are used
error .adm/model.adm:21:5 use-block-invalid `use home.backup` names a Service: a Service takes no block
error .adm/model.adm:27:5 use-target-unknown `Phone` is inside an Aggregate of upstream `home`: use its root
error .adm/model.adm:28:5 use-target-unknown `home.NoPlainSecret` is a Policy: apply it with `use home.NoPlainSecret` inside an Entity
error .adm/model.adm:29:5 use-target-unknown upstream `home` has no Entity or Service `Nothing`
error .adm/model.adm:30:5 use-target-unknown top-level `use` takes an upstream element `<alias>.Local`; apply a Policy with `use` inside an Entity
error .adm/model.adm:38:19 ref-target-not-used `home.Contact` is not used in this model: add "use home.Contact" at the top level
error .adm/model.adm:39:20 ref-target-unknown no upstream `zz`: register it with `upstream zz <location>`
error bad/.adm/model.adm:5:8 slot-missing entity `Thing` needs `identity`
error syn/.adm/model.adm:3:3 syntax-error unexpected `colour` in a model block: expected summary, upstream or policy
→ instance checks skipped: declaration errors
→ 13 errors, 0 warnings

```
