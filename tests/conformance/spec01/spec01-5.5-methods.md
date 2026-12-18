# spec01 5.5: methods and services; Skill packages

A Skill path is model-root relative; `SKILL.md` must exist with `name` (= folder) and `description`.
Long method descriptions and text starting with `"` or `:` are warnings (8.5).

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
warning .adm/model.adm:7:12 text-leading-quote `identity` text starts with `:`: text needs no quotes or colons
warning .adm/model.adm:10:17 text-leading-quote `description` text starts with `"`: text needs no quotes or colons
error .adm/model.adm:16:11 skill-invalid SKILL.md name `give-back` differs from its folder `refund`
error .adm/model.adm:19:11 skill-invalid .adm/skills/order/nofm/SKILL.md frontmatter needs `description`
error .adm/model.adm:22:11 skill-invalid .adm/skills/order/missing/SKILL.md does not exist
error .adm/model.adm:25:11 skill-invalid skill path `../outside`: the path leaves the model root
error .adm/model.adm:29:9 slot-conflict method `clash` has `skill`: remove `run`
error .adm/model.adm:30:17 slot-conflict method `clash` has `skill`: remove `description` (SKILL.md holds it)
warning .adm/model.adm:33:5 activity-description-long method description is 11 lines: move it into a Skill package
→ instance checks skipped: declaration errors
→ 6 errors, 3 warnings

```
