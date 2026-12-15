# spec01 5.6 and spec02 1.2: repository places, body, ops

`path` stays inside the model root and outside `.adm/`; places of different Entities must not overlap (ignoring case);
`jsonl` names a `.jsonl` file; `body` lists single root text fields; external stores need `id` and `op get`;
a `run` command's program must exist.

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:10:30 body-invalid body field `tags` must be a single text field (not many)
error .adm/model.adm:10:35 body-invalid body field `count` must be a single text field (not many)
error .adm/model.adm:10:41 body-invalid body names `missing`, which is not a root field of `Decision`
error .adm/model.adm:10:49 body-invalid `background` is listed twice in body
error .adm/model.adm:22:10 path-invalid a jsonl path names a file ending in .jsonl
error .adm/model.adm:31:27 run-command-missing command `python3-does-not-exist` is not found
error .adm/model.adm:32:21 run-command-missing command `.adm/scripts/missing.sh` is not found
error .adm/model.adm:39 path-overlap instance places of `Log` and `LogEntry` overlap: give each Entity its own place
error .adm/model.adm:48:10 path-invalid an absolute path is not allowed: write a path relative to the model root
error .adm/model.adm:56:10 path-invalid the path leaves the model root
error .adm/model.adm:64:10 path-invalid an instance place cannot be inside .adm/
error .adm/model.adm:71 path-overlap instance places of `Decision` and `Docs` overlap: give each Entity its own place
error .adm/model.adm:91:14 slot-missing `repository external` of `Thread` needs `op get`
→ instance checks skipped: declaration errors
→ 13 errors, 0 warnings

```
