# spec01 5.3: applying shared policies with use

A top-level policy is applied with `use`; model-wide policies already apply everywhere; an unused top-level policy is an error.
The JSON form carries the same diagnostics (`spec/04` 2.5).

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:16:8 policy-unused top-level policy `Unused` is not used by any Entity: add `use Unused` inside the Entities it applies to
error .adm/model.adm:27:7 policy-unknown `ConfirmBeforePay` is a model-wide Policy and already applies everywhere: only top-level policies are used
error .adm/model.adm:28:7 policy-unknown no top-level policy `NoSuchPolicy` in this model
→ instance checks skipped: declaration errors
→ 3 errors, 0 warnings

$ adm check --json
? 1
{
  "root": "[CWD]",
  "anchor": "cwd",
  "diagnostics": [
    {
      "severity": "error",
      "code": "policy-unused",
      "file": ".adm/model.adm",
      "line": 16,
      "column": 8,
      "message": "top-level policy `Unused` is not used by any Entity: add `use Unused` inside the Entities it applies to"
    },
    {
      "severity": "error",
      "code": "policy-unknown",
      "file": ".adm/model.adm",
      "line": 27,
      "column": 7,
      "message": "`ConfirmBeforePay` is a model-wide Policy and already applies everywhere: only top-level policies are used"
    },
    {
      "severity": "error",
      "code": "policy-unknown",
      "file": ".adm/model.adm",
      "line": 28,
      "column": 7,
      "message": "no top-level policy `NoSuchPolicy` in this model"
    }
  ],
  "errors": 3,
  "warnings": 0,
  "notes": [
    {
      "kind": "instance_checks_skipped"
    }
  ]
}

```
