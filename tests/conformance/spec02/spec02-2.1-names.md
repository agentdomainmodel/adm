# spec02 2.1: instance names

Names are lowercase kebab-case: the file name for `yaml`·`markdown`, the `"id"` of each `jsonl` line (unique in the file).

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Obs.jsonl:2:2 id-invalid `O-2` is not a valid instance name: use lowercase letters, digits and `-` between them
error adm_instances/Obs.jsonl:3:1 id-duplicate id `o-1` is already used on line 1
error adm_instances/Obs.jsonl:4:1 id-invalid the line has no "id"
error adm_instances/Obs.jsonl:5:7 id-invalid "id" is a JSON string
error adm_instances/Trip/Osaka.yaml:1:1 id-invalid `Osaka` is not a valid instance name: use lowercase letters, digits and `-` between them
error adm_instances/Trip/osaka_2026.yaml:1:1 id-invalid `osaka_2026` is not a valid instance name: use lowercase letters, digits and `-` between them
→ 6 errors, 0 warnings

`````
