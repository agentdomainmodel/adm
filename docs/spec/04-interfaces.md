# 04. 인터페이스

에이전트(브리프·CLI)와 사람·호스트 앱(IR·JSON API·JSON Schema)이 `adm`을 쓰는 표면을 정한다.
- 표면은 CLI 하나와 임베딩(코어 크레이트, `adm serve`)이다(`00` 5절). 임베딩 경계는 `05` 1절.
- 절마다 규칙과 함께 그 규칙이 선 관점을 짧게 적는다.

---

## 0. 모든 출력의 원칙

### 0.1 선언은 그대로, 계산한 것은 출처와 함께

adm의 출력에는 성격이 다른 두 가지가 실린다.

| | 무엇 | 보여 주는 법 |
|---|---|---|
| 선언 | `.adm`에 적힌 것(요소의 머리줄·`summary`, Entity 블록, Policy 블록, `upstream` 줄 등) | `.adm` 원문 모양 그대로(주석 포함), 원문 위치와 함께 |
| 계산한 것 | adm이 풀거나 모은 것(해석된 위치·건수, 참조 대상 요약, 역참조, Skill 설명, 실행 위치, 모양 양식, 오류 요약) | 마크다운. 한 줄짜리 계산 결과는 `→`로 시작하고 어디서 왔는지를 밝힌다(예: `path omitted → adm_instances/Trip/`) |

- **블랙박스가 아니다**: 무엇을 내가 적었고 무엇을 adm이 풀었는지의 경계가 곧 adm의 구조다. "선언에서 이렇게 쓰면 이렇게 보인다"가 한 화면에서 이어져, 평소 일을 하며 adm을 익힌다(`00` 원리 4·6).
- **번역하지 않는다**: `.adm`은 에이전트가 읽으라고 만든 문법이라(따옴표 없는 자연어, 모든 이름에 `(title)`) 읽는 데는 문법 지식이 거의 필요 없다. 선언을 다른 말로 옮기면 정보는 줄지 않고 익힐 말만 하나 는다(`00` 원리 5·6).
- 선언과 계산한 것은 겹치지 않는 정보라 같은 것이 두 겹으로 보이지 않는다. 계산 결과를 선언 원문 안에 주석으로 끼우지 않는다(`.adm`에서 글 중간의 `#`은 글이라 가짜 문법이 되고 선언 파일에 옮겨 적힐 수 있다). 인스턴스 본문(`adm read`)은 시야 단위로 자른 모양이라 접은 자리만 `# →` 주석으로 밝힌다(2.2절).

### 0.2 출력의 언어: 업무의 말과 adm의 말

| 말 | 무엇 | 언어 |
|---|---|---|
| 업무의 말 | 선언에 적힌 글(`title`·`summary`·`identity`·`description`·`rule` 등)과 인스턴스 값 | 사용자가 쓰는 언어. 적힌 그대로 나온다 |
| adm의 말 | 절 이름·라벨·계산 문구·안내·오류 메시지 | 영어 |

- **DDD 용어는 원어로 쓴다**: Aggregate, Entity, Invariant, Policy, Repository, Reference, Service, Specification. 사전학습 자료에서 DDD는 대부분 영어로 쓰여 원어일 때 에이전트의 DDD 판단이 가장 잘 깨어나고, 번역어(불변식·집합체 등)는 흔들린다(`00` 원리 5·7).
- **선언 키워드와 한 어휘다**: 선언 키워드(`entity`·`policy`·`repository`·`required`)가 이미 영어라, 출력 라벨도 영어면 선언과 출력이 같은 말로 이어진다(0.1절).
- **지역화하지 않는다**: 출력은 에이전트가 읽고, 사용자와는 `title`로 대화한다(`00` 원리 7). 그래서 출력 라벨을 사용자 언어로 바꿀 까닭이 없고 언어별 출력 장치도 두지 않는다(`00` 원리 8).

### 0.3 공통 규약

| 규약 | 내용 |
|---|---|
| 명령 | `adm brief` · `adm model` · `adm read` · `adm search` · `adm check` · `adm impact` · `adm export` · `adm import` · `adm run` · `adm ir`, 호스트용 `adm serve`(`05` 1절), 그리고 모델을 읽지 않는 `adm guide` · `adm init`(1.5절). `adm init`은 지시 파일의 안내 블록만 다루고 모델 루트를 만들지 않는다(`.adm/model.adm`을 쓰면 모델 루트가 선다. 첫 모델은 사용자와 함께 설계할 일이라 빈 틀을 찍어 두지 않는다. 색인과 `.adm/.gitignore`는 첫 실행 때 adm이 만든다) |
| 자기 모델 | CLI는 `ADM_ROOT`, 없으면 `cwd`에서 찾는다. 찾기로 정했으면 텍스트 출력 첫 줄에 `→ model root <루트> (found from cwd)`(1.5절) |
| 종료 코드 | `0` 성공(경고만 있어도 성공, `adm brief`의 1계층 검사 오류 표시 포함) · `1` 결과가 실패다(검사 오류—`adm check`의 선언 문법 오류 포함—, 없는 주소, `run` 실패, 실행할 수 없는 글·스킬 활동) · `2` 부를 수 없다(모델 루트 없음, 인자 오류, 입출력 오류 `io-error`(읽을 때든 쓸 때든), 등록되지 않은 상류 별칭·열지 못한 상류, `adm check` 외 명령에서 선언 문법 오류로 모델을 읽지 못함, 색인·인스턴스 명령 `search`·`read`·`export`·`import` 실행 시 로컬 1계층 선언 오류 존재) |
| 출력 자리 | 결과는 표준 출력, 진행·경고 메시지는 표준 오류. 텍스트 출력은 0.1·0.2절을 따른다. 진단 목록이 아닌 명령 오류(모델 루트 없음 등)는 표준 오류에 `error <code> <message>` 한 줄로 낸다 |
| `--json` | 모델을 읽는 명령은 `adm export` 밖에서 모두 받는다(`adm export`는 정본 JSONL 자체를 내므로, 모델을 읽지 않는 `adm guide`·`adm init`은 고정 글과 파일 한 개를 다루므로 `--json`을 받지 않고, 주면 인자 오류다). 표준 출력에 JSON 문서 하나를 내며 키는 영어 snake_case이고 늘 `root`를 싣는다. 진단 목록을 돌려주는 명령(`adm check`·`adm import --dry-run`)은 종료 코드 `1`이어도 정상 결과 구조(진단 배열)를 내고, 그 밖의 호출·실행 실패는 `{"error": {"code": …, "message": …}}`를 낸다(모델 루트를 찾았으면 `root`·`anchor`도 싣는다. 코드는 `no-model-root`·`syntax-error`·`declaration-errors`·`io-error`·`invalid-argument` 등)(4절). 인자를 해석하는 단계의 오류(빠진 인자, 모르는 플래그, 틀린 값)도 `--json`이면 같은 모양의 `invalid-argument`다(텍스트 출력에서는 인자 해석기의 메시지와 사용법을 그대로 낸다) |
| 크기 가드 | 한 번에 많이 내는 명령(`read`·`search`·`check`)은 건수·크기 가드를 걸고, 잘랐으면 `→ truncated …: <다음에 볼 방법>`으로 밝힌다. 가드는 `--all`로 푼다 |
| 입력 상한 | 모델링 깊이(`01` 5.1절, 상한 없음)와 별개로, 입력 하나가 프로세스를 멈추거나 죽이지 못하게 하는 안전 상한을 둔다. 선언 블록과 인스턴스 값의 중첩은 128층, YAML 별칭이 펼치는 노드는 파일당 10만 개, `adm serve` 메시지 본문은 64 MiB까지다. 넘는 선언은 `syntax-error`, 넘는 인스턴스 파일·`jsonl` 줄·`import` 입력 줄은 `parse-error`, 넘는 `op get` 출력은 약속 위반(`run-failed`), 넘는 `serve` 메시지는 틀 오류(`05` 1.1절)다. 숫자는 구현에서 조정할 수 있는 기본값이다 |

---

## 1. 진입과 브리프 (`adm brief`)

### 1.1 관점: 브리프는 진입 층의 지도다

기억 없이 시작한 세션은 브리프로 업무의 윤곽을 되찾고, 어디로 내려갈지 고른다(`00` 공리 2·3).

- **지도는 대상과 활동의 수평선, 깊이 0**: 지도에는 최상위 대상과 활동(root Entity·Service·`use`로 들인 상류 요소)을 빠짐없이 싣는다. 수평선에 사각지대가 없어야 "이 일은 어느 대상(Aggregate)의 일인가"를 고를 수 있다. 원칙은 고르는 목적지가 아니므로 지도에 따로 서지 않는다. 필드·경계 안 Entity 같은 깊이는 싣지 않고, 필요할 때 `adm model`·`adm read`로 내려가 읽는다. 경계 안 Entity는 root가 유일한 입구라서(`01` 5.1절) 지도에 따로 서지 않는다. "모델에 적을 자리가 있는가"는 두 단계로 답한다. 브리프가 어느 대상인지를 답하고, `adm model <Entity>`가 그 안에 자리가 있는지를 답한다.
- **원칙은 걸린 범위에 들어서는 순간 통째로 펼쳐진다**: 읽히지 않은 규칙은 지켜지지 않고(`00` 공리 3), 까닭을 알아야 적히지 않은 경우도 판단한다(`00` 공리 1). 그래서 원칙은 걸린 범위에 들어서는 순간 `summary`·`rule`·`rationale`이 함께 읽혀야 한다.
  - Entity 안 원칙과 공유 원칙은 걸린 Entity를 `adm model`로 다룰 때 펼쳐진다(2절). 공유 원칙이 지도에 따로 서면 모델 전체에 걸린 것처럼 읽히므로 지도에 올리지 않는다.
  - 모델 전체 원칙(이 모델 것과 등록한 상류 모델 것)은 걸린 범위가 모델 전체라 들어서는 순간이 세션 시작이고, 그 뒤로 따로 읽힐 계기가 없다. 그래서 브리프에 통째로 싣는다. 매 세션 실리는 만큼 모델 전체 원칙을 적게 두는 판단은 모델링 가이드가 안내한다.
