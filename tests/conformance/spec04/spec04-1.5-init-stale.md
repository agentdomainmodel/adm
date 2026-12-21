# spec04 1.5: an older adm block is named in the brief and replaced where it stands

The brief names a block written at an older revision. `adm init` replaces the block in its place and
leaves the text around it alone.

```console
$ adm brief
# model notes (노트)
안내 블록 시험용 모델.
→ root [CWD] (found from cwd) · declared in .adm/model.adm
→ AGENTS.md adm block is r0, this adm writes r1 · run adm init

## Map

$ adm init
→ updated the adm block in ./AGENTS.md: r0 → r1

Next: start your coding agent in this folder. AGENTS.md has it run adm brief --with-rules at session start.

```
