# spec01 5.5: methods and services; Skill packages

A Skill path is model-root relative; `SKILL.md` must exist with `name` (= folder) and `description`.
Long method descriptions and text starting with `"` or `:` are warnings (8.5).

```console
$ adm check
? 1
→ model root [CWD] (found from cwd)
warning .adm/model.adm:7:12 text-leading-quote `identity` text starts with `:`: text needs no quotes or colons
warning .adm/model.adm:10:17 text-leading-quote `description` text starts with `"`: text needs no quotes or colons
error .adm/model.adm:13:28 skill-invalid SKILL.md name `give-back` differs from its folder `refund`
error .adm/model.adm:14:27 skill-invalid .adm/skills/order/nofm/SKILL.md frontmatter needs `description`
error .adm/model.adm:15:26 skill-invalid .adm/skills/order/missing/SKILL.md does not exist
error .adm/model.adm:16:28 skill-invalid skill path `../outside`: the path leaves the model root
warning .adm/model.adm:18:5 method-description-long method description is 11 lines: move it into a Skill package
→ instance checks skipped: declaration errors
→ 4 errors, 3 warnings

```
