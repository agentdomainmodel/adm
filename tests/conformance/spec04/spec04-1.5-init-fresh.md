# spec04 1.5: adm init in a fresh folder leaves an empty declaration file

`adm init` creates only an empty `.adm/model.adm` (never `AGENTS.md`), so the folder is a model
root from the first session on. It makes up no `model` header: an empty declaration file is the
state before the first model is designed. The brief and the check run without errors and point at
the modeling guide; a command that reads the model says nothing is declared yet.

```console
$ adm init
→ initialized [CWD] · created .adm/model.adm (empty: nothing declared yet)

Next: run adm guide modeling with your agent to design the first model.

$ adm init --json
{
  "root": "[CWD]",
  "declared_in": ".adm/model.adm",
  "status": "undeclared"
}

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
