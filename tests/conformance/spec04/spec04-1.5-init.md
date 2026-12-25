# spec04 1.5: adm init leaves existing declarations and AGENTS.md untouched

In a folder that already has `.adm/model.adm` and `AGENTS.md`, `adm init` touches neither file and
reports `declared`. `adm brief` prints the model map without any `AGENTS.md` notice, and
`--with-rules` is no longer accepted.

```console
$ adm init
→ [CWD] already has .adm/model.adm (model declared; left untouched)

$ adm init --json
{
  "root": "[CWD]",
  "declared_in": ".adm/model.adm",
  "status": "declared"
}

$ adm brief
# model notes (노트)
안내 블록 시험용 모델.
→ root [CWD] (found from cwd) · declared in .adm/model.adm

## Map

## Awareness
→ none · list other models' targets in .admaware

$ adm brief --with-rules --json
? 2
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "invalid-argument",
    "message": "unexpected argument '--with-rules' found"
  }
}

```
