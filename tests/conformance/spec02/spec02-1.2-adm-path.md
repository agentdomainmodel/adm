# spec02 1.2 (D118): `.adm/` is judged by path segment, ignoring case

`.Adm/a` and `.ADM/d.jsonl` are inside `.adm/` (on a case-insensitive file system they are), while
`.admin/b` is not: it is an ordinary place, and its overlap with `.admin/b/c` is found.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:9:10 path-invalid an instance place cannot be inside .adm/
error .adm/model.adm:24 path-overlap instance places of `B` and `C` overlap: give each Entity its own place
error .adm/model.adm:33:10 path-invalid an instance place cannot be inside .adm/
→ instance checks skipped: declaration errors
→ 3 errors, 0 warnings

`````
