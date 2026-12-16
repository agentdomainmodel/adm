# spec04 0.3 (D114): input safety limits

Nesting deeper than 128 levels and YAML aliases that would unfold past 100,000 nodes are parse errors of
their file or line (and an `op get` output nested too deep breaks its promise), not a stack overflow, a crash or minutes of work.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Card/bomb.yaml:5:45 parse-error YAML: aliases unfold into more than 100000 nodes (input safety limit)
error adm_instances/Card/deep.yaml:1:131 parse-error YAML: nested deeper than 128 levels (input safety limit)
error adm_instances/Line.jsonl:2:145 parse-error JSON: nested deeper than 128 levels (input safety limit)
→ 3 errors, 0 warnings

$ adm import Line input/deep.jsonl --dry-run
? 1
→ model root [CWD] (found from cwd)
adm_instances/Line.jsonl:2 parse-error JSON: nested deeper than 128 levels (input safety limit)
input/deep.jsonl:1 parse-error JSON: nested deeper than 128 levels (input safety limit)
→ 2 errors: nothing imported

$ adm read Remote/x
? 1
error run-failed op get output is not JSON: nested deeper than 128 levels (input safety limit)

`````
