# spec02 3.1 (D119): a required group whose sub-fields are all empty has no value

`info: {x: "", y: ~}` normalizes to nothing, so the required `info` is missing, as the canonical form
(and an export → import round trip) says; import reports it as `required-missing`, not as a medium problem. A choice option with empty sub-fields is still a picked option.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Form/blank.yaml:4:1 required-missing required field `info` of Form has no value
→ 1 error, 0 warnings

$ adm read Form/blank --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Form/blank",
  "entity": "Form",
  "title": "양식",
  "medium": "yaml",
  "source": {
    "file": "adm_instances/Form/blank.yaml"
  },
  "modified": "[..]",
  "depth": {
    "shown": 0,
    "max": 0
  },
  "data": {
    "pay": "card"
  },
  "collapsed": {},
  "truncated": [],
  "problems": 1
}

$ adm import Form input/blank.jsonl
? 1
→ model root [CWD] (found from cwd)
input/blank.jsonl:1 required-missing required field `info` of Form has no value
→ 1 error: nothing imported

`````
