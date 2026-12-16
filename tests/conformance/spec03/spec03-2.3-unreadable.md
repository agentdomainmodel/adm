# spec03 2.3 · spec04 3.2 (D117): what cannot be read is a diagnostic, not "nothing"

`J.jsonl` has a line that is not UTF-8 (`\xff`), `Y/b.yaml` does not parse and `Y/c.yaml` is not UTF-8. The other lines and files
stay readable; the bad line is a parse error of its own; export stops; import judges existing ids on disk
and writes nothing into a `jsonl` file it cannot read whole. `adm read` of a file that does not parse
says so (exit 1); an instance with values the canonical form cannot hold says how many problems it has.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/J.jsonl:2:20 parse-error the line is not UTF-8
error adm_instances/J.jsonl:4:15 parse-error JSON: unexpected end of the line
error adm_instances/Y/b.yaml:2:1 parse-error YAML: while parsing a flow sequence, expected ',' or ']'
error adm_instances/Y/c.yaml:1:7 parse-error the file is not UTF-8
error adm_instances/Y/d.yaml:2:1 undeclared-key `zz` is not a field or an Entity of Y
→ 5 errors, 0 warnings

$ adm read J/a
→ model root [CWD] (found from cwd)
# J/a · J (줄)
→ adm_instances/J.jsonl:1 · depth 0 of 0
```jsonc
{
  "t": "first"
}
```

$ adm read J/c
→ model root [CWD] (found from cwd)
# J/c · J (줄)
→ adm_instances/J.jsonl:3 · depth 0 of 0
```jsonc
{
  "t": "third"
}
```

$ adm search J --count
→ model root [CWD] (found from cwd)
→ 2 matches
→ 2 not indexed (parse errors) · run adm check

$ adm export J
? 1
error export-blocked J has 2 format errors, which would be lost in export (first: error adm_instances/J.jsonl:2:20 parse-error the line is not UTF-8) · run adm check

$ adm import J input/new.jsonl
? 1
→ model root [CWD] (found from cwd)
adm_instances/J.jsonl:2 parse-error the line is not UTF-8
adm_instances/J.jsonl:4 parse-error JSON: unexpected end of the line
→ 2 errors: nothing imported

$ adm read J/c
→ model root [CWD] (found from cwd)
# J/c · J (줄)
→ adm_instances/J.jsonl:3 · depth 0 of 0
```jsonc
{
  "t": "third"
}
```

$ adm import Y input/y.jsonl
? 1
→ model root [CWD] (found from cwd)
input/y.jsonl:1 id-exists Y/b already exists: import does not overwrite
input/y.jsonl:2 id-exists Y/c already exists: import does not overwrite
→ 2 errors: nothing imported

$ adm read Y/b
? 1
→ model root [CWD] (found from cwd)
→ parse error adm_instances/Y/b.yaml:2:1 YAML: while parsing a flow sequence, expected ',' or ']' · fix the file first

$ adm read Y/c
? 1
→ model root [CWD] (found from cwd)
→ parse error adm_instances/Y/c.yaml:1:7 the file is not UTF-8 · fix the file first

$ adm read Y/d
→ model root [CWD] (found from cwd)
# Y/d · Y (카드)
→ adm_instances/Y/d.yaml · modified [..] · depth 0 of 0
→ 1 problem in this instance · adm check Y/d
```yaml
t: ok
```

`````
