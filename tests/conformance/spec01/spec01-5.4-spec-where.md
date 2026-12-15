# spec01 5.4: spec where paths, operators and values

Paths, operators and values are checked against the declaration like `adm search --where` (`spec/04` 2.3).

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:41:7 where-invalid `weather` is not a field or an Entity of Day
error .adm/model.adm:42:7 where-invalid `name` is text: use = or != (pattern for partial matches)
error .adm/model.adm:43:7 where-invalid `많이` is not a number
error .adm/model.adm:44:7 where-invalid `5월 3일` is not an ISO 8601 date
error .adm/model.adm:45:7 where-invalid `cash` is not an option of `payment`
error .adm/model.adm:46:7 where-invalid `travelers` is a group: use exists or absent, or a path to a sub-field
error .adm/model.adm:47:7 where-invalid `Day` is an Entity: use exists or absent
error .adm/model.adm:48:7 where-invalid `payment.card` ends at an option: write `<choice> = <option>`
→ instance checks skipped: declaration errors
→ 8 errors, 0 warnings

```