- **대상에 딸린 원칙과 활동은 이름만 지도에 단다**: 대상의 원칙은 그 대상을 `adm model`로 다룰 때 펼쳐지지만, 그 순간은 에이전트가 스스로 알아채야 온다. 기록을 고치는 일은 알아채기 쉽다. 그러나 기록이 가리키는 실물(코드 저장소, 서버, 외부 시스템)에서 일할 때는 기록을 건드리지 않으므로 그 대상에 들어섰다는 신호가 없다. 지도가 대상의 이름만 싣고 모델 전체 원칙만 통째로 보이면, 대상에 일하는 규칙이 걸려 있다는 사실조차 보이지 않는다. 그래서 대상 줄 아래에 그 대상에 걸린 원칙과 메서드의 `title`만 계산해 단다. 제목은 할 일이 그 규칙에 닿는 순간 눈에 걸리게 하는 이정표이고 규칙 자체는 아니다. 원문은 여전히 `adm model`에서 펼쳐진다. 대상 아래에 달리므로 공유 원칙이 모델 전체에 걸린 것처럼 읽히지도 않는다.
- **계산한 지도, 그 안의 선언 조각은 원문 모양**: 어떤 요소를 어떤 순서로 실을지는 adm이 짜므로 브리프 전체는 계산한 지도다. 그 지도에 실리는 조각(모델 머리줄·`summary`, 요소의 머리줄·`summary`, 원칙 블록, `upstream` 줄)은 선언이므로 원문 모양 그대로 싣는다(0.1절). 지도에서 `entity`·`service`·`use`를 보는 것만으로 무엇이 어떤 종류로 있는지가 선언의 말로 잡히고, 키와 `title`이 함께 보인다. 기계 소비자는 같은 내용을 `--json`·IR로 받는다(4절).
- **내 세계를 먼저 완결하고, 경계 밖은 따로 끝에 둔다**: 순서는 정체 → 지도 → 늘 걸린 원칙 → 상류 모델이다.
  - **대상 다음에 원칙**: 원칙은 대상의 말로 쓰이므로 대상을 먼저 알아야 제 뜻으로 읽힌다.
  - **현실과 잠재를 가른다**: 지도와 원칙은 내 닫힌 세계의 현실이다. `use`로 들인 상류 요소도 들인 순간 현실이므로 지도에 선다(`01` 6절). 상류 모델은 평소 잠재로 있는 경계 밖 세계라 맨 끝에 한 덩어리로 둔다.
  - **상류 원칙은 상류 아래에 둔다**: 등록만으로 늘 걸리는 상류의 모델 전체 원칙도 내 원칙과 섞지 않고 그 상류 모델 아래에 둔다. 상류 원칙은 상류의 말로 쓰여 있어 그 모델 소개 바로 뒤에서 읽혀야 뜻이 서기 때문이다. 이 배치만으로 개정 스킬을 읽지 않은 에이전트도 경계를 감으로 잡는다.

### 1.2 구성

| 순서 | 절 | 싣는 것 |
|---|---|---|
| 1 | 머리 | 모델 머리줄과 `summary`(원문), `→ root`(자기 모델 루트와 정한 길: `ADM_ROOT` 또는 `found from cwd`)·선언 파일 위치(계산). 모델 루트의 `AGENTS.md` 안내 블록이 이 adm과 다른 개정이면 그 바로 아래 한 줄(1.5절) |
| 2 | `## Map` | 최상위 대상과 활동을 `.adm`에 적은 순서대로(`01` 2절): root Entity, Service, `use`로 들인 상류 Entity·Service. 최상위 공유 Policy는 싣지 않는다 |
| 3 | `## Model Policies` | 이 모델의 `model` 블록 안 Policy 블록을 원문 위치와 함께 원문 그대로 |
| 4 | `## Upstream` | 등록한 상류 모델마다 `upstream` 줄(원문)을 머리로, 상류의 모델 머리줄과 `summary`(원문), `→ explore` 탐색 방법(계산), 이 모델에도 늘 걸리는 그 상류의 `model` 블록 안 Policy 블록(원문, 상류 위치와 함께). 상류의 Entity·Service는 `use`로 들인 것만 지도에 서고 여기에는 싣지 않는다 |

**지도의 한 줄**: 윗줄은 선언 머리줄(원문)과 `summary`, 아랫줄은 계산한 것이다. 머리의 `→ root`가 루트와 정한 길을 싣으므로 `cwd` 찾기 안내 줄(0.3절)을 따로 붙이지 않고, 루트는 홈 폴더 아래면 `~`로 줄여 보인다. 문법 오류로 지도가 없을 때는 `→ syntax error <파일:줄:칸> <내용> · fix the declaration first`와 종료 코드 `2`, 읽지 못한 상류는 `→ upstream cannot be read: <까닭> · its model policies are not shown here`다. 평소 일은 작업 폴더에서 파일을 찾아 읽고 고치는 방식에 가깝게 하므로(`00` 원리 4), 지도를 본 순간 어디로 가면 되는지와 얼마나 쌓였는지가 보이게 한다.

| 요소 | 윗줄 (원문) | 아랫줄 (계산) |
|---|---|---|
| root Entity (내장 파일 매체) | `` `entity <키> (<title>)` <summary> `` | `→ <매체> · <해석된 위치> · <건수> instances`. 위치는 `yaml`·`markdown`이면 인스턴스 폴더, `jsonl`이면 파일 |
| root Entity (`external`) | 같음 | `→ external`. 위치와 건수는 adm이 알 수 없어 싣지 않는다 |
| 들인 상류 Entity | `` `use <별칭>.<Entity>` `` (상류의 `title`) 상류의 `summary` | 내장 파일 매체: `→ <매체> · <상류 선언 위치>/<해석된 위치> · <건수> instances · from upstream <별칭>` / `external`: `→ external · from upstream <별칭>` (상류 파일 경로는 텍스트 출력에서 상류 선언 위치 기준, `--json`에서는 해석된 절대 경로로 낸다) |
| 들인 상류 Service | `` `use <별칭>.<Service>` `` (상류의 `title`) | 아래 Service 아랫줄에 `· from upstream <별칭>`을 덧붙인다 |
| Service | `` `service <키> (<title>)` `` | 형태에 따라 `→ skill <경로>/SKILL.md · <설명 1줄>`, `→ run · adm run <대상> · <설명 1줄>`, 또는 `→ <설명 1줄>`. 설명이 여러 줄이면 첫 줄 뒤에 `… · adm model <대상>`으로 접어 브리프 시야를 지킨다 |

Entity 줄(root Entity와 들인 상류 Entity)에는 걸린 원칙이나 메서드가 있을 때만 아랫줄 밑에 `→ policies: <title> · <title> …`와 `→ methods: <title> · …`를 더 단다(1.1절). 원칙은 `use`한 공유 원칙을 적은 순서대로, 그다음 Entity 안 원칙을 적은 순서대로 싣는다. 들인 상류 Entity는 상류 선언의 것 다음에 이 모델이 `use` 블록에 덧붙인 것을 싣는다. `--json`에서는 같은 것을 지도 항목의 `policies`·`methods`(`name`과 `title`)로 낸다.

`````text
# model travel-planner (여행 플래너)
사용자의 여행 일정, 숙소·항공 예약, 예산과 동선을 관리한다.
→ root ~/trips (ADM_ROOT) · declared in .adm/model.adm

## Map
- `entity Trip (여행)` 사용자가 떠나는 여행 하나
  → yaml · adm_instances/Trip/ · 12 instances
- `entity LodgingBooking (숙소 예약)` 숙소와 실제로 맺은 약속 하나
  → yaml · adm_instances/LodgingBooking/ · 3 instances
  → policies: 예산 우선 · 무료 취소 원칙
  → methods: 예약 취소
- `entity MailLog (메일 기록)` 보낸 메일 한 통의 기록
  → jsonl · adm_instances/MailLog.jsonl · 3402 instances
- `use home.Email` (메일) 사용자의 Gmail 메일 한 통
  → external · from upstream home
- `service plan-route (동선 짜기)`
  → skill .adm/skills/plan-route/SKILL.md · 여행의 일차별 동선을 짠다. …

## Model Policies
.adm/model.adm:3-7
```adm
policy ConfirmBeforePay (결제 전 확인) {
  summary 결제는 사용자 확인을 받은 뒤에 한다.
  rule 5만 원 이상 결제는 금액과 항목을 보여 주고 승인을 받은 뒤 진행한다.
  rationale 되돌리기 어려운 지출을 에이전트 혼자 확정하지 않기 위해서다.
}
```

## Upstream
### `upstream home ~/AgentHome`
`model home (Home)` 사용자 공통 정보와 공유 자산을 담는다.
→ explore: adm model home.
Model Policies (also applied here) · ~/AgentHome/.adm/model.adm:4-8
```adm
policy NoPlainSecret (비밀값 평문 금지) { … }
```
`````

### 1.3 선언 오류가 있을 때

틀린 지도를 맞는 것처럼 보여 주지 않는다(`03` 0절, 거짓 캐시 금지). 그렇다고 아무것도 보여 주지 않으면 무엇을 고쳐야 하는지도 모른 채 시작한다. 그래서 지도를 사실대로 그릴 수 있는가로 가른다.

| 상황 | 브리프 |
|---|---|
| 문법 오류로 `.adm/model.adm`을 끝까지 읽지 못한다 | 지도가 없다. 머리의 `→ root`와 오류 위치(`파일:줄:칸`과 내용)만 내고 선언을 먼저 고치게 한다 |
| 문법은 맞고 검사 오류만 있다(없는 원칙을 `use` 등) | 브리프를 그대로 내고 머리 바로 아래에 `→ <N> declaration errors · run adm check`를 둔다(종료 코드 `0`). 고치지 않고 일을 시작하면 오류가 일 전체에 번질 수 있어 맨 위에 둔다. 인스턴스 건수는 싣지 않고 `→ instance data skipped: declaration errors`를 밝힌다(`03` 0절). (`model`·`ir`·`impact`도 best-effort IR로 실행하며 인스턴스에서 계산하는 값은 같은 방식으로 뺀다. 색인·인스턴스 명령 `search`·`read`·`export`·`import`는 종료 코드 `2`로 즉시 중단한다) |
| 상류 모델의 선언을 읽지 못한다 | 그 `upstream` 절에 오류를 밝히고, 늘 걸리는 그 상류의 원칙을 싣지 못했음을 알린다(상류 오류는 격리해 그 상류에 닿는 검사·조회만 실패시키고 무관한 내 로컬 Entity 명령은 계속 돈다) |

