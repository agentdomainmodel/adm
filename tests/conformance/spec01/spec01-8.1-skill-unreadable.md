# spec01 5.5 · 8.1 (D117): a SKILL.md that cannot be read says why, not "does not exist"

`bad/SKILL.md` is a folder and `latin/SKILL.md` is not UTF-8.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error .adm/model.adm:5:27 skill-invalid .adm/skills/bad/SKILL.md cannot be read: Is a directory (os error 21)
error .adm/model.adm:7:29 skill-invalid .adm/skills/latin/SKILL.md:3:17: the file is not UTF-8
→ instance checks skipped: declaration errors
→ 2 errors, 0 warnings

`````
