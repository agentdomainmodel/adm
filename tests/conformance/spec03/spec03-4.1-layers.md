# spec03 4.1: three layers in order; upstream declaration errors are isolated

Layer 1 (declarations, including the upstream's own errors), then layer 2 (closed places), then layer 3
(instances). An upstream with declaration errors fails only the references into it.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error bad/.adm/model.adm:5:8 slot-missing entity `Thing` needs `identity`
error adm_instances/Extra:1 undeclared-entry adm_instances/ holds only declared Entity places: this folder is not one (move it outside adm_instances/)
error adm_instances/Trip/a.yaml:1:1 required-missing required field `name` of Trip has no value
error adm_instances/Trip/a.yaml:1:1 upstream-unavailable `thing` → bad.Thing/x cannot be checked: upstream `bad` has declaration errors: run adm check
error adm_instances/Trip/a.yaml:2:1 ref-missing `next` points at Trip/nowhere, which does not exist
→ 5 errors, 0 warnings

`````