### 1.4 두 형태로 내고, 엮는 일은 호스트가 한다

브리프의 실체는 세션에 넣는 자연어 콘텍스트다. 무엇을 더해 어떻게 넣을지는 세션을 여는 쪽이 정할 일이다(`00` 2절, 세션 기동은 호스트 몫). `adm`은 호스트를 모른 채 재료를 두 형태로 내고, 호스트는 그중에서 고른다.

| 형태 | 표면 | 쓰임 |
|---|---|---|
| 기본 브리프(마크다운) | `adm brief` · 라이브러리 | 1.2절 그대로. 단독 사용이나 그대로 넣으면 되는 호스트 |
| 브리프 구조 데이터(JSON) | `adm brief --json` · 라이브러리 | 기본 브리프와 같은 내용(정체·지도·원칙·상류·오류)을 구조로 낸다. 호스트가 직접 엮고 자기 콘텍스트(`Task` 목록 등)를 더한다 |

- 의존은 열린 세계 → 닫힌 세계 한 방향이다(`00` 원리 1). `adm`은 호스트 절의 자리를 예약하거나 호스트 내용을 받지 않는다.
- 호스트가 구조 데이터로 브리프의 모양을 바꾸면, 그 모양을 읽는 법을 에이전트에게 알리는 일도 호스트가 맡는다(작업 규칙의 "브리프 읽는 법"은 기본 브리프 기준이다).

### 1.5 세션에 거는 길

모델 하나를 세션에 거는 일은 세션을 여는 쪽(호스트, 단독 사용이면 사용자)이 한다. `adm`은 세션을 열지 않지만, 에이전트가 `adm`을 쓰는 데 드는 글은 모델에서 계산한 것이든 고정된 것이든 **설치된 바이너리가 직접 낸다**. 고정된 글을 문서로 주어 옮겨 적게 하면, 바이너리를 올려도 옮겨 적은 글은 옛 판으로 남아 둘이 소리 없이 어긋나기 때문이다. 바이너리가 내면 글은 늘 실행하는 판의 것이고, 바이너리를 바꾸는 것만으로 갱신이 끝난다.

| 세션에 들어갈 것 | 성격 | `adm`이 주는 것 |
|---|---|---|
| 브리프 | 모델마다 다르게 그린다 | `adm brief`·`adm brief --json`(1.4절) |
| 작업 규칙 | 어느 모델이든 같은 고정 글. 세션 내내 걸린다 | `adm brief --with-rules`가 브리프 앞에 싣는다. `adm guide rules`로 따로도 본다 |
| 가이드 | 고정 글. 모델을 설계·개정할 때만 편다 | `adm guide [<주제> [<부분>]]` |
| 지시 파일 안내 블록 | 고정 글. compaction 뒤에도 남는 자리에 둔다 | `adm init`이 `AGENTS.md`에 쓴다 |
| 자기 모델 앵커 | 세션마다 정한다 | `ADM_ROOT` 약속(아래) |

- **세 층으로 시야를 나눈다**: 지시 파일 안내 블록은 늘 실리고 compaction 뒤에도 남으므로, 규칙을 다시 부르는 법과 놓치면 사고가 나는 핵심 몇 줄만 둔다. 작업 규칙은 세션에 한 번 브리프와 함께 읽는다. 선언을 쓰는 법과 모델링 판단은 가이드로 접어 두고 필요할 때 편다.
- **`adm brief --with-rules`**: 작업 규칙, 브리프(1.2절), 끝 줄 `→ the working rules above hold for this whole session · to see the map again, run adm brief` 순서로 낸다. 규칙은 세션에 한 번이면 되므로, 끝 줄이 다음부터 옵션 없이 부르도록 이끈다. 작업 규칙에는 브리프 읽는 법이 들어 있어 브리프 앞에 둔다. `--json`과 `serve`의 `brief`(인자 `with_rules`)는 같은 글을 `rules`에 싣는다.
- **`adm guide`**: 주제 없이 부르면 가이드 목록, 주제(`rules`·`modeling`)를 주면 그 글, 부분(`adm guide modeling judgment`)을 주면 그 부분의 글을 낸다. 가이드 글은 다음에 펼 부분을 명령으로 가리켜, 파일을 골라 여는 Skill처럼 필요한 만큼만 읽힌다. 없는 주제는 `→ no guide <이름> · adm guide`와 종료 코드 `1`이다. 모델 루트가 필요 없다.
- **`adm init [<폴더>]`**: 폴더(기본은 작업 폴더)의 `AGENTS.md`에 안내 블록을 둔다. 블록은 `<!-- adm:begin r<개정> -->` 줄과 `<!-- adm:end -->` 줄로 감싼다.
  - 파일이 없으면 만들고, 블록이 없으면 맨 위에 넣는다("다른 일보다 먼저" 하라는 지시라서다). 블록이 있으면 그 자리에서 바꾼다(사용자가 옮긴 자리를 지킨다). 블록 밖 글은 건드리지 않고, 같은 블록이면 아무것도 쓰지 않는다.
  - 끝 표지가 없거나 블록이 둘이거나 표지를 읽지 못하면 쓰지 않고 `error agents-block-invalid …`와 종료 코드 `1`이다. 고쳐 쓰다 사용자의 글을 먹을 수 있어서다.
  - 무엇을 했는지 한 줄과, 에이전트에게 이어서 할 일을 낸다. 폴더에 `.adm/`이 없으면 `adm guide modeling`으로 첫 모델을 함께 설계하자는 부탁을, 있으면 세션을 시작하면 된다는 안내를 낸다.
  - `AGENTS.md`만 쓴다. 세 프로바이더(Claude Code·Codex·agy)가 함께 읽는 지시 파일이라 프로바이더별 파일은 두지 않는다.
- **블록 개정**: 개정 번호는 `adm` 버전과 따로, 블록 글이 바뀔 때만 오른다. 모델 루트의 `AGENTS.md` 블록이 이 adm보다 옛 개정이면 브리프 머리에 `→ AGENTS.md adm block is r<옛>, this adm writes r<새> · run adm init`, 새 개정이면 `→ AGENTS.md adm block r<새> is newer than this adm (r<옛>) · update adm`을 단다. 같거나 블록이 없으면 아무것도 달지 않는다. `--json`에서는 블록이 있을 때 `agents_block`(`revision`·`current`)을 싣는다. 이 한 줄 덕에 자동 동기화 없이도 낡은 블록이 스스로 드러난다.

- **`ADM_ROOT` 약속**:
  - **CLI**: 모든 `adm` 명령이 `ADM_ROOT`를 따른다(선두 `~/`와 단독 `~`는 `$HOME`으로 확장). 가리킨 곳에 `.adm/`이 없으면 오류다(`01` 2절). `.adm/`을 들여다보지 못하면(권한 거부, 샌드박스) `no-model-root`가 아니라 무엇이 막혔는지 밝힌 `io-error`다. `cwd` 찾기도 들여다보지 못한 자리에서 위로 더 오르지 않고 같은 오류를 낸다. `adm serve`가 받은 `root`도 같다.
  - **라이브러리**: 환경변수를 읽지 않고 모델 루트를 인자로 받는다. 한 호스트 프로세스가 여러 모델을 함께 다루기 때문이다.
  - 세션 환경에 `ADM_ROOT`를 거는 방법은 세션을 여는 쪽이 정한다.
- **앵커가 없을 때 어느 모델인지 밝힌다**: `ADM_ROOT` 없이 `cwd` 찾기로 모델을 정했으면 텍스트 출력 첫 줄에 `→ model root <루트> (found from cwd)`를 붙인다.
  - 자기 모델을 소리 없이 잃는 사고(자기 `.adm/`을 가진 코드 저장소 안으로 들어가는 경우)는 앵커가 없을 때만 생긴다. 앵커가 있으면 헷갈릴 일이 없으므로 붙이지 않는다.
  - `--json` 출력에는 늘 `root`를 싣는다.
- **모델 루트를 찾지 못하면** 오류를 내고 `set ADM_ROOT, run inside a model root, or start a model with adm guide modeling`으로 안내한다.
- **런타임별 배선**(Claude Code·Codex·agy의 훅·환경변수 설정·스킬 폴더)은 코어에 두지 않는다. `adm`은 세 프로바이더가 함께 읽는 `AGENTS.md` 블록까지만 쓰고, 세션 시작 훅으로 브리프를 넣는 일은 호스트나 사용자가 한다.

---

## 2. 일상 조회·검사 (`adm model` · `adm read` · `adm search` · `adm check`)

### 2.1 `adm model`: 대상 층의 투영

**관점**: 브리프의 지도에서 어느 대상의 일인지 골랐다면, 그 대상을 다루기 전에 세 가지를 안다. 무엇이고 무엇을 지키는가(뜻과 규칙), 인스턴스에 어떻게 적는가(모양), 어디에 있고 무엇을 할 수 있는가(방법). 이 셋은 선언 곳곳에 흩어져 있다. 공유 원칙은 다른 블록에, 참조 대상의 뜻은 그 대상의 블록에, 활동의 설명은 `SKILL.md`에 있고, 생략된 저장 위치는 어디에도 적혀 있지 않다. `adm model`은 이것들을 한 그림으로 모은다(`00` 4절, 크로스-파일 투영).

**출력이 해내야 할 것**:
1. **일의 시작점이다**: 에이전트는 대개 한 대상의 일에 막 들어서며 `adm model`을 부른다. 그래서 판단할 규칙이 다 보이고, 각 부분이 다음 행동의 손잡이(파일 자리·모양 양식·Skill 경로·선언 줄·부르는 법)로 이어진다. 어느 대상에나 같은 일반 절차("고친 뒤 `adm check`")는 싣지 않는다. 고정된 글은 작업 규칙의 몫이다(1.5절).
2. **블랙박스가 아니다**: 선언은 원문 그대로, adm이 계산한 것은 출처와 함께 보인다(0.1절).
3. **DDD의 감각을 깨운다**: 선언 키워드(`entity`·`invariant`·`policy`·`repository`) 자체가 DDD 낱말이고, 중첩 블록이 곧 Aggregate다. 계산한 부분의 절 이름도 DDD 원어로 쓴다(0.2절). 에이전트가 사전학습으로 아는 DDD의 판단(경계 안은 root를 거쳐 한 번에 맞춘다, 다른 Aggregate는 식별자로만 가리킨다)이 함께 따라온다(`00` 원리 5).
4. **여기서 멈춰도 안전하다**: 이 대상을 다룰 때 지킬 것은 빠짐없이 보이고, 경계 밖은 어디로 이어지는지만 보인다. 더 읽을지는 에이전트가 고른다(안전한 멈춤 경계). 모델 전체 원칙은 브리프에서 이미 통째로 읽었으므로 되풀이하지 않는다(1.1절).

