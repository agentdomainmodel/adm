# spec03 0: no false cache

With a local declaration error, index and instance commands stop (exit 2) instead of answering from a model that does not hold;
`adm check` reports the error (exit 1).

`````console
$ adm search --pattern 오사카
? 2
error declaration-errors 1 declaration error in .adm/model.adm: run adm check

$ adm read Trip/osaka
? 2
error declaration-errors 1 declaration error in .adm/model.adm: run adm check

$ adm search --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "declaration-errors",
    "message": "1 declaration error in .adm/model.adm: run adm check"
  }
}

$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:10:7 policy-unknown no top-level policy `NoSuchPolicy` in this model
→ instance checks skipped: declaration errors
→ 1 error, 0 warnings

`````
