# spec02 3.1: a parse error inside a plain value says why and to write a `|-` block

Text written plain breaks on `: `, on a YAML indicator at its start, or on text after a closing quote. When the
error falls inside the value of a `<key>: <value>` line, the `parse-error` message ends with the cause and asks
for a `|-` block, which takes every character as written. The frontmatter of a markdown file gets the same hint.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Card/frontmatter.md:2:10 parse-error YAML: mapping values are not allowed in this context · a plain value cannot hold `: `: write `title` as a `|-` block
error adm_instances/Note/backtick.yaml:1:8 parse-error YAML: unexpected character: ``' · a plain value cannot start with `` ` ``: write `claim` as a `|-` block
error adm_instances/Note/colon.yaml:1:10 parse-error YAML: mapping values are not allowed in this context · a plain value cannot hold `: `: write `claim` as a `|-` block
error adm_instances/Note/quote.yaml:1:13 parse-error YAML: invalid trailing content after double-quoted scalar · the value goes on after its closing `"`: write `claim` as a `|-` block
→ 4 errors, 0 warnings

$ adm read Note/block --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Note/block",
  "entity": "Note",
  "title": "메모",
  "medium": "yaml",
  "source": {
    "file": "adm_instances/Note/block.yaml"
  },
  "modified": "[..]",
  "depth": {
    "shown": 0,
    "max": 0
  },
  "data": {
    "claim": "원인: 설정 파일이 없다. `adm check`가 잡고 #1 이슈로 남긴다."
  },
  "collapsed": {},
  "truncated": []
}

`````