**구성**:

| 절 | 성격 | 싣는 것 |
|---|---|---|
| 머리 | 계산 | `# <키> (<title>) · Aggregate root`(들인 상류 Entity는 `· Aggregate root from upstream <별칭>`)와 `→ declared at <파일:줄-줄>` |
| `## Declaration` | 원문 | Entity 블록 그대로. 들인 상류 Entity는 `## Declaration (upstream <별칭>)`과 `## Declaration (added here)` 두 절로 상류의 블록과 이 모델의 `use` 블록을 각각 위치와 함께 |
| `## Applied Policies` | 원문 | Entity 안 `use`로 건 공유 원칙(상류 것 포함)의 블록을 `use <이름> → <위치>`와 함께 |
| `## References (other Aggregates)` | 계산 | `outgoing`: `ref` 칸마다 대상 Entity와 그 `summary`. `incoming`: 이 모델 안에서 이 대상을 `ref`하는 칸. 상류 선언 안의 이름은 상류 기준이므로 별칭을 붙여(`home.Contact`) 푼다. 상류가 또 다른 상류를 가리키는 `ref`는 비전이이므로 풀지 않고 `<이름> (upstream of <별칭>, not resolved)`로 보인다 |
| `## Methods` | 계산 | `skill` 메서드는 `SKILL.md` 위치와 `description`(겉면), `run` 메서드는 부르는 법(`adm run …`)과 실행 위치. 글로만 쓴 메서드는 선언 블록에 이미 보인다 |
| `## Repository` | 계산 | 내장 파일 매체: 매체, 해석된 위치(`path` 생략이면 `path omitted →`로 밝힘), 건수. `external`: 쓰기는 adm을 거치지 않고 그 저장소의 수단으로 함을 밝힘. **매체와 상관없이** 선언된 `op`마다 부르는 법(`adm run …`, `op get`은 `adm read <주소>`, `skill`은 `SKILL.md` 위치·설명)과 `run` 실행 위치를 싣는다(`op`의 `description`은 `## Declaration` 원문에 이미 있으므로 되풀이하지 않는다) |
| `## Instance Template` | 계산 | 내장 파일 매체만. 선언과 같은 말(`required`·`<text>`)을 쓴다 |

- **경계 안 Entity**: 중첩 블록이 원문 그대로 보이고, 인스턴스 모양이 그 중첩을 그대로 보인다. "블록이 중첩되면 인스턴스도 이렇게 중첩된다"를 보는 것이 Aggregate 감각이다. 선언은 깊이와 상관없이 전부 보인다(선언은 개념이 늘 때만 커지고, 경계 안 전체가 함께 맞춰야 하는 단위다).
- **`external`**: `## Instance Template`이 없다(인스턴스를 파일로 쓰지 않는다). 칸을 선언하지 않았으면 `→ no fields declared: op get output is shown as is`를 밝힌다.
- **들인 상류 Entity**: 선언이 실제로 두 곳에 적혀 있으므로 두 블록으로 보인다. 상류가 정한 것과 내가 더한 것이 원문으로 갈린다. 가리켜진다는 이 모델 안만 보인다(상류는 자기를 등록한 쪽을 모른다, `01` 6절). 상류의 `run`은 상류 모델 루트에서 실행된다(`01` 5.6절).

````text
# LodgingBooking (숙소 예약) · Aggregate root
→ declared at .adm/model.adm:112-140

## Declaration
```adm
entity LodgingBooking (숙소 예약) {
  summary 숙소와 실제로 맺은 약속 하나
  identity 아직 예약하지 않은 후보는 숙소 예약이 아니다. 날짜와 인원이 바뀌어도 같은 예약이고, 취소하고 다시 맺으면 새 예약이다.
  repository yaml
  trip (여행) ref Trip required
  amount (금액) text {
    description 예약 시 치르기로 한 총액(세금·봉사료 포함). …
  }
  status (상태) choice required {
    confirmed (확정)
    cancelled (취소) {
      description 사용자나 숙소가 예약을 취소했다. …
    }
  }
  confirmation (확정 출처) ref home.Email
  invariant 상태가 확정인 예약에는 확정 출처가 있다.
  use BudgetFirst
  policy FreeCancelOnly (무료 취소 원칙) { … }
  method cancel (예약 취소) {
    skill .adm/skills/lodging-booking/cancel
  }
}
```

## Applied Policies
use BudgetFirst → .adm/model.adm:60
```adm
policy BudgetFirst (예산 우선) {
  summary 여행 예산을 넘는 예약은 잡지 않는다.
  rule 예약을 잡기 전에 여행 예산의 남은 금액을 확인하고, 넘으면 사용자와 먼저 맞춘다.
  rationale 예약이 쌓인 뒤에 예산을 넘긴 것을 알면 취소 수수료가 든다.
}
```

## References (other Aggregates)
outgoing
- trip → Trip (여행): 사용자가 떠나는 여행 하나
- confirmation → home.Email (메일): 사용자의 Gmail 메일 한 통
incoming
- ReplyTask.booking (회신 할 일)

## Methods
- cancel → .adm/skills/lodging-booking/cancel/SKILL.md
  <SKILL.md description>

## Repository
yaml · path omitted → adm_instances/LodgingBooking/<id>.yaml · 3 instances

## Instance Template
```yaml
trip: Trip/<id>                    # required
amount: |-
  <text>
status: confirmed | cancelled      # required
confirmation: home.Email/<id>
```
````

**출력의 모양**: `## Applied Policies`는 원칙마다 `use <이름> → <파일>:<첫 줄>`과 원문 블록, `## References`는 `outgoing` `- <칸 경로> → <대상> (<title>): <summary>`·`incoming` `- <Entity>.<칸 경로> (<Entity title>)`이고 없으면 `→ none`, `## Methods`는 `skill`·`run` 메서드가 있을 때만 싣는다(`skill`은 `- <이름> → <경로>/SKILL.md` + 설명, `run`은 `- <이름> → adm run <Entity>.<이름> [args…] · runs in <위치>`). `## Repository`의 `op` 줄은 `run`이면 `- <op> → <부르는 법> · runs in the model root`(상류는 `upstream root <위치>`), `skill`이면 `- <op> → <경로>/SKILL.md` + 설명(또는 `op get`은 `adm read <주소> (skill: <경로>/SKILL.md)` + 설명), 글 `op`는 `performed by the agent`, 글 `get`은 `adm read <주소> (shows how the agent gets it)`다. 들인 상류 Entity의 두 선언 절에는 각 블록 위에 `<파일>:<줄>`을 단다. Policy는 `# <이름> (<title>) · Policy`, Service는 `# <이름> (<title>) · Service`를 머리로 선언 블록 뒤에 Policy는 `→ applied to: …`, Service는 형태에 따라 `→ SKILL.md: <위치>`(+ 설명) 또는 `→ adm run <대상> [args…] · runs in <위치>`를 단다. 없는 이름은 `→ no element <이름> · adm brief`와 종료 코드 `1`이다.

**인스턴스 모양 양식**: 빈 인스턴스를 만드는 명령이 없으므로(`02` 0절) 에이전트는 이 양식을 보고 파일을 직접 쓴다. 안내 없이 쓰면 경계 안 Entity를 식별자 없는 목록으로, `choice`를 판별 키로 적는 실수가 난다. 그래서 양식은 이 대상의 파일이 정확히 어떻게 생기는지를 보인다.
- 선언된 모든 칸을 선언 순서대로 싣는다(`required`가 아닌 칸도). 빠진 칸은 없는 칸으로 읽힌다.
- 값 자리는 자료형 이름 그대로(`<text>`·`<number>`·`<date>`·`Trip/<id>`), 꾸밈말은 주석(`# required`·`# many`)으로 선언과 같은 말을 쓴다. 한 값짜리 `text` 칸은 `<키>: |-` 아래 들여 쓴 `<text>`로 보인다. 손으로 쓴 글이 YAML 문법에 걸려 깨지거나 잘리지 않게 하는 모양이다(`02` 3.1절). `many` 원소는 `- <text>`다.
- `choice`는 `a | b`로 적는다. 하위 칸이 있는 보기는 그 보기를 펼쳐 보이고 나머지 보기를 주석으로 밝힌다. `ref A | B`는 `A/<id> | B/<id>`.
- 경계 안 Entity는 이름 키 아래 맵으로, 깊이와 상관없이 다 보인다.
- **`markdown`**: frontmatter와 `body` 칸의 `## <키>` 섹션을 `body`에 적은 순서대로 보인다.
- **`jsonl`**: 읽기 쉽게 펼친 JSON(`jsonc`, 주석은 `//`)으로 보이고 윗줄에 `→ one line per instance in <파일>`로 실제 모양을 밝힌다. 경계 안 Entity가 있으면 한 줄 양식은 읽을 수 없고, 펼친 JSON을 한 줄로 바꾸는 일은 에이전트에게 부담이 없다.

````text
## Instance Template
```markdown
---
title: |-                        # required
  <text>
status: proposed | accepted      # required
decided_on: <date>
---
## background
<text>

## decision
<text>
```
````

**부를 수 있는 대상**:

