# spec04 3.3, spec02 4.1, spec03 4.3: run, external stores and adm run

`run` has no shell: the command is split on spaces with quotes grouping, call arguments are appended whole, it runs in the
declaring model's root with `ADM_ROOT` set to it. `op get` prints one canonical JSON object or `null`; with fields declared
its output is checked like a file instance. Other ops pass through. A text op is performed by the agent.

`````console
$ adm read Mail/abc
→ model root [CWD] (found from cwd)
# Mail/abc · Mail (메일)
→ op get: sh .adm/scripts/get.sh abc · depth 0 of 0
```jsonc
{
  "subject": "예약 확인",
  "place": "Place/osaka"
}
```

$ adm read Mail/noid --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "address": "Mail/noid",
  "entity": "Mail",
  "title": "메일",
  "medium": "external",
  "source": {
    "command": "sh .adm/scripts/get.sh noid"
  },
  "depth": {
    "shown": 0,
    "max": 0
  },
  "data": {
    "subject": "id 없이 돌려준다",
    "place": "Place/osaka"
  },
  "collapsed": {},
  "truncated": []
}

$ adm read Mail/2026/05-hotel.pdf
→ model root [CWD] (found from cwd)
# Mail/2026/05-hotel.pdf · Mail (메일)
→ op get: sh .adm/scripts/get.sh 2026/05-hotel.pdf · depth 0 of 0
```jsonc
{
  "subject": "첫 슬래시만 가른다"
}
```

$ adm read Raw/r-1
→ model root [CWD] (found from cwd)
# Raw/r-1 · Raw (원자료)
→ op get: sh .adm/scripts/raw.sh r-1 · depth 0 of 0
```jsonc
{
  "anything": {
    "goes": [
      1,
      2,
      3
    ]
  }
}
```

$ adm read Mail/nobody
? 1
→ model root [CWD] (found from cwd)
→ not found: Mail/nobody · op get returned null

$ adm read Note/n-1
? 1
→ model root [CWD] (found from cwd)
→ get is performed by the agent: Notion MCP 도구의 fetch로 읽는다.

$ adm read Mail/boom
? 1
메일 서버에 닿지 못했다
error run-failed op get exited with 3

$ adm read Mail/notjson
? 1
error run-failed op get output is not JSON: expected a JSON value

$ adm check Mail/wrongid
? 1
→ model root [CWD] (found from cwd)
# Mail/wrongid · Mail (메일)
→ op get: sh .adm/scripts/get.sh wrongid
error op get Mail/wrongid:1:2 id-invalid op get returned "id" "other" for Mail/wrongid
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
outgoing
→ none
incoming
→ none

$ adm check Mail/multi
? 1
→ model root [CWD] (found from cwd)
# Mail/multi · Mail (메일)
→ op get: sh .adm/scripts/get.sh multi
error op get Mail/multi:4:3 undeclared-key `color` is not a field or an Entity of Mail
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
outgoing
→ none
incoming
→ none

$ adm check Mail/extra
? 1
→ model root [CWD] (found from cwd)
# Mail/extra · Mail (메일)
→ op get: sh .adm/scripts/get.sh extra
error op get Mail/extra:1:23 undeclared-key `color` is not a field or an Entity of Mail
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
outgoing
→ none
incoming
- Trip/osaka › mails · adm_instances/Trip/osaka.yaml:3

$ adm check Mail/badref
? 1
→ model root [CWD] (found from cwd)
# Mail/badref · Mail (메일)
→ op get: sh .adm/scripts/get.sh badref
error op get Mail/badref:1:20 ref-missing `place` points at Place/nowhere, which does not exist
→ 1 error, 0 warnings

## Invariants
→ no invariants declared

## References
outgoing
- place → Place/nowhere · not found
incoming
→ none

$ adm check Note/n-1
→ model root [CWD] (found from cwd)
# Note/n-1 · Note (메모)
→ op get (performed by the agent)
warning op get Note/n-1:1 external-get-skipped op get is performed by the agent: not checked by adm
→ 0 errors, 1 warning

## Invariants
→ no invariants declared

## References
outgoing
→ none
incoming
- Trip/osaka › note · adm_instances/Trip/osaka.yaml:8

$ adm check
→ model root [CWD] (found from cwd)
→ 0 errors, 0 warnings

$ adm check --check-external
? 1
메일 서버에 닿지 못했다
→ model root [CWD] (found from cwd)
error adm_instances/Trip/osaka.yaml:4:5 ref-missing `mails` points at Mail/gone: op get returned null
error adm_instances/Trip/osaka.yaml:5:5 external-get-failed `mails` → Mail/boom: op get exited with 3
warning adm_instances/Trip/osaka.yaml:8:1 external-get-skipped Note: op get is performed by the agent: references to it are not checked by adm
error op get Mail/extra:1:23 undeclared-key `color` is not a field or an Entity of Mail
→ 3 errors, 1 warning

$ adm run Mail.args one "two three" -- --flag
argc=6
[fixed]
[two words]
[one]
[two three]
[--]
[--flag]

$ adm run Mail.args -- --json
argc=3
[fixed]
[two words]
[--json]

$ adm run Mail.args --json
argc=3
[fixed]
[two words]
[--json]

$ adm run Mail.args -h
argc=3
[fixed]
[two words]
[-h]

$ adm run Mail.args -- -- x
argc=4
[fixed]
[two words]
[--]
[x]

$ adm run Mail.args -- -- -- x
argc=5
[fixed]
[two words]
[--]
[--]
[x]

$ adm run Mail.search
? 1
→ model root [CWD] (found from cwd)
→ performed by the agent: Gmail MCP 도구의 search로 찾는다.

$ adm run Mail.nope
? 2
error invalid-argument Mail has no op or method `nope` (activities: args, big, fail, get, search)

$ adm run --json Mail.big
? 1
{
  "root": "[CWD]",
  "anchor": "cwd",
  "error": {
    "code": "run-failed",
    "message": "Mail.big: stopped: standard output passed 1048576 bytes (output limit)"
  }
}

$ adm run Mail.get abc
{"id":"abc","subject":"예약 확인","place":"Place/osaka"}

$ adm run home.Email.where
{"adm_root":"home","cwd":"home"}

$ adm read home.Email/e-1
→ model root [CWD] (found from cwd)
# home.Email/e-1 · home.Email (메일)
→ op get: sh .adm/scripts/where.sh e-1 · depth 0 of 0
```jsonc
{
  "adm_root": "home",
  "cwd": "home"
}
```

$ adm model Mail
→ model root [CWD] (found from cwd)
# Mail (메일) · Aggregate root
→ declared at .adm/model.adm:15-39

## Declaration
```adm
entity Mail (메일) {
  summary 메일 한 통
  identity 메일 한 통이 하나다.
  repository external {
    id Gmail 메시지 id. `/`가 들어갈 수 있다.
    op get (메일 읽기) {
      run sh .adm/scripts/get.sh
      description 메일 하나를 정본 JSON으로 낸다.
    }
    op args (인자 보기) {
      run sh .adm/scripts/args.sh fixed "two words"
    }
    op fail (실패) {
      run sh .adm/scripts/fail.sh
    }
    op big (큰 출력) {
      run sh .adm/scripts/big.sh
    }
    op search (메일 찾기) {
      description Gmail MCP 도구의 search로 찾는다.
    }
  }
  subject (제목) text required
  place (장소) ref Place
}
```

## References (other Aggregates)
outgoing
- place → Place (장소): 장소 하나
incoming
- Trip.mails (여행)

## Repository
external
→ not read by adm: write through the store's own tools
- get → adm read Mail/<id> · runs in the model root
- args → adm run Mail.args [args…] · runs in the model root
- fail → adm run Mail.fail [args…] · runs in the model root
- big → adm run Mail.big [args…] · runs in the model root
- search → performed by the agent

`````
