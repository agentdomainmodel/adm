# spec01 8.1 · spec02 3 (D117): a leading byte order mark is read past

`.adm/model.adm`, a `yaml` card, a `markdown` card and a `jsonl` file all start with a BOM and read as
if it were not there.

`````console
$ adm check
→ model root [CWD] (found from cwd)
→ 0 errors, 0 warnings

$ adm read Doc/a
→ model root [CWD] (found from cwd)
# Doc/a · Doc (문서)
→ adm_instances/Doc/a.md · modified [..] · depth 0 of 0
```markdown
---
title: 문서
---
## text
본문
```

`````
