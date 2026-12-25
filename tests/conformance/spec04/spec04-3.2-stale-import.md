# spec04 3.2: leftover `.adm/import-*` warns on `check` and blocks `import`

An interrupted `adm import` leaves `.adm/import-<pid>/` behind. `adm check` reports it as a warning
(exit 0), and `adm import` refuses to run until it is inspected and removed.

```console
$ adm check
→ model root [CWD] (found from cwd)
warning .adm/import-99999:1 stale-import `.adm/import-99999/` remains from an interrupted import: inspect it and remove it before importing again
→ 0 errors, 1 warning

$ adm import Note input/a.jsonl
? 2
error stale-import interrupted import left .adm/import-99999 behind: inspect and remove it before running adm import

```
