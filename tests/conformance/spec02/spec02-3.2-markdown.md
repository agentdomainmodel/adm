# spec02 3.2: markdown instances

Frontmatter holds the non-body fields; each `body` field is a `## <key>` section whose text keeps `###`, lists and
code blocks (a `##` inside a code block is text); H1, orphan text, undeclared or repeated sections and body fields in
the frontmatter are errors; a section that is empty after trimming blank lines is no value.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Decision/empty-section.md:5:1 required-missing required field `decision` of Decision has no value
error adm_instances/Decision/messy.md:1:1 required-missing required field `decision` of Decision has no value
error adm_instances/Decision/messy.md:4:1 markdown-structure `decision` is a body field: write it as a `## decision` section, not in the frontmatter
error adm_instances/Decision/messy.md:6:1 markdown-structure text outside any ## section
error adm_instances/Decision/messy.md:7:1 markdown-structure a markdown instance has no H1: start body sections with ##
error adm_instances/Decision/messy.md:10:1 markdown-structure `## background` appears twice
error adm_instances/Decision/messy.md:12:1 markdown-structure `## notes` is not a body section of Decision (body: background, decision)
error adm_instances/Decision/no-front.md:1:1 required-missing required field `status` of Decision has no value
error adm_instances/Decision/no-front.md:1:1 required-missing required field `title` of Decision has no value
→ 9 errors, 0 warnings

$ adm read Decision/use-adm
→ model root [CWD] (found from cwd)
# Decision/use-adm · Decision (결정)
→ adm_instances/Decision/use-adm.md · modified [..] · depth 0 of 0
````markdown
---
title: adm을 쓴다
status: accepted
---
## background
모델을 파일로 둔다.

```text
## 코드 블록 안의 제목은 제목이 아니다
```

### 하위 제목은 글의 일부다
- 목록도 글이다

## decision
쓴다.
````

$ adm read Decision/use-adm --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Decision/use-adm",
  "entity": "Decision",
  "title": "결정",
  "medium": "markdown",
  "source": {
    "file": "adm_instances/Decision/use-adm.md"
  },
  "modified": "[..]",
  "depth": {
    "shown": 0,
    "max": 0
  },
  "data": {
    "title": "adm을 쓴다",
    "status": "accepted",
    "background": "모델을 파일로 둔다./n/n```text/n## 코드 블록 안의 제목은 제목이 아니다/n```/n/n### 하위 제목은 글의 일부다/n- 목록도 글이다",
    "decision": "쓴다."
  },
  "collapsed": {},
  "truncated": []
}

`````
