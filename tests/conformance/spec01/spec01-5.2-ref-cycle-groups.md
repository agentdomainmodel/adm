# spec01 5.2 (D120): one ref-cycle per group of Entities that reach each other

`A → B → C → A` and `A → B → A` lie in one group (strongly connected component) and are reported once;
`D ↔ E` is another group; `E`'s self reference and `F → A` (into a group, not back) are no cycle.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:17:15 ref-cycle references form a cycle: A → B → A
error .adm/model.adm:38:15 ref-cycle references form a cycle: D → E → D
→ instance checks skipped: declaration errors
→ 2 errors, 0 warnings

`````