| 부르기 | 보여 주는 것 |
|---|---|
| `adm model <Entity>` | 위 구성 |
| `adm model <경계 안 Entity>` | `→ Day is inside Aggregate Trip: adm model Trip`(같은 이름의 경계 안 Entity가 여러 root에 있으면 모두 나열). root가 유일한 입구다(`01` 5.1절) |
| `adm model <Policy>` | 모델 수준 Policy(`model` 블록 안 또는 최상위 공유)면 Policy 블록(원문)과 `→ model-wide Policy (declared in model block)` 또는 `→ applied to: <use한 Entity들>`. Entity 안 `policy`만 있으면 경계 안 Entity와 같이 `→ FreeCancelOnly is inside Aggregate LodgingBooking: adm model LodgingBooking`(여러 root에 있으면 모두 나열)으로 root를 안내한다 |
| `adm model <Service>` | `service` 블록(원문)과 형태별 계산 줄(`skill`이면 `SKILL.md` 위치·`description`, `run`이면 `adm run` 호출·실행 위치). Skill 본문은 활동 층이라 수행할 때 `SKILL.md`를 직접 연다 |
| `adm model <별칭>.` | 상류의 잠재 지도(아래) |
| `adm model <별칭>.<요소>` | 들였으면 위 구성(`01` 6절 대칭 투영). 들이지 않았으면 같은 모양에 `→ not used in this model: add "use <별칭>.<요소>" to use it`를 더한다. 들이기 전에 보고 판단할 수 있어야 하고, 이 한 줄이 `use` 관문을 가르친다 |
| `adm model` (인자 없음) | `→ for the model map, run adm brief`. 지도는 브리프가 맡는다(같은 것을 두 명령이 내지 않는다) |

**상류 탐색 (`adm model <별칭>.`)**: 무엇을 `use`할지 고를 때 쓴다. 내 브리프의 지도와 달리 상류의 공유 원칙도 싣고(내 Entity에 `use`로 가져다 쓸 후보다), 요소마다 `used here`·`not used here`를 붙여 현실과 잠재를 가른다. 상류의 모델 전체 원칙은 브리프에서 이미 읽었으므로 싣지 않는다.

````text
# upstream home (Home) · ~/AgentHome
→ declared in ~/AgentHome/.adm/model.adm
사용자 공통 정보와 공유 자산을 담는다.

## Map (latent unless used here)
- `entity Email (메일)` 사용자의 Gmail 메일 한 통
  → external · used here as home.Email
- `entity Contact (연락처)` 사용자가 연락하는 사람 하나
  → yaml · 140 instances · not used here
- `service backup (백업)`
  → not used here
- `policy AskBeforeDelete (지우기 전 확인)` 지우기 전에 사용자에게 묻는다.
  → shared Policy · apply with "use home.AskBeforeDelete" inside an Entity
````

### 2.2 `adm read`: 인스턴스 하나를 시야 단위로

**관점**: 1층 이내의 `yaml`·`markdown`은 파일을 직접 읽는 것이 가장 자연스럽다(`00` 원리 4, `02` 0절). `adm read`는 파일 한 장으로 한눈에 볼 수 없을 때(2층 이상, 큰 파일, `jsonl` 대량, `external`)와 스크립트가 정확한 자료형을 받을 때(`--json`) 쓴다. 매체와 상관없이 "한 층은 펼치고 그 아래는 이름만"(`02` 0.1절)으로 보인다.

```text
adm read <주소> [<경계 안 위치>] [--depth <N|all>] [--offset N] [--limit M] [--all] [--json]
```

- **깊이**: `--depth N`은 경계 안 Entity를 N층까지 펼친다. 기본 `1`(root와 1층 자식까지 펼치고 2층부터 이름만), `0`은 root의 칸과 1층 경계 안 인스턴스의 이름만. 둘째 인자로 경계 안 위치(`Day/day-1`)를 주면 그 자리부터 같은 규칙으로 보인다(주소는 root만 갖는다, `02` 2.2절). 상류 주소(`<별칭>.<Entity>/<id>`)는 `use`로 들이지 않았어도 탐색을 위해 읽을 수 있다.
- **머리 (계산)**: `# <주소>[ › <경계 안 위치>] · <Entity> (<title>)`와 `→` 한 줄에 원본 위치(`yaml`·`markdown`은 파일, `jsonl`은 `파일:줄`, `external`은 실행한 `op get` 명령), 수정 시각(`yaml`·`markdown`만, `02` 4.2절), 보이는 깊이(`depth 1 of 2`).
- **본문 (원문 모양)**: 그 매체가 적는 모양으로 보인다(0.1절). `yaml`은 YAML, `markdown`은 frontmatter와 본문 섹션, `jsonl`·`external`은 펼친 JSON(`jsonc`)이다. 펼치지 않은 경계 안 인스턴스는 `day-2: …` 한 줄에 그 안의 칸·하위 Entity 수와 여는 명령을 주석으로 단다(YAML·markdown은 `# → 2 fields, Stop ×3 · adm read Trip/osaka-2026 Day/day-2`, `jsonl`·`external`은 `// → …`). 줄 번호는 붙이지 않는다(파일 줄 번호와 어긋나 오편집을 부른다). 접은 자리가 있으므로 본문을 그대로 파일에 옮겨 적지 않고, 고칠 자리는 머리의 원본 위치로 가서 파일을 직접 고친다.
- **가드**: 한 층에 보일 경계 안 인스턴스는 종류마다 기본 50개, 출력은 기본 32 KiB까지다. 넘으면 `→ truncated: showing Day 1-50 of 180 · next: --offset 50`처럼 밝힌다. `--offset`·`--limit`은 가장 바깥에서 펼친 층의 경계 안 인스턴스를 넘기며, 형제 경계 안 Entity가 여럿일 때 특정 종류만 넘기려면 `<경계 안 위치>`에 종류 이름 단독(`adm read Trip/osaka-2026 Day --offset 50`)을 줄 수 있다. `--all`은 가드를 푼다. 숫자는 구현에서 조정할 수 있는 기본값이다.
- **가드·머리 문구**: 경계 안 위치를 주면 첫 줄은 `# <주소> › <위치> · <root Entity> (<title>)`, 종류 이름 단독 위치는 그 종류의 인스턴스만 보인다. 깊은 층의 가드는 `→ truncated: showing Stop 1-50 of 70 in Day/day-1 · next: adm read <주소> Day/day-1/Stop --offset 50`, 32 KiB를 넘으면 줄 경계에서 자르고 연 펜스와 같은 길이로 닫은 뒤 `→ truncated: output over 32 KiB · next: --depth 0, --limit or --all`. 본문 펜스는 본문 안 가장 긴 백틱 줄보다 길게 연다. 보일 범위가 비면(끝을 넘은 `--offset`, `--limit 0`) `→ truncated: showing no Day of 60`이고 `next`를 붙이지 않는다.
- **`external`**: `op get`을 실행하고(`01` 5.6절, 3.3절) 돌려받은 정본 JSON을 같은 규칙으로 보인다. `get`이 글이면 `→ get is performed by the agent: <description>`, `skill`이면 `→ get is a Skill: <경로>/SKILL.md`(+ 설명)를 내고 종료 코드 `1`이다.
- **없는 주소**: `→ not found: Trip/osaka-2027 · adm search Trip`과 종료 코드 `1`.
- **형식 오류가 있는 인스턴스**: 읽은 만큼 보이고 머리 아래에 `→ <N> problems in this instance · adm check <주소>`를 붙인다. 선언에 없는 키나 틀린 형의 값처럼 정본에 담지 못한 값은 본문에 없으므로 이 줄이 빠짐을 알린다(`external`의 `→ op get output does not fit the declaration`과 같은 결). 파일을 아예 파싱하지 못하면 본문 없이 `→ parse error <위치> <내용> · fix the file first`와 종료 코드 `1`이다. `--json`은 문제 개수(`problems`)를 싣고, 파싱 실패는 `code`가 `parse-error`인 오류 문서다.
- `adm read`는 인스턴스만 보인다. 그 인스턴스의 불변식과 경계 밖 참조는 `adm check <주소>`가 보인다(2.5절).

`````text
# Trip/osaka-2026 · Trip (여행)
→ adm_instances/Trip/osaka-2026.yaml · modified 2026-12-14T10:22 · depth 1 of 2
```yaml
name: 오사카 가족 여행
status: planning
travelers:
  - name: 김하나
    relation: 배우자
Day:
  day-1:
    date: 2026-05-03
    plan: |
      간사이 공항 도착 후 난바로 이동.
    Stop:
      namba: …   # → 2 fields · adm read Trip/osaka-2026 Day/day-1/Stop/namba
  day-2:
    date: 2026-05-04
    Stop:
      umeda: …   # → 2 fields · adm read Trip/osaka-2026 Day/day-2/Stop/umeda
      dotonbori: … # → 3 fields · adm read Trip/osaka-2026 Day/day-2/Stop/dotonbori
```
`````

### 2.3 필드 경로와 조건 (`where`)

`spec`의 `where`(`01` 5.4절)와 `adm search --where`는 **같은 규칙**을 쓴다. 한 번 익히면 두 자리에서 같게 읽힌다.

