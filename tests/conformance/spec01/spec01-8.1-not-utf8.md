# spec01 8.1 (D117): a model file that is not UTF-8 is a declaration error, not an I/O error

`adm check` reports it as a result (exit 1); other commands cannot run on it (exit 2).

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:2:14 syntax-error the file is not UTF-8
→ instance checks skipped: declaration errors
→ 1 error, 0 warnings

$ adm brief
? 2
→ root [CWD] (found from cwd) · declared in .adm/model.adm
→ syntax error .adm/model.adm:2:14 the file is not UTF-8 · fix the declaration first

`````
