# spec04 1.5: adm init in a fresh folder leaves an empty declaration file

`adm init` writes AGENTS.md and an empty `.adm/model.adm`, so the folder is a model root from the first
session on. It makes up no `model` header: an empty declaration file is the state before the first
model is designed. The brief and the check run without errors and point at the modeling guide; a
command that reads the model says nothing is declared yet.

```console
$ adm init
→ created ./AGENTS.md with the adm block r1
→ created .adm/model.adm, empty: the model is designed with the user, so nothing is declared yet

Next: start your coding agent in this folder and ask it:
  Run adm guide modeling, then design the first adm model of this folder with me.

$ adm brief
→ root [CWD] (found from cwd) · declared in .adm/model.adm
→ no model declared yet · design the first one with the user: adm guide modeling

$ adm check
→ model root [CWD] (found from cwd)
→ no model declared yet · design the first one with the user: adm guide modeling
→ 0 errors, 0 warnings

$ adm read Note/one
? 2
error no-model-declared no model declared yet in .adm/model.adm · design the first one with the user: adm guide modeling

```