- **필드 경로와 값 파싱**: 경로는 점으로 잇는다. root 칸 `status`, `group` 하위 칸 `travelers.name`, 경계 안 Entity의 칸 `Day.date`·`Day.Stop.place`, `choice` 보기의 하위 칸 `payment.card.last4`(보기 키가 경로에 든다). 색인의 `field_path`와 같은 표기다(`03` 2.1절). `<필드 경로> <연산> <값>`에서 `<값>`은 연산자 뒤 줄 끝까지(앞뒤 공백 제거)로 읽어 공백이 든 값도 따옴표 없이 쓴다.
- **값 비교**: `number`는 수로, `date`는 시간 순으로 비교한다. `date`는 ISO 8601 오프셋(`Z`·`+09:00`)을 허용하며, 둘 다 오프셋이 있으면 절대 시각(UTC)으로, 둘 다 오프셋이 없으면 적힌 시각대로 비교하고, 한쪽이 날짜만이면 날짜·시각 값의 적힌 날짜 부분으로 비교한다(`Day.date <= 2026-05-03`은 `2026-05-03T10:00`을 포함한다; 오프셋 있는 날짜·시각과 없는 날짜·시각은 비교 불가이며, `adm search`에서는 해당 인스턴스를 미매치로 두고 머리에 `→ <N> instances skipped (date offset mismatch)`를 알린다). `text`·`ref`는 글자 그대로 같은지만 본다(`=`·`!=`). 스칼라 필드에서 `!=`는 필드가 비어(absent) 있어도 참이다(값이 **있으면서** 다른 것만 찾으려면 `field exists`와 `field != v`를 함께 적는다; `many`의 `!= v`와 일관된다). 부분 일치는 `pattern`이 맡는다(2.4절).
- **`choice`**: `payment = card`는 고른 보기를 본다. `payment.card.last4 = 0482`는 그 보기의 하위 칸을 본다.
- **여럿을 지나는 경로 (논리 규칙)**:
  - **구조 묶음(경계 안 Entity, `group many`, 하위 칸 있는 `choice many`)**: 같은 묶음 경로 아래에 적힌 조건들은 **같은 원소 하나에서 함께 만족**한다(존재 한정 `∃e`, 중첩된 경계 안 Entity는 바깥 원소 안에서 안쪽 원소가 존재하도록 재귀 적용). 그래서 `Day.date >= 2026-05-01`과 `Day.date <= 2026-05-05`는 같은 일차가 그 범위 안에 있음을, `Payment.status = pending`과 `Payment.amount >= 1000000`은 같은 회차가 둘 다 만족함을, `payments = card`와 `payments.card.amount >= 10000`은 같은 결제 원소가 둘 다 만족함을 뜻한다(`payments != card`는 목록에 `card`가 없음). `Day.plan absent`는 `plan`이 비어 있는 일차가 하나라도 있음을, 묶음 자체의 유무는 `Day exists`·`Day absent`(또는 `travelers exists`·`travelers absent`)로 판정한다.
  - **스칼라 `many` 필드**(`text many`·`number many`·`date many`·`ref many`·하위 칸 없는 `choice many`): `= v`는 목록에 `v`가 들어 있음(`v ∈ list`, 여러 번 쓰면 모두 들어 있음), `!= v`는 목록에 `v`가 들어 있지 않음(`v ∉ list`), 같은 필드의 범위 조건(`<` `<=` `>` `>=`)은 결합해 모두 만족하는 원소가 하나라도 있음을 판정한다. `exists`·`absent`는 목록이 비어 있지 않음·비어 있음이다.
  - **전칭("모든 일차가 …")이나 서로 다른 두 원소의 비교**는 `where`로 적지 않고 `criteria` 글로만 둔다(`where`는 `criteria`의 뜻을 빠짐없이 담을 때만 쓴다, `01` 5.4절).

### 2.4 `adm search`: 조건으로 인스턴스 찾기

**관점**: 파일을 직접 훑기 어려운 횡단 조회(여러 파일, 대량 `jsonl`, 구조 조건, 역참조)를 맡는다. 결과는 어디로 가서 읽고 고칠지의 목록이다.

```text
adm search [<Entity>…] [--where <조건>]… [--spec [<Entity>.]<Spec>] [--pattern <정규식>] [--case-sensitive] [--field <경로>]
           [--ref-to <주소>] [--related-to <주소>] [--values <경로>] [--count]
           [--sort updated|id|relevance] [--offset N] [--limit M] [--all] [--json]
```

| 인자 | 하는 일 |
|---|---|
| `<Entity>…` | 찾을 Entity. 생략하면 내 닫힌 세계의 내장 파일 매체 전체(**이 모델의 내장 파일 Entity + `use`로 들인 상류 내장 파일 Entity**, `01` 6절 대칭; 들인 상류가 선언 오류면 그 상류만 건너뛰고 머리에 `→ upstream <별칭> skipped (declaration errors)`를 알린다). 들이지 않은(잠재) 상류 Entity는 `<별칭>.<Entity>`를 명시해 찾는다(상류 색인을 직접 연다, `03` 3절) |
| `--where` | 2.3절 조건. 여러 번 주면 모두 만족(AND). 여러·전체 Entity를 찾을 때 대상 중 하나 이상에 그 필드 경로가 있으면 미선언 Entity는 미매치(`absent` 포함), 어느 대상 Entity에도 없으면 오류(종료 코드 `2`). 값이 대상 Entity마다 다르게 해석되면(같은 경로의 `choice` 보기나 자료형이 다름) 그 값을 받지 못하는 Entity는 미매치이고, 어느 대상에서도 받지 못하는 값이어야 오류다 |
| `--spec` | 그 Specification의 `where`로 찾는다. `<Entity>`를 하나 주었거나 모델 안에서 유일하면 `<Spec>`, 여러 Entity에 같은 이름이 있으면 `<Entity>.<Spec>`(상류는 `<별칭>.<Entity>.<Spec>`, 이 모델 `use` 블록에 더한 `spec`과 상류 본래 `spec` 모두 찾음). 모호하면 오류(종료 코드 `2`). `where`가 없으면 찾지 않고 `→ <Spec> has no where: judge by criteria: <criteria>`와 종료 코드 `1` |
| `--pattern` | 정본의 모든 리프 값과 `id`(`text`·`id`·`ref`·`choice` 키·`date`·`number`, 선언 `title` 제외)에서 정규식으로 찾는다(대소문자 무시, `--case-sensitive`로 구분). `--field`로 특정 칸만 좁힌다. 문법은 RE2 계열(Rust `regex`)이다. 전후방 탐색·역참조가 없는 대신 어떤 패턴도 선형 시간에 끝난다 |
| `--ref-to` | 그 주소를 가리키는 인스턴스(역참조). 상류 주소(`<별칭>.<Entity>/<id>`)를 주면 이 모델 안의 참조뿐 아니라 `use`로 들인 같은 상류의 내장 파일 Entity 안 참조도 함께 찾는다. 이 대상을 `ref`로 선언한 `external` Entity가 있으면 `→ incoming refs from external Entity <X> are not indexed`를 함께 알린다 |
| `--related-to` | 그 주소를 가리키거나 그 주소가 가리키는 인스턴스(한 걸음 양방향). 대상이 `external`이면 나가는 `ref`는 알 수 없으므로 들어오는 `ref`와 안내만 낸다. 대상이 상류 내장 파일 Entity이면 나가는 `ref`는 상류 색인에서 읽어 상류 출처를 밝혀 낸다 |
| `--values` | `--where`·`--pattern` 등 필터를 거친 결과에서 그 경로의 값과 건수를 많은 순(동률은 값 오름차순)으로 낸다(`many`는 원소별 집계, 값 없음 제외, 대상 Entity 중 어디에도 없는 경로나 값 칸이 아닌 경로(경계 안 Entity 이름 `Day` 등)면 종료 코드 `2`). `--count`와 함께 쓸 수 없다(종료 코드 `2`) |
| `--count` | 필터를 거친 건수만 낸다(`--values`와 함께 쓸 수 없다, 종료 코드 `2`) |

- **결과 한 줄 (계산)**: `<주소>[ › <경계 안 위치>] · <원본 위치>`(`jsonl`은 `파일:줄`). 그 아래에 근거를 들여 쓴다. `--where`면 조건에 쓴 칸의 값, `--pattern`이면 맞은 칸과 앞뒤 글이다. 에이전트가 결과를 다시 열지 않고도 맞게 걸렸는지 볼 수 있다.
  - **근거 줄의 모양**: 맞은 원소 안의 칸은 `<위치> › <칸>: <값>`, 비어 있으면 `(absent)`, `pattern`은 앞뒤 30자(`…`로 자르고 줄바꿈은 `⏎`), `--ref-to`는 가리키는 칸과 주소, `--related-to`의 나가는 쪽은 `← <주소> <칸>`. `--values`는 `→ values of <경로> in <N> matches`와 `- <값> · <건수>`, `--count`는 `→ <N> matches`. 파싱하지 못한 파일은 결과에 서지 않는다(`→ … not indexed`로만 센다).
  - **오류 갈래**: `where` 없는 Specification은 `spec-without-where`(종료 코드 `1`), 모호한 이름·없는 경로·틀린 값은 `invalid-argument`(종료 코드 `2`)다.
- **정렬**: `--pattern`이 있으면 `relevance`, 없으면 `updated`(최근 수정 순)가 기본이다. `jsonl`은 인스턴스별 수정 시각이 없으므로(`02` 4.2절) `updated`에서 시각을 가진 결과 뒤에 줄 번호가 큰 순(나중에 덧붙인 순)으로 온다. `id`는 이름순이다.
- **가드**: 기본 20건. 머리에 `→ 134 matches · showing 1-20 · next: --offset 20`.
- **미색인·건너뜀 알림**: 파싱 오류로 색인하지 못한 파일·줄이 있으면 머리에 `→ 2 not indexed (parse errors) · run adm check`를 두고(파일 하나 또는 `jsonl` 줄 하나를 한 건으로 센다, `03` 2.3절), `date` 오프셋 유무 불일치로 비교할 수 없는 인스턴스가 있으면 `→ 1 instances skipped (date offset mismatch)`를 함께 알려 거짓 완전성을 막는다.
- **`external`**: adm이 내부를 읽지 않으므로 찾지 않는다. `→ Expense is external: use its Repository ops (adm model Expense)`로 안내한다.

### 2.5 `adm check`: 형식 검사와 단건 확인

**관점**: 기계는 형식만 검사하고 뜻은 에이전트가 판단한다(`00` 원리 2). 전체 검사는 고칠 목록을, 단건 검사는 한 묶음 일을 마치고 넘어가기 전의 확인 자료를 준다(`03` 4절).

```text
adm check [<주소>] [--check-external] [--all] [--json]
```

