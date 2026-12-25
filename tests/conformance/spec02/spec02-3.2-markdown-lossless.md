# spec02 3.2: markdown headings with inline markup and leading link definitions are errors

Inline formatting inside `##` headings (`## **a** 단, 환불 불가`, `## **a**`) and link reference
definitions before the first `##` section are reported as `markdown-structure` instead of being dropped.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Note/formatted-heading.md:3:1 markdown-structure `## **a** 단, 환불 불가` is not a body section of Note (body: a, note)
error adm_instances/Note/formatted-heading.md:5:1 markdown-structure `## **a**` is not a body section of Note (body: a, note)
error adm_instances/Note/leading-link-def.md:3:1 markdown-structure text outside any ## section
→ 3 errors, 0 warnings

```
