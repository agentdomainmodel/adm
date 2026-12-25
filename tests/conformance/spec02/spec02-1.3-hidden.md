# spec02 1.3 (D118): hidden entries and symbolic links in closed places are errors

Only OS and git meta files (`.DS_Store`, `._*`, `.gitkeep`) are ignored. `.secret.yaml`, `.yaml` and
`.hidden/` are undeclared entries, and so are symbolic links: adm does not follow links in closed places,
so `link.yaml` and the linked `Log.jsonl` are never read as instances.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Log.jsonl:1 undeclared-entry `Log.jsonl` is a symbolic link: adm does not follow links in closed places
error adm_instances/Note/.hidden:1 undeclared-entry `.hidden` is a hidden name (only OS and git meta files are ignored)
error adm_instances/Note/.secret.yaml:1 undeclared-entry `.secret.yaml` is a hidden name (only OS and git meta files are ignored)
error adm_instances/Note/.yaml:1 undeclared-entry `.yaml` is a hidden name (only OS and git meta files are ignored)
error adm_instances/Note/link.yaml:1 undeclared-entry `link.yaml` is a symbolic link: adm does not follow links in closed places
→ 5 errors, 0 warnings

$ adm search --count
→ model root [CWD] (found from cwd)
→ 1 match
→ 2 unreadable places skipped · run adm check

`````