- **전체 검사**: `03` 4.1절의 세 계층 순서로 문제를 한 줄씩 낸다. `error|warning <파일>:<줄>[:<칸>] <code> <message>`이며(값의 형·보기·참조 문제는 그 값이 놓인 위치, 빠진 값은 그 값을 담을 칸이나 인스턴스의 위치) `code`는 안정된 영어 kebab-case(`ref-missing`·`required-missing`·`undeclared-key` 등)라 스크립트가 거를 수 있다. 끝에 `→ 3 errors, 1 warning`(문제가 없어도 `→ 0 errors, 0 warnings`). 선언 오류가 있으면 인스턴스 계층은 건너뛰었음을 `→ instance checks skipped: declaration errors`로 밝힌다. 텍스트는 200건까지 싣고 `→ truncated: showing 1-200 of <N> problems · next: --all`로 밝힌다(끝줄 개수와 `--json`은 전체).
- **안정 코드** (목록의 정본은 구현의 `diag::codes`): 상류 선언의 문제는 상류 위치(`<upstream 위치>/.adm/model.adm`)로 싣는다.
  - 외부 저장소(`--check-external`·외부 단건): `external-get-failed`, 경고 `external-get-skipped`.
  - `adm import`: `id-exists`, `medium-unfit`(그 밖은 3계층 코드를 입력 위치로 쓴다).
  - 2계층: `undeclared-entry`, 경고 `orphan-attachment`. 3계층: `parse-error`·`duplicate-key`·`markdown-structure`, 이름 `id-invalid`·`id-duplicate`, 값 `undeclared-key`·`required-missing`·`type-mismatch`·`choice-unknown`, 참조 `ref-invalid`·`ref-missing`·`upstream-unavailable`, 경고 `ref-unchecked`(상류의 상류).
  - 1계층: `syntax-error`, 개수·충돌 `slot-missing`·`slot-duplicate`·`slot-conflict`, `root-only-item`, `name-duplicate`, `reserved-key`, 참조 `ref-target-unknown`·`ref-target-not-root`·`ref-target-not-used`·`ref-cycle`, 원칙 `policy-unknown`·`policy-unused`, 저장소 `path-invalid`·`path-overlap`·`body-invalid`·`run-command-missing`, `skill-invalid`, 상류 `upstream-invalid`·`use-target-unknown`·`use-block-invalid`, `where-invalid`. 경고 `text-leading-quote`·`activity-description-long`.
- **단건 검사 `adm check <주소>`**: 그 인스턴스의 형식·`ref` 문제와 함께 두 가지를 보인다. 에이전트가 뜻으로 확인할 `## Invariants`(root 블록의 `invariant` 줄 원문)와 `## References`(그 인스턴스의 `outgoing`·`incoming` 주소와 원본 위치)다. 인스턴스를 고친 뒤 정합성을 살피고 맞추는 데 필요한 자료가 한 화면에 모인다. 이 Entity를 `ref`로 선언한 `external` Entity가 있으면 `→ incoming refs from external Entity <X> are not indexed`를 함께 알린다. 상류 주소(`<별칭>.<Entity>/<id>`)를 넘기면 상류 선언 기준으로 검사하고 상류 `invariant`와 이 모델 안 `incoming`을 보인다(상류가 또 다른 상류를 가리키는 `ref`는 비전이이므로 존재 검사를 건너뛰고 미확인임을 알린다).
- **단건 출력의 모양**: 머리 `# <주소> · <Entity> (<title>)`와 `→ <원본 위치>`, 문제 줄과 끝줄, `## Invariants`(invariant마다 `<파일>:<줄>`과 원문 블록, 없으면 `→ no invariants declared`), `## References`(`outgoing` `- <칸> → <주소> · <대상 위치>`, `incoming` `- <주소> › <칸> · <파일>:<줄>`, 경계 안이면 `<위치> › <칸>`, 없으면 `→ none`). 없는 주소는 `→ not found: <주소> · adm search <Entity>`와 종료 코드 `1`.
- **`--check-external`**: `external`을 가리키는 `ref`마다 `op get`을 실행해 살아 있는지와 출력 모양을 본다(`03` 4.3절).
- 종료 코드는 1~3계층 어느 오류가 하나라도 있으면(선언 문법 오류 포함) `1`, 경고만 있으면 `0`이다(0.3절).

---

## 3. 개정·적재·활동 실행

### 3.1 `adm impact`: 고치기 전에 영향 범위 보기

**관점**: 모델을 고치면 이미 적힌 것의 뜻이 함께 바뀐다(`00` 공리 5). 이름을 바꾸거나 칸·보기를 지우기 전에 어디가 따라 바뀌어야 하는지를 본다. adm은 이름을 대신 바꿔 주지 않는다. 고치는 일은 에이전트가 표준 도구로 한다(adm은 쓰기 길목에 서지 않는다, `00` 원리 1).

```text
adm impact <대상> [--all] [--json]
```

- **대상**: Entity(`LodgingBooking`), 경계 안 Entity(`Trip.Day`), 칸 경로(`LodgingBooking.amount`, `Trip.Day.date`), 보기(`LodgingBooking.status.cancelled`), Entity 안 Policy(`LodgingBooking.FreeCancelOnly`), Specification(`LodgingBooking.FreeCancel`), 메서드(`LodgingBooking.cancel`), 저장소 `op`(`Email.list`), 모델 수준 Policy, Service, 상류 별칭(`home.`, `adm model`과 같은 마침표 표기), 들인 상류 요소(`home.Email`, `home.NoPlainSecret`), 인스턴스 주소(`LodgingBooking/namba-hotel`, 상류 인스턴스는 `home.Email/abc123`).
- **보이는 것**:
  - **선언의 구조적 언급**: `ref` 자료형, `use` 줄, `body` 목록, `spec`의 `where` 경로 등을 `파일:줄`과 함께.
  - **인스턴스**: 로컬 선언 오류가 있으면 싣지 않고 `→ instance data skipped: declaration errors`를 밝힌다(`03` 0절). 그 밖에는 그 칸·보기 값을 가진 인스턴스 수와 주소, 그 Entity를 가리키는 `ref`의 수와 주소(가드 적용). 별칭이면 그 별칭을 적은 `ref` 값 전부. 인스턴스 주소면 이 모델의 인스턴스에 적힌, 그 주소를 가리키는 `ref`만 보인다(자기 색인). 상류의 색인과 `op get`은 열지 않고 대상 인스턴스가 있는지도 보지 않으므로, 이미 지운 인스턴스를 가리키는 `ref`도 찾는다. 그 주소를 가리킬 수 있는 이 모델의 `external` Entity는 `→ incoming refs from external Entity <E> are not indexed`로 밝힌다.
  - **글 속 언급 (후보)**: 선언의 글과 `SKILL.md`에서 그 키와 `title`이 나오는 자리. 글자 일치라 거짓 양성이 있을 수 있어 `candidates`로 갈라 보인다(글 속에 별도 링크 문법을 두지 않는 대신이다).
- 이 모델을 상류로 등록한 다른 모델은 adm이 모른다. 상류 쪽 모델에서 부르면 `→ models that use this one as upstream are not known to adm`를 밝힌다(`01` 6절).
- **출력의 모양**: `# impact of <대상> (<title>) · <종류>`, 위 안내 줄, `## Declarations`(`- <파일>:<줄> \`<원문 줄>\``), `## Instances`(`→ <N> instances of <Entity>`·`references to <대상>`·`instances with <경로>`·`instances choosing <경로> = <보기>`·`ref values written with <별칭>.`와 주소 줄, 20개 가드), `## Text mentions (candidates)`(선언의 글 칸과 이 모델 Skill의 `SKILL.md`에서 키를 낱말로, `title`을 글자로 찾은 줄. 인스턴스 주소는 주소를 낱말로만 찾는다). 없는 대상은 `→ no element <대상> · adm brief`(종료 코드 `1`).

### 3.2 `adm export` · `adm import`: 정본 JSONL로 옮기고 들이기

**관점**: 매체 전환과 검증 일괄 적재만 맡는다(`02` 6.2절). 일상 쓰기는 표준 도구로 한다(`02` 0절).

```text
adm export <Entity> [--out <파일>]
adm import <Entity> [<파일>|-] [--dry-run] [--json]
```

- **`adm export`**: 지금 선언 기준으로 그 Entity의 모든 인스턴스를 정본 JSONL(`02` 3.3절, 최상위 `"id"` 포함)로 표준 출력이나 파일에 낸다. 내장 파일 매체만 받는다(`external`은 `→ external: export through its own store`와 종료 코드 `2`).
- **`adm import`**: 정본 JSONL을 지금 선언의 매체 규격으로 적는다(`yaml`·`markdown`은 파일, `jsonl`은 덧붙이기).
  - **전부 아니면 아무것도**: 모든 줄을 먼저 지금 선언에 대 보고(형식, `required`, 입력 안 중복 `id`, `ref` 대상 존재 — 같은 묶음 안의 주소도 대상으로 치고 `external` 대상은 기본 `adm check`와 같이 주소 형식과 Entity 종류만 본다) 하나라도 틀리면 아무것도 쓰지 않고 `<입력>:<줄> <code> <message>`로 낸다.
  - 이미 있는 `id`는 거부한다(덮어쓰기 없음). 있음은 색인이 아니라 디스크로 판정한다. `yaml`·`markdown`은 `<id>` 파일이 있으면 파싱 여부와 상관없이 있음이고, `jsonl`은 쓸 파일을 끝까지 읽어 판정한다. 쓸 `jsonl` 파일을 온전히 읽지 못하면(UTF-8이 아님, 파싱하지 못한 줄) 아무것도 쓰지 않고 그 파일의 문제를 `parse-error`로 낸다.
  - **쓰기**: 모든 파일을 임시 파일로 먼저 쓰고 이름을 바꿔 들인다. 이름을 바꾸기 전에 실패하면 아무것도 바뀌지 않는다.
  - `--dry-run`은 검사만 한다.
  - 부속 폴더(`<id>/`)는 건드리지 않는다. 기본 위치에서는 매체가 바뀌어도 같은 자리라 그대로 이어진다(`02` 1.4절).
- **출력**: 문제는 `<입력>:<줄> <code> <message>`, 끝줄은 `→ <N> errors: nothing imported`·`→ <N> instances checked: ready to import (dry run)`·`→ imported <N> instances into <자리>`. 입력을 생략하면 표준 입력을 읽는다. 이미 있는 `id`는 `id-exists`, 매체에 그대로 담을 수 없는 값은 `medium-unfit`이다. `adm export`는 이름순으로 내고, 그 Entity 파일에 형식 오류가 있으면 `export-blocked`(종료 코드 `1`)로 멈춘다.
- **전환 중의 옛 파일**: `yaml` → `jsonl`처럼 옮기면 import 뒤 옛 파일이 새 선언의 닫힌 자리에 남는다. import는 이것 때문에 거부하지 않으며, 끝에 `→ old files remain: adm_instances/Trip/*.yaml · remove them, then run adm check`로 안내한다(`02` 6.2절 4단계).

### 3.3 `adm run`과 `run` 실행 규약

