# spec04 1.5: adm init keeps the adm block in AGENTS.md

A file without the block gets it at the top, and the text below stays as it was. Running it again
changes nothing. A brief whose folder holds the current block says nothing about it.

```console
$ adm init
→ added the adm block r1 at the top of ./AGENTS.md

Next: start your coding agent in this folder. AGENTS.md has it run adm brief --with-rules at session start.

$ adm init
→ ./AGENTS.md already has the adm block r1

Next: start your coding agent in this folder. AGENTS.md has it run adm brief --with-rules at session start.

$ adm brief --with-rules
# Working with `adm` (Agent Domain Model)
...
# model notes (노트)
안내 블록 시험용 모델.
→ root [CWD] (found from cwd) · declared in .adm/model.adm

## Map

→ the working rules above hold for this whole session · to see the map again, run adm brief

```
