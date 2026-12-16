# spec04 3.2, spec02 6.2: adm export and adm import

Export writes canonical JSONL (`"id"` first, declaration order, by name). Import checks every line against the current
declaration (format, required, duplicate ids in the input, existing ids, `ref` targets counting the same batch) and writes
all or nothing into the Entity's medium; `--dry-run` only checks.

`````console
$ adm export Trip
{"id":"osaka","name":"오사카","plan":"첫 줄/n둘째 줄","budget":2000000,"Day":{"day-1":{"date":"2026-05-03"}}}

$ adm import Booking input/bad.jsonl
? 1
→ model root [CWD] (found from cwd)
input/bad.jsonl:1 ref-missing `trip` points at Trip/kyoto, which does not exist
input/bad.jsonl:2 id-exists Booking/namba already exists: import does not overwrite
input/bad.jsonl:3 id-duplicate id `kyoto` is already on line 1 of the input
input/bad.jsonl:4 id-invalid "id" must be a lowercase kebab-case name, not text
input/bad.jsonl:5 id-invalid the line has no "id"
input/bad.jsonl:6 undeclared-key `color` is not a field or an Entity of Booking
input/bad.jsonl:7 parse-error JSON: expected a JSON value
→ 7 errors: nothing imported

$ adm import Trip input/trips.jsonl --dry-run
→ model root [CWD] (found from cwd)
→ 1 instance checked: ready to import (dry run)

$ adm import Trip input/trips.jsonl
→ model root [CWD] (found from cwd)
→ imported 1 instance into adm_instances/Trip/kyoto.yaml

$ adm import Booking input/bookings.jsonl
→ model root [CWD] (found from cwd)
→ imported 2 instances into adm_instances/Booking.jsonl

$ adm import Note input/notes.jsonl
? 1
→ model root [CWD] (found from cwd)
input/notes.jsonl:1 medium-unfit Note/weather: `text` cannot be a markdown `## text` section as it is: the line `## 아닌 제목` would start a new section
→ 1 error: nothing imported

$ adm import Note input/notes-more.jsonl
? 1
→ model root [CWD] (found from cwd)
input/notes-more.jsonl:1 medium-unfit Note/lead: `text` cannot be a markdown `## text` section as it is: a section does not keep blank lines or spaces at its start
input/notes-more.jsonl:2 medium-unfit Note/setext: `text` cannot be a markdown `## text` section as it is: `---` under `제목처럼` would make a heading
input/notes-more.jsonl:3 medium-unfit Note/h1: `text` cannot be a markdown `## text` section as it is: the line `# 큰 제목` would start a new section
→ 3 errors: nothing imported

$ adm import Note input/notes-ok.jsonl
→ model root [CWD] (found from cwd)
→ imported 1 instance into adm_instances/Note/tips.md

$ adm import Moved input/moved.jsonl
→ model root [CWD] (found from cwd)
→ imported 1 instance into adm_instances/Moved.jsonl
→ old files remain: adm_instances/Moved/*.yaml · remove them, then run adm check

$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Moved/a.yaml:1 undeclared-entry adm_instances/Moved/ holds only `<id>/` attachment folders of Moved
error adm_instances/Broken/b.yaml:2:1 undeclared-key `color` is not a field or an Entity of Broken
→ 2 errors, 0 warnings

$ adm export Booking
{"id":"later","trip":"Trip/kyoto"}
{"id":"namba","trip":"Trip/osaka","nights":2}
{"id":"umeda","trip":"Trip/osaka","nights":3}

$ adm export Mail
? 2
error external Mail is external: export through its own store

$ adm export Broken
? 1
error export-blocked Broken has 1 format errors, which would be lost in export (first: error adm_instances/Broken/b.yaml:2:1 undeclared-key `color` is not a field or an Entity of Broken) · run adm check

`````