**관점**: `op`·`method`·`service`의 `run` 명령은 모델이 선언한 실행 창구다. 셸 없이 직접 실행해 주입 위험과 환경 편차를 줄이고, 선언한 모델 루트와 `ADM_ROOT`를 자동으로 맞춰 어느 위치에서 불러도 같게 동작하게 한다.

```text
adm run [--json] <대상> [--] [인자…]
# 대상: <Entity>.<op|method> · <service>
# 상류: <별칭>.<Entity>.<op|method> · <별칭>.<service>
```
- `--json`은 `<대상>` 앞에 두고, `<대상>`(또는 바로 뒤의 `--` 하나) 뒤의 인자는 `adm` 플래그로 해석하지 않고 하위 명령에 그대로 넘긴다.

- **토큰화**: 선언의 `run <명령>`은 셸 없이 실행한다. 명령 글은 공백으로 가르고 따옴표(`'…'`·`"…"`)만 묶음으로 본다. 변수 확장·파이프·리다이렉트는 없다. 부를 때 준 인자는 다시 가르지 않고 그대로 뒤에 붙인다.
- **실행 환경**: 실행 위치는 그 활동을 선언한 모델의 루트다(상류 요소의 `run`은 상류 루트, 이 모델의 `use <별칭>.<Entity>` 블록에 더한 `method`의 `run`은 이 모델 루트, `01` 5.5절). 환경변수는 물려받고 `ADM_ROOT`를 그 선언한 모델의 루트로 맞춘다. 그래서 스크립트 안에서 다시 부르는 `adm`도 같은 모델을 본다.
- **직접 실행 vs 엔진 가드**:
  - **CLI 직접 `adm run` (`--json` 없음)**: 표준 입출력·표준 오류를 그대로 잇고(스트리밍, 시간·출력 강제 중단 없음) 하위 명령의 종료 코드를 그대로 돌려준다. 출력에 `cwd` 찾기 안내 줄을 붙이지 않는다.
  - **엔진이 출력을 파싱·포장하는 자리**(`adm read`·`adm check`가 부르는 `op get`, `adm run --json`, `adm serve`의 `run`): 메모리와 호스트 응답을 보호하기 위해 시간 제한 기본 30초, 표준 출력 기본 1 MiB 가드를 건다. 넘으면 하위 명령이 띄운 자손 프로세스까지(프로세스 그룹) 끊고 오류다. 하위 명령이 끝난 뒤 출력 파이프를 쥔 자손을 기다리지 않는다. `adm run --json`과 `adm serve`는 `{root, anchor, exit_code, stdout, stderr}` 구조로 감싸 낸다.
- **`op get`의 약속**: `adm read`·`adm check`가 부르는 `op get`은 표준 출력에 정본 형태의 JSON 객체 하나(최상위 `"id"`는 없어도 되고, 있으면 요청한 이름과 같아야 한다)를 낸다. **없는 대상은 `null`을 내고 종료 코드 `0`**이다. 0이 아닌 종료 코드는 실행 오류다. 그래서 `adm read`·`adm check`가 "없음"과 "실행 실패"를 가른다. `adm run <Entity>.get <이름>`으로 직접 부르면 다른 활동과 같이 출력을 검사 없이 그대로 흘려보낸다.
- **상류 요소 실행**: 상류의 `op`·`method`·`service`는 `use`로 들이지 않았어도 탐색·실행을 위해 부를 수 있다.
- **실행할 수 없는 활동 (글·스킬)**: `run`이 없는 활동을 `adm run`으로 부르면 글은 `→ performed by the agent: <description>`, 스킬은 `→ skill: <경로>/SKILL.md`(+ 설명)를 내고 종료 코드 `1`(`agent-activity`)이다.
- **오류 갈래**: 없는 대상은 `invalid-argument`(종료 코드 `2`), 실행 실패·가드·`op get` 약속 위반은 표준 오류의 `error run-failed <까닭>`(종료 코드 `1`), 글·스킬 활동은 `agent-activity`(종료 코드 `1`)다. `adm read`의 외부 인스턴스는 머리에 `→ op get: <명령> <id>`, `null`이면 `→ not found: <주소> · op get returned null`이다. 칸을 선언한 `get` 출력의 문제는 `op get <주소>:<줄>:<칸>` 위치로 낸다(`read`는 `→ op get output does not fit the declaration: N problems · adm check <주소>`만 알린다). `"id"`가 다르면 `id-invalid`, 단건 검사의 비-`run` `get`은 경고 `external-get-skipped`, `--check-external`의 `null`은 그 `ref` 자리의 `ref-missing`, 실행 실패는 `external-get-failed`다.

---

## 4. 기계·호스트 소비자

**관점**: 호스트와 바깥 앱은 텍스트 출력을 긁지 않고 구조 데이터를 받는다. 에이전트가 보는 텍스트와 기계가 받는 JSON은 같은 계산에서 나온 두 모양이다(`00` 4절 여섯째 보장).

- **`--json`과 임베딩은 같은 데이터다**: 코어 크레이트의 함수와 `adm serve`의 메서드는 CLI 명령과 일대일이고, 돌려주는 구조는 그 명령의 `--json`과 같다. 임베딩은 모델 루트를 인자로 받는다(1.5절, `05` 1절).
- **`--json`의 모양**: 키는 영어 snake_case. 늘 `root`와 `anchor`(`ADM_ROOT`·`cwd`·임베딩 호출은 `explicit`)를 싣는다. 선언 조각은 원문 글(`source`)과 위치(`span`)로, 계산한 것은 구조 필드로 싣는다(아래 구조 필드 원칙). 인스턴스 값은 정본 형태를 선언된 자료형대로(`02` 4.1절) `data`에 싣고, 펼치지 않은 경계 안 인스턴스는 필드 이름 충돌을 막기 위해 본문 안이 아니라 별도 `collapsed` 맵(`{"Day/day-2": {"fields": 1, "children": {"Stop": 3}}}`)으로 싣는다.
- **`adm ir`**: 모델 전체를 해석한 표준 모델 데이터(IR)다. `--json`이 없어도 JSON 문서 하나를 내며(`cwd` 찾기 안내 줄 대신 `root`·`anchor`), 로컬 선언 오류가 있으면 best-effort IR에 `declaration_errors`를 싣는다. 요소마다 키·`title`·글 칸·자료형·자리(역할)·원문 위치, 해석된 결과(`path`, `use`가 가리키는 대상, 걸린 원칙, 상류 요약)를 담는다. 웹뷰·전용 앱은 이것으로 모델 화면을 그린다.
- **구조 필드 원칙**: 호스트가 텍스트를 긁지 않아도 되도록 모든 명령(`brief`·`model`·`read`·`search`·`check`·`impact`·`import`·`run`·`ir`)의 `--json`과 `adm serve` 결과는 아래 넷을 지킨다.
  1. **위치는 객체다**: 선언 위치는 `span`(`file`·`start_line`·`end_line`), 인스턴스·파일 위치는 `{file, line, column?}`이다. `파일:줄` 문자열로 싣지 않는다.
  2. **계산한 사실은 타입이다**: 종류·상태는 스키마에 열거한 enum, 목록은 배열, 참거짓은 bool, 수는 수다. 원칙이 걸린 범위(`scope`), 상류 요소를 들였는지(`used`), `path`를 적었는지(`place_declared`), 참조 대상의 상태, `impact` 묶음의 종류와 대상이 그 예다.
  3. **텍스트용 조립물은 싣지 않는다**: 이름·`title`·역할을 한 줄로 합친 머리, 다음 행동 안내(`→ … · adm model X`), 템플릿 설명 줄처럼 다른 필드로 다시 만들 수 있는 글은 JSON에 두지 않는다. 안내 대신 그 안내를 낳은 상태(`instance_data_skipped`, `declaration_errors` 등)를 싣는다. 다음 행동을 어떻게 보일지는 호스트가 자기 화면에 맞게 정한다.
  4. **사람이 읽는 문자열은 셋뿐이다**: 업무의 말(선언의 `title`·`summary`·`description` 등 글 칸과 인스턴스 값), 선언 원문(`source`), 오류·진단의 `message`다. 복사해 쓰라고 만든 문서(`adm model`의 인스턴스 양식 `template.text`)는 그 자체가 결과라 예외다.
  - 텍스트 출력은 같은 필드에서 문장을 조립한다. 그래서 텍스트에 보이는 계산 사실은 모두 JSON 필드에도 있다.
- **판 관리**: IR은 `ir_version`(유의적 버전)을 싣는다. 같은 주 판 안에서는 필드를 더하기만 하고 바꾸거나 빼지 않는다. 각 명령의 `--json`과 `adm serve` 결과도 첫 공개 판부터 같은 규칙을 따르며, 주 판은 `adm` 버전의 주 판이다. 첫 공개 전에는 자유롭게 바꾼다.
- **스키마의 정본은 구현 타입이다**: IR과 각 명령 `--json`의 JSON Schema는 구현의 타입에서 생성해 저장소 안 `schemas/*.json`으로 함께 낸다(테스트가 구현 타입과 생성 파일의 일치를 검증한다). 스펙은 필드 목록을 옮겨 적지 않고 원칙과 예시만 둔다. 손으로 쓴 스키마나 스펙 속 필드 목록은 코드와 갈라지기 때문이다.
- **타입 생성은 JSON Schema까지**: `adm ir --instance-schema <Entity>`는 그 Entity 정본 형태의 JSON Schema(Draft 2020-12, 닫힌 객체에 `additionalProperties: false`, `title`·`description`을 표준 키워드로 함께 실음)를 낸다. 출력은 스키마 문서 하나이며(`root`·`anchor`로 포장하지 않는다), `"id"`는 정본 형태가 아니라 들지 않는다. `choice`는 `oneOf`, `ref`·`date`는 `pattern`, `many`는 `minItems: 1`의 배열, 경계 안 Entity는 이름을 키로 한 객체다. 저장소의 `schemas/`에는 IR과 보고서마다 하나씩(`ir`·`brief`·`model`·`read`·`search`·`check`·`impact`·`import`·`run`·`error`) 둔다. TypeScript 등 언어별 타입은 JSON Schema를 받는 표준 도구로 만든다. 언어별 생성기를 코어에 두지 않는다(`00` 원리 5·8, 스펙·IR은 언어 중립).
