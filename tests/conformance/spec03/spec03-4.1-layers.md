# spec03 4.1: three layers in order

Layer 1 (declarations), then layer 2 (closed places), then layer 3 (instances).

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Extra:1 undeclared-entry adm_instances/ holds only declared Entity places: this folder is not one (move it outside adm_instances/)
error adm_instances/Trip/a.yaml:1:1 ref-missing `next` points at Trip/nowhere, which does not exist
error adm_instances/Trip/a.yaml:1:1 required-missing required field `name` of Trip has no value
→ 3 errors, 0 warnings

`````
