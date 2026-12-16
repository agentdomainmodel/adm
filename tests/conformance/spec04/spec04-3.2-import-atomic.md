# spec04 3.2 (D117): import writes all or nothing, and an I/O error names its path

`E/zz-b.yaml` is a folder: it exists on disk, so nothing is imported (and `zz-a` is not written). `F`'s
place is a file, so its folder cannot be made: the error names the path and nothing is written. An I/O error is exit 2
whether it happens reading or writing (spec04 0.3).

`````console
$ adm import E input/e.jsonl
? 1
→ model root [CWD] (found from cwd)
input/e.jsonl:2 id-exists E/zz-b already exists: import does not overwrite
→ 1 error: nothing imported

$ adm read E/zz-a
? 1
→ model root [CWD] (found from cwd)
→ not found: E/zz-a · adm search E

$ adm import F input/f.jsonl
? 2
error io-error adm_instances/F: File exists (os error 17)

$ adm export E --out missing/dir/e.jsonl
? 2
error io-error missing/dir/e.jsonl: No such file or directory (os error 2)

`````
