# 01. 모델과 `.adm` 선언 언어

모델 선언을 적는 전용 문법 `.adm`을 정한다.
- 요소를 어떻게 세우고 어디에 둘지의 판단은 모델링 가이드가 맡고, 이 문서는 **무엇을 어떻게 적는가**를 정한다.
- 1~7절은 문법을 뜻과 관점으로 설명하고, 8절은 파서가 그대로 따르는 형식 문법이다. 둘이 어긋나면 고쳐서 맞춘다.

---

## 1. 설계 기준

문법은 `00-overview.md`의 원리에서 연역하며, 갈림길에서는 **에이전트가 외울 규칙이 가장 적은 쪽**을 고른다(`00` 원리 5).

- **글은 그냥 적는다**: 선언의 대부분은 자연어다. 따옴표·이스케이프 없이 적는다.
- **자리가 역할이다**: 등록·역할 키워드 없이, 어디에 적었는가로 역할이 정해진다.
- **로직을 적을 수 없다**: 식·함수·조건문이 없다. 선언은 실행되지 않는다.
- **한 가지는 한 가지로 적는다**: 축약형·대체 표기를 두지 않는다.

---

## 2. 모델 루트와 선언 파일

**관점**: 선언과 내장 파일 인스턴스가 한 몸(단일 운명 단위)으로 움직여야 버전 관리와 정합성 기준이 갈라지지 않는다. 모델 선언을 한 파일(`.adm/model.adm`)에 모아 `import`와 파일 분할 규칙을 없애고, 모든 상대 경로의 기준을 모델 루트 하나로 통일한다(`00` 원리 5·8).

- **모델 루트**: `.adm/` 폴더가 있는 폴더가 모델 루트다. `.adm/` 폴더가 모델 루트의 표지다.
- **자기 모델**: 에이전트 세션이 맡은 모델 하나다. 환경변수 `ADM_ROOT`가 있으면 그 경로의 모델 루트를 자기 모델로 삼고, 없으면 `cwd`에서 위로 올라가며 처음 만나는 모델 루트를 삼는다. `ADM_ROOT`가 가리키는 곳에 `.adm/`이 없으면 오류이며 찾기로 넘어가지 않는다. `.adm/`을 들여다보지 못하면(권한 거부, 샌드박스) 없다고 보지 않고 읽기 오류로 내며, `cwd` 찾기도 그 자리에서 멈춘다. 세션 시작 때 `ADM_ROOT`를 정하는 길은 `04` 문서가 정한다.
  - 자기 모델은 명령을 부른 자리가 아니라 세션이 맡은 업무가 정한다. 그래서 에이전트가 세션 안에서 다른 모델 루트(자기 `.adm/`을 가진 코드 저장소 등) 안으로 들어가도 자기 모델을 잃지 않고, 그 모델은 6절의 외부 모델로만 만난다.
  - 더 위의 모델 루트는 상속하지 않는다(다른 모델은 6절의 외부 모델로만 잇는다).
- **선언 파일**: 모델 선언은 `.adm/model.adm` **한 파일**에 둔다. 한 파일이므로 `import`가 없고 맨 이름이 곧 참조다.
- **닫힌 자리**: 모델 루트 안에서 adm이 직접 읽고 검사하는 자리는 `.adm/` 폴더, 인스턴스 기본 위치 `adm_instances/`, 내장 파일 매체 `repository`의 `path`가 전부이며, 그 밖의 폴더·파일은 열린 세계다. 닫힌 세계의 경계는 이 물리적 자리가 아니라 모델이다(`00` 원리 1). `external` 저장소의 인스턴스도 모델이 선언한 대상이라 닫힌 세계에 속하며, adm은 그 내부를 직접 읽지 않고 `repository` 약속으로 만난다.
  ```text
  <모델 루트>/
    .adm/
      model.adm          # 모델 선언 (유일)
      skills/…           # Skill 패키지 (관례)
      scripts/…          # 단독 run 스크립트 (관례)
      index.db           # 순수 파생 색인 (03 문서)
    adm_instances/…      # 인스턴스 기본 위치 (02 문서)
    …                    # 열린 세계: 업무 폴더·파일은 무엇이든
  ```
- **첫 블록은 모델의 정체**다.
  ```text
  model travel-planner (여행 플래너) {
    summary 사용자의 여행 일정, 숙소·항공 예약, 예산과 동선을 관리한다.
    upstream home ~/AgentHome
    policy ConfirmBeforePay (결제 전 확인) { … }   # 모델 전체 원칙 (5.3)
  }
  ```
  `summary`는 한 줄이다. 이 모델을 외부 모델로 등록한 쪽의 브리프에 그대로 실린다.
- **이름에 쓰는 글자**: 영문·숫자·`_`·`-`. 대소문자 관례(Entity는 PascalCase, 필드는 snake_case 등)는 모델링 가이드가 안내하며 검사하지 않는다.
- **이름의 유일 범위**: root Entity·Service와 모델 수준 Policy(`model` 블록 안·최상위 공유)의 이름은 모델 안에서 유일하다. 내장 파일 매체 root Entity 이름은 파일·폴더 이름으로 그대로 쓰이므로 macOS 등 대소문자 비구분 파일시스템의 충돌을 막기 위해 대소문자 무시 기준으로도 유일해야 한다. Entity 안의 이름(필드·Entity 안 `policy`·Specification·메서드·`repository` `op`·경계 안 Entity)은 그 Entity 블록 안에서 유일하다(`use <별칭>.<Entity>` 블록 안의 `policy`·`spec`·`method`도 그 블록 안에서 유일하며 상류 Entity의 것과 겹치지 않는다). 같은 Entity 안에서 같은 대상을 두 번 `use`하거나 `ref` 후보에 같은 대상을 두 번 적는 것도 `name-duplicate`다.
- **Skill 경로**: `skill` 뒤의 경로는 **모델 루트 기준** 상대 경로로 적는다(예: `skill .adm/skills/lodging-booking/cancel`). Skill 패키지는 `.adm/skills/` 아래에 두는 것이 관례이며, 가리킨 경로의 존재와 모델 루트 안에 있음(절대 경로·`..`로 모델 루트 이탈 금지)을 검사한다. `adm`의 모든 상대 경로(`path`·`run`·`upstream`·`skill`·부속 파일 값)는 모델 루트를 유일한 기준으로 삼는다.
- **브리프 순서**: 브리프의 지도에는 최상위 대상과 활동(root Entity·Service, `use`로 들인 외부 Entity·Service 포함)을 **적은 순서대로** 싣는다. 목차나 정렬 규칙을 따로 두지 않는다. 최상위 공유 Policy는 지도에 싣지 않는다(`04` 1절).

---

## 3. 어휘 규칙

**관점**: 선언의 대부분은 에이전트가 읽고 판단하는 자연어다(`00` 원리 2). 따옴표와 이스케이프 부담을 없애고 `(title)`을 이름 있는 요소의 표지로 삼아 예약어를 최소화한다(`00` 원리 5).

| 규칙 | 모양 |
|---|---|
| **주석** | 줄 맨 앞 `#`부터 줄 끝까지. 글 중간의 `#`은 글이다 |
| **글 칸** | `<칸> <글>` — 따옴표 없이 줄 끝까지 |
| **여러 줄 글** | `<칸> """` 다음 줄부터 닫는 `"""`까지. 닫는 `"""`의 들여쓰기를 기준으로 앞 공백을 걷어 낸다 |
| **되풀이 칸** | `invariant`·`use`·`upstream`은 한 줄에 하나씩, 여러 번 적으면 목록이다 |
| **이름 칸** | `<칸> <이름> <이름> …` — 공백으로 가른다 (`body`) |
| **이름 있는 것** | `<키워드> <이름> (<title>)` 뒤에 블록. 필드는 키워드 없이 `<키> (<title>) <타입>`, `choice` 보기는 키워드·타입 없이 `<키> (<title>)` |
| **블록** | 여는 `{`는 헤더 줄 끝에, 닫는 `}`는 홀로 한 줄에 둔다. 한 줄 블록은 없다 |

- `(title)`은 모든 이름 있는 것에 필수이며, "이름 있는 것"을 알아보는 표지를 겸한다. 그래서 필드 키가 `summary`여도 칸과 부딪히지 않는다. `(title)` 안에 괄호가 들어가면(`금액 (KRW)`) 괄호 짝을 맞춰 읽는다.
- 파서는 글이 `"`나 `:`로 시작하면 경고한다(다른 문법의 버릇이 글에 섞이는 것을 잡는다).

---

## 4. 자리가 정하는 역할

**관점**: 별도의 스코프·등록 키워드(`applies_to`, `global` 등)를 두는 대신 블록 안팎의 배치만으로 역할과 시야를 드러낸다(`00` 원리 5·8). 선언을 눈으로 읽는 구조와 `adm`이 적용하는 범위가 일치한다.

| 적은 자리 | 역할 |
|---|---|
| 최상위 `entity` | Aggregate root |
| `entity` 안의 `entity` | 경계 안 Entity (부모와 매체·수명을 같이한다) |
| `model` 블록 안의 `policy` | 모델 전체 원칙 |
| `entity` 안의 `policy` | 그 Aggregate의 원칙 |
| 최상위 `policy` | 공유 원칙: Entity가 `use`로 들일 때 그 Entity에 걸린다 |
| `entity` 안의 `use <Policy>` | 공유 원칙(외부 모델의 것은 `<별칭>.<Policy>`)을 이 Entity에 건다 |
| `entity` 안의 `spec` / `method` | 그 Entity의 Specification / 메서드 |
| 최상위 `service` | 독립 Service |
| 최상위 `use` | 외부 요소를 들여 이 모델의 최상위 요소로 삼음 (6절) |
| `repository` 안의 `op` | 저장소 조회·접근 항목 |
| `choice` 필드 블록 안의 `<키> (<title>)` | 보기 |
| 보기 블록 안의 필드 | 그 보기를 골랐을 때만 적는 하위 필드 |

---

## 5. 요소별 선언

모델은 아래 열 요소로 이루어진다. 요소를 어떻게 세우고 어디에 둘지의 판단은 모델링 가이드가 안내한다.

| 요소 | 뜻 | 적는 자리 |
|---|---|---|
| Entity | 동일성으로 이어지는 업무 대상의 종류. 인스턴스를 갖는 유일한 요소 | `entity` |
| 필드(속성) | 인스턴스마다 값이 놓이는 자리 | Entity 안 `<키> (<title>) <타입>` |
| Aggregate | 반드시 함께 읽고 그 자리에서 맞추는 대상의 무리. 대표가 root | `entity` 안 `entity` |
| Repository | 이 종류의 인스턴스를 어디에 두고 어떻게 꺼내는가를 정한 매체의 접근 약속. root마다 하나 | `repository <매체>` |
| Reference | 다른 root Entity를 식별자로 가리키는 한 방향 관계 | `ref` |
| Invariant | 한 Aggregate 안에서 언제나 참이어야 하는 정합성. 문장으로만 둔다 | `invariant` |
| Policy | 업무가 선택한 원칙과 그 까닭 | `policy` |
| Specification | 한 종류의 대상이 기준에 맞는지 가리는 이름 붙은 판별 기준 | `spec` |
| 메서드 | 한 Aggregate 인스턴스에 하는 일의 방법 | `entity` 안 `method` |
| Service | 한 Entity에 갇히지 않는 활동 | 최상위 `service` |

두지 않는 것: Factory, 기본값·기계가 채우는 필드, 도메인 이벤트, `Module`, 공유 값 종류.

### 5.1 Entity

```text
entity <이름> (<title>) {
  summary <글>                       # 모든 Entity 필수
  identity <글>                      # 모든 Entity 필수
  repository <매체> [{ … }]          # root 필수 (5.6)
  <필드>…
  invariant <글>…                    # root만
  use <Policy>…                      # root만: 공유 원칙 걸기 (5.3)
  policy … / spec … / method …       # root만
  entity …                           # 경계 안 Entity
}
```

- **순서**: Entity 블록 안의 칸·필드·`invariant`·`use`·`policy`·`spec`·`method`·경계 안 Entity는 어떤 순서로 적어도 된다. 순서가 뜻을 갖는 곳은 최상위의 브리프 순서(2절)뿐이다.
- **경계 안 Entity는 정체와 속성만 갖는다**: `summary`·`identity`·필드와 그 아래 경계 안 Entity만 둔다. `repository`·`invariant`·`use`·`policy`·`spec`·`method`는 root에만 둔다. root가 Aggregate의 유일한 입구라서, 규칙과 방법이 root에 모여야 어느 길로 들어와도 함께 읽힌다. 경계 안 대상에 하는 일도 root의 메서드로 적는다(예: 여행의 "일정 다시 짜기"가 일차를 옮긴다).
- **경계 안 Entity의 개수**: 개수를 선언하지 않는다. 경계 안 인스턴스는 늘 0개 이상이다. 반드시 하나여야 하는 것은 값(`group`)으로 두거나 `invariant` 글로 적으며, 그 판단은 모델링 가이드가 안내한다(`00` 원리 8).
- **경계 안 Entity의 깊이**: 모든 매체에서 깊이에 코어 상한을 두지 않는다(`00` 원리 8). 입력 하나가 프로세스를 멈추거나 죽이지 못하게 하는 중첩 안전 상한(`04` 0.3절)은 모델링 깊이와 별개다. DDD 원칙상 대개 0~1층으로 작게 유지하며, 2층 이상이 필요해 보일 때 값(`group many`)이나 별도 root 분리로 먼저 살피는 판단은 모델링 가이드가 안내한다.
- **`summary`와 `identity`**: 둘 다 root·경계 안 구분 없이 모든 Entity에 필수다. `summary`는 무엇인지 한 줄로 말하고, root의 것은 브리프에 실린다. `identity`는 그 경계(무엇을 하나로 세고 무엇은 아닌가)와 변화 기준(어떤 변화는 고쳐 쓰고 어떤 변화면 새 대상인가)을 한 글로 말한다. 둘을 어떻게 쓰는지는 모델링 가이드가 안내한다.
- **외부 저장소(`repository external`)**: 문법상 경계 안 Entity와 `invariant`를 막지 않는다(우리가 직접 관리하는 SQLite·Postgres DB 등에서는 온전히 두고, 남이 원본을 쥔 외부 시스템에서는 두지 않는 판단은 모델링 가이드 몫이다). 필드는 선택이며 `get`이 돌려주는 모양을 적는다. 필드를 선언하지 않으면 `get` 출력이 그대로 통과하고, 필드를 선언했고 `get`이 `run`이면 `get`이 정본 형태로 투영해 내야 하며 adm이 내장 파일 매체와 같은 규칙(선언에 없는 키 오류 포함)으로 출력을 대 본다. *(출력은 매체와 상관없는 정본 형태, `02` 4.1절)*

### 5.2 필드

```text
<키> (<title>) <타입> [many] [required] [{   # many·required는 순서 없이
  description <글>
}]
```

- **뜻 칸은 `description` 하나다.** 이 자리가 무엇을 뜻하는지, 어떤 기준·출처·형식으로 적는지, 무엇을 적지 않는지를 한 글에 담는다. 무엇을 담아야 하는지는 모델링 가이드가 안내한다.
- **예약된 필드 키**: `id`는 인스턴스 식별자 자리(`jsonl` 최상위 키 등)로 예약되어 필드 키로 쓸 수 없다(`02` 2·3절).

| 타입 | 적는 법 |
|---|---|
| `text` `number` | 그대로 |
| `date` | ISO 8601 날짜 또는 날짜·시각(`2026-12-15`, `2026-12-15T10:00`). 기계가 비교·정렬·범위 조회에 쓸 때만 쓰고, 다른 말이 섞이거나 모호하면 `text` |
| `ref <Entity> [\| <Entity>…]` | 가리킬 root Entity 이름. 같은 역할의 닫힌 대상 후보가 여럿이면 `\|`로 잇는다. 자기 이름을 적으면 자기 참조, 외부 모델의 Entity는 `<별칭>.<Entity>` |
| `choice` | 블록 안에 보기 `<키> (<title>)`. 보기에 블록을 달면 그 안에 `description`과, 그 보기를 골랐을 때만 적는 하위 필드를 둘 수 있다 |
| `group` | 블록 안에 하위 필드 |

- 참·거짓은 따로 자료형을 두지 않고 보기가 둘인 `choice`로 쓴다(사용자에게 `title`로 읽히고, 갈래가 늘면 보기만 더한다).
- 만든 때·고친 때처럼 기계가 아는 값은 필드로 선언하지 않는다. adm이 정직하게 알 수 있는 값만 읽기 전용 메타데이터로 내 준다(`02` 4.2절).
- `ref`는 root Entity만 가리킨다. 같은 Aggregate 안의 경계 안 Entity도 가리키지 않는다. 종류 사이 참조(경계 안 Entity·`group`·`choice` 안의 `ref`도 속한 root의 참조로 본다)에 순환이 없어야 하며 자기 참조만 허용한다(자기 참조 인스턴스 사이의 순환은 허용한다). 순환은 서로 닿는 Entity 묶음(강결합 성분)마다 하나만 알린다.

### 5.3 Policy

```text
policy <이름> (<title>) {
  summary <글>                       # 모든 Policy 필수: 원칙을 부르는 한 줄 (상류 탐색·목록)
  rule <글>                          # 무엇을 언제 어떻게 하는지의 구체 기준
  rationale <글>                     # 까닭
}
```

원칙이 걸리는 곳은 적은 자리가 정한다.

| 자리 | 걸리는 곳 |
|---|---|
| `model` 블록 안 | 모델 전체. 브리프에 실리고, 이 모델을 외부 모델로 등록한 모델에도 늘 걸린다(6절) |
| Entity 안 | 그 Entity(Aggregate) |
| 최상위 + Entity 안 `use <이름>` | `use`한 Entity들 |

```text
policy BudgetFirst (예산 우선) {
  summary 여행 예산을 넘는 예약은 잡지 않는다.
  rule 예약을 잡기 전에 여행 예산의 남은 금액을 확인하고, 넘으면 사용자와 먼저 맞춘다.
  rationale 예약이 쌓인 뒤에 예산을 넘긴 것을 알면 취소 수수료가 든다.
}

entity LodgingBooking (숙소 예약) {
  …
  use BudgetFirst
  policy FreeCancelOnly (무료 취소 원칙) { … }
}
```

- 없는 원칙을 `use`하거나, 최상위 원칙인데 어느 Entity도 `use`하지 않으면 `adm check` 오류다.
- Entity 안 `use`가 받는 것은 이 모델의 최상위 원칙과 외부 모델의 최상위 원칙(`use home.NoPlainSecret`)이다.

### 5.4 Specification

```text
spec <이름> (<title>) {
  criteria <글>
  where {                            # 선택
    <조건>                           # 한 줄에 하나, 모두 만족(AND)
  }
}
```

- **조건**: `<필드 경로> <연산> <값>` (`=` `!=` `>` `>=` `<` `<=`) 또는 `<필드 경로> exists` / `<필드 경로> absent`. 필드 경로는 점으로 잇는다(`payment.bank`).
- `where`는 `criteria`의 뜻을 빠짐없이 담을 때만 적는다. 또는·괄호가 필요한 기준은 `criteria` 글로만 적는다.
- 필드 경로와 판정 규칙(여럿을 지나는 경로의 같은 원소 묶음 판정, 스칼라 `many` 판정, 날짜 비교)은 `adm search --where`와 같으며 `04` 2.3절이 정한다.

### 5.5 활동의 공통 모양 · 메서드 · Service

`adm`에서 이름을 붙여 선언하는 활동은 역할(자리)에 따라 `repository` 안의 **`op`**, `entity` 안의 **`method`**, 최상위의 **`service`** 셋으로 나뉘고, **수행 형태와 블록 문법은 셋이 완전히 같다.**

```text
<op|method|service> <이름> (<title>) {
  description <글>                   # 짧은 글 활동: 무엇을 언제 어떻게
}
<op|method|service> <이름> (<title>) {
  run <명령>                         # 기계 실행 활동: 단일 명령
  description <글>                   # 선택: 인자·쓰임 안내
}
<op|method|service> <이름> (<title>) {
  skill <모델 루트 기준 경로>          # 긴 절차·단계별 보조 스크립트·참고 자료
}
```

- **세 가지 수행 형태**:
  - **글 (`description`)**: 에이전트가 직접 수행하는 짧은 활동.
  - **명령 (`run` + 선택적 `description`)**: `adm run`으로 실행하는 단일 명령 활동. 언어는 상관없다. 셸 없이 실행하고 인자를 명령 뒤에 붙여 넘기며, 실행 위치와 `ADM_ROOT`는 선언한 모델의 루트 기준이다(들인 상류 요소의 `run`은 상류 모델 루트, 이 모델의 `use` 블록에 더한 `method`의 `run`은 이 모델 루트).
  - **스킬 (`skill`)**: 지침이 길거나 단계별 보조 스크립트·참고 자료가 딸린 활동. `SKILL.md`가 설명과 절차를 소유하므로 `skill`이 있는 블록에는 `run`과 `description`을 함께 적지 않는다(`slot-conflict`).
- **경로·머리말**: Skill 패키지의 `SKILL.md` 머리말에는 표준 `name`·`description`만 쓰고 `name`은 그 Skill 폴더 이름과 같아야 한다(`.adm` 선언 키와는 같을 필요가 없다). `(title)`은 `.adm` 헤더에 있다.
- **스크립트 관례**: `run`이 가리키는 단독 스크립트는 `.adm/scripts/`, `skill` 절차 안의 단계별 보조 스크립트는 `.adm/skills/<이름>/scripts/`에 둔다.
- **길이 경고**: 어느 활동(`op`·`method`·`service`)이든 `description`이 10줄을 넘으면 `adm check`가 Skill로 옮기기를 권하는 경고(`activity-description-long`)를 낸다.
- **부르는 법**: `run`이 있는 활동은 `adm run <Entity>.<op|method> [인자…]` 또는 `adm run <service> [인자…]`(상류는 `adm run <별칭>.<Entity>.<op|method>`·`adm run <별칭>.<service>`)로 실행한다. *(실행 규약은 `04` 3.3절)*

### 5.6 Repository

`Repository`는 이 종류의 인스턴스를 **어디에 두고 어떻게 꺼내는가**를 정한 매체의 접근 약속이다. root Entity마다 하나 두며, 첫 낱말이 매체다. 매체 규격은 `02-storage-and-instances.md`가 정한다.

```text
repository yaml [{
  path <모델 루트 안 상대 경로>                     # 선택: 인스턴스 폴더
}]
repository markdown {
  path <모델 루트 안 상대 경로>                     # 선택: 인스턴스 폴더
  body <필드 키>…                                 # root의 단일 text 필드(many 불가)만 본문 섹션으로 뺀다
}
repository jsonl [{
  path <모델 루트 안 상대 경로>                     # 선택: .jsonl 파일
}]
repository external {
  id <글>                                         # 필수: 식별자 표기 규약
  op get (<title>) {                              # 필수: 식별자로 되찾기 (run·글·skill)
    run <명령>
  }
}
```

어느 매체든 블록에 조회 항목(`op`)을 더할 수 있다(`repository yaml`도 블록을 달면 된다). `op`의 본문 규칙은 5.5절 활동 공통 모양과 같다.

- **`op`는 꺼내고 찾고 모으는 조회만 담는다.** 대상 하나에 하는 일(배포·취소·다시 짜기)은 메서드, 여러 대상을 엮거나 바깥 입력을 반영하는 일은 `Service`다.
- **`get`은 예약된 이름**이다. 식별자 하나를 받아 그 인스턴스를 되찾는다. 외부 저장소(`external`) Entity는 `get`이 필수다(식별자로 탐색 없이 되찾을 수 있어야 Entity로 세운다). 첫 판의 예약 `op`는 `get` 하나다.
- **`adm read`와 `op get`**: `adm read <Entity>/<id>`는 외부 저장소에서 `op get`을 실행한다. `op get`이 `run`이면 정본 JSON 출력(없으면 `null`과 종료 코드 `0`)과 엔진 가드(시간·출력 크기) 약속을 따른다(`02` 4.1절, `04` 3.3절). 접근 수단이 프로바이더에 등록된 MCP 도구 등이라 `run`이 아닌 글(`description`)이나 `skill`이면 `adm read`는 꺼내 오는 대신 그 안내를 돌려준다.
- **다른 `op` 부르기**: `run`인 `op`는 다른 활동과 똑같이 `adm run <Entity>.<op> [인자…]`(상류는 `adm run <별칭>.<Entity>.<op> [인자…]`)로 부른다. `adm model <Entity>`가 각 항목의 부르는 법과 실행 위치를 보여 준다.
- 같은 매체에 동일성이 다른 Entity가 여럿이면(메일 한 통과 대화 묶음) 저마다 자기 `get`을 둔다. 공통 수단은 같은 스크립트를 다른 인자로 가리키거나(`run python3 .adm/scripts/gmail.py thread`) `description`·`skill`에 같은 도구를 적어 나눠 쓴다. 다른 Entity의 창구를 빌려 쓰는 위임 문법은 없다.
- `run`이 있는 모든 활동(`op`·`method`·`service`)은 `adm check`가 실행 명령(첫 토큰)의 존재를 검사한다. 외부 `ref`가 살아 있는지 `get`으로 확인하는 일은 검사 옵션으로 둔다.

---

## 6. 외부 모델

**관점**: 여러 모델을 폴더 상속으로 겹치면 쓰지 않는 요소가 매 세션 시야를 채우고 이름 충돌 규칙이 복잡해진다(`00` 공리 3·원리 8). 단방향 `upstream` 등록과 `use` 단일 관문으로 잠재와 현실을 가르고, 모델 소유 개념 없이 상류 모델의 `Policy`가 쓰기 경계를 정한다.

다른 모델은 상속하지 않고 **외부 모델**로 등록한다. 등록 낱말은 `upstream`이다. DDD의 Context Map에서 이 모델이 기대는 상류 Bounded Context라는 뜻이며, 저장 매체 `external`(adm이 내부를 직접 읽지 않고 `repository` 약속으로 만나는 저장소)과 다른 낱말을 쓴다.

**외부 모델의 요소는 평소 잠재로 있으며, `use`로 들일 때만 내 닫힌 세계의 현실이 된다.** 내 닫힌 세계 안에서 이름으로 부르거나 구조 의존(`ref`)을 맺는 모든 상류 요소는 먼저 `use`로 들인다. 들인 뒤에는 내 모델에 직접 선언한 요소와 대칭으로 작동한다.

| 장치 | 모양 | 하는 일 |
|---|---|---|
| 등록 | `model` 블록 안 `upstream <별칭> <위치>` | 상류 모델을 잇는다. 위치는 그 모델 루트의 경로다(상대 경로는 이 모델 루트 기준) |
| 들이기 | 최상위 `use <별칭>.<Entity>` [블록] / `use <별칭>.<Service>` | 상류 Entity·Service를 내 닫힌 세계로 들여 적은 자리에 맞춰 브리프에 올린다. Entity에만 더하기 블록을 붙일 수 있다 |
| 가리키기 | `ref <별칭>.<Entity>` | **최상위 `use`로 들인 상류 Entity만** 가리킨다. 들이지 않은 상류 Entity를 `ref`로 쓰면 `adm check` 오류다 |
| 원칙 걸기 | Entity 안 `use <별칭>.<Policy>` | 상류 모델의 공유 원칙을 이 모델의 Entity에 건다 (5.3) |
| 그 밖 | — | 잠재. 필요할 때 `adm model`·`adm search`로 상류를 탐색한다 (`04` 문서) |

- **별칭**: 참조에는 외부 모델이 스스로 정한 이름이 아니라 등록할 때 붙인 별칭을 쓴다. 외부 모델이 이름을 바꿔도, 같은 이름의 외부 모델을 둘 들여도 깨지지 않는다.
- **모델 전체 Policy는 늘 걸린다**: 외부 모델의 `model` 블록 안 Policy는 등록과 함께 이 모델에도 걸리고 브리프에 실린다(규칙은 읽혀야 지켜진다). 외부 모델에 새로 더해진 것도 따라서 걸린다.
- **들인 뒤의 대칭 투영**: 들인 상류 Entity는 내 모델의 Entity와 대칭으로 작동한다. 다른 Entity의 `ref` 자리에서는 대상의 1줄 요약만 붙이고, 그 상류 Entity를 직접 다룰 때 `adm model <별칭>.<Entity>`를 조회하면 상세와 Policy(상류 본래 것 + 내가 더한 것)가 펼쳐진다.
- **들이기의 더하기**: 상류 Entity의 `use` 블록 안에는 더할 것(`policy`·`use <Policy>`·`spec`·`method`)만 적는다. 상류 Service에는 블록을 붙이지 않는다. 상류 요소의 것을 덮어쓰거나 빼지 못하며(상류 Entity의 `policy`·`spec`·`method`와 같은 이름을 적으면 `adm check` 오류), 더한 것은 이 모델 안에서만 보이고 상류 모델에 아무 영향이 없다.
- **상류 인스턴스의 쓰기 경계**: 들인 상류 인스턴스를 이 모델 쪽에서 고칠 수 있는지와 그 조건은 `adm` 코어가 정하지 않고, 상류 모델의 `Policy`(와 파일·저장소 권한, 호스트 운영 규율)가 정한다.
- **브리프에 싣는 것**: 외부 모델마다 별칭·`title`·`summary` 한 줄·조회 방법, 그 모델 전체 Policy. 들인 요소는 별칭을 붙여(`home.Email`) 적은 자리에 싣는다. 배치는 `04` 1절.
- **방향**: 이 모델이 외부 모델에 기대며, 외부 모델은 자기를 등록한 모델을 모른다. 외부 모델의 변경으로 깨진 참조는 이 모델을 검사할 때 드러난다.
- **이어지지 않는다**: 외부 모델이 등록한 외부 모델은 이 모델에 따라오지 않는다. 필요하면 이 모델이 직접 등록한다. 상류 Entity가 그 상류의 또 다른 상류를 가리키는 `ref`·`use`를 품고 있어도 따라가지 않고 미해석 원문으로만 보인다(`04` 2.1·2.5절).
- **위치**: 첫 판은 로컬 경로만 받는다. 선두 `~/`(와 단독 `~`)는 `$HOME`으로 확장한다. 원격(서버) 모델은 실제로 생길 때 위치 형식을 더한다.

```text
model mail-desk (메일함 관리) {
  summary 사용자의 메일함을 분류하고 회신을 챙긴다.
  upstream home ~/AgentHome
}

use home.SecretVault

entity ReplyTask (회신 할 일) {
  …
  mail (메일) ref home.Email required
}

use home.Email {
  spec UrgentReply (긴급 회신 필요 메일) {
    criteria 받은 지 24시간이 지나도록 회신하지 않은 거래처 메일.
  }
  method draft-reply (회신 초안) {
    skill .adm/skills/draft-reply
  }
}
```

---

## 7. 예

```text
# .adm/model.adm (일부)
entity LodgingBooking (숙소 예약) {
  summary 숙소와 실제로 맺은 약속 하나
  repository yaml

  identity 아직 예약하지 않은 후보는 숙소 예약이 아니다. 날짜와 인원이 바뀌어도 같은 예약이고, 취소하고 다시 맺으면 새 예약이다.

  trip (여행) ref Trip required
  amount (금액) text {
    description 예약 시 치르기로 한 총액(세금·봉사료 포함). 숙소 확인 메일 기준으로 "120,000원"처럼 통화와 금액을 함께 적는다. 지금 객실 시세는 적지 않는다.
  }
  status (상태) choice required {
    confirmed (확정)
    cancelled (취소) {
      description 사용자나 숙소가 예약을 취소했다. 일정을 바꿔 다시 잡으면 새 예약이다.
    }
  }

  invariant 상태가 확정인 예약에는 확정 출처가 있다.

  policy FreeCancelOnly (무료 취소 원칙) {
    summary 무료 취소 가능 예약만 잡는다.
    rule 예약 전에 취소 규정을 확인해 체크인 전날까지 수수료 없이 취소할 수 있는 요금만 고른다. 그런 요금이 없으면 잡지 않고 사용자에게 묻는다.
    rationale 일정이 바뀔 때 수수료를 물지 않기 위해서다.
  }

  method cancel (예약 취소) {
    skill .adm/skills/lodging-booking/cancel
  }
}
```

---

## 8. 형식 문법

1~7절을 파서가 그대로 따를 수 있게 좁힌 정의다. 새 규칙을 더하지 않고, 산문이 열어 둔 자리만 닫는다. 닫은 자리와 까닭은 8.6절에 모은다.

### 8.1 줄과 토큰

- **인코딩**: UTF-8(맨 앞 BOM은 걷는다). 줄 끝은 LF 또는 CRLF. 공백은 스페이스와 탭이다. 들여쓰기는 뜻이 없다(여러 줄 글의 기준 들여쓰기만 예외, 8.4절).
- **줄의 종류** (여러 줄 글 밖):

| 줄 | 모양 |
|---|---|
| 빈 줄 | 공백뿐 |
| 주석 줄 | 앞 공백 뒤 첫 글자가 `#` |
| 닫는 줄 | 앞뒤 공백을 빼면 `}` 하나 |
| 항목 줄 | 그 밖. 한 줄에 항목 하나 |

- **토큰**:

| 토큰 | 모양 |
|---|---|
| `NAME` | `[A-Za-z0-9_-]+` |
| `QNAME` | `NAME` 또는 `NAME.NAME` (외부 모델 요소: `home.Email`) |
| `PATH` | `NAME` 을 `.`으로 이은 것 (필드 경로: `Day.Stop.place`) |
| `TITLE` | `(`로 시작해 짝이 맞는 `)`까지. 안의 괄호는 짝을 맞춰 읽는다. 안이 비면 오류 |
| `TEXT` | 칸 낱말 뒤 공백 다음부터 줄 끝까지, 끝 공백을 걷는다. 비면 오류. 또는 `"""` 여러 줄 글(8.4절) |
| `REST` | 줄 끝까지의 글(경로·위치·명령). 끝 공백을 걷는다. 비면 오류 |
| `OPEN` | 항목 줄 끝의 `{`(앞에 공백 하나 이상). 블록을 연다 |
| `CLOSE` | 닫는 줄 |

- **토큰 사이**: 토큰은 공백 하나 이상으로 가른다. `ref` 후보 사이 `|`의 앞뒤만 예외다(8.2절). 붙여 쓴 줄(`entity A(a) {`, `f(F) text`, `op get (g)run …`)은 `syntax-error`다(8.6절 P7).

### 8.2 문법

```ebnf
file         = model-block , { top-item } ;            (* 빈 줄·주석 줄은 어디에나 *)
top-item     = entity-block | policy-block | service-block | use-top ;

model-block  = "model" NAME TITLE OPEN { model-item } CLOSE ;
model-item   = "summary" TEXT | "upstream" NAME REST | policy-block ;

entity-block = "entity" NAME TITLE OPEN { entity-item } CLOSE ;
entity-item  = "summary" TEXT | "identity" TEXT | repository | field
             | "invariant" TEXT | "use" QNAME | policy-block | spec-block
             | method-block | entity-block ;

policy-block = "policy" NAME TITLE OPEN { "summary" TEXT | "rule" TEXT | "rationale" TEXT } CLOSE ;

spec-block   = "spec" NAME TITLE OPEN { "criteria" TEXT | where-block } CLOSE ;
where-block  = "where" OPEN { condition } CLOSE ;
condition    = PATH op VALUE | PATH ( "exists" | "absent" ) ;
op           = "=" | "!=" | ">" | ">=" | "<" | "<=" ;   (* 앞뒤에 공백 하나 이상 *)
                                                       (* VALUE = 연산자 뒤 줄 끝까지, 앞뒤 공백 제거 *)

activity-body = { "description" TEXT | "run" REST | "skill" REST } ;
method-block  = "method" NAME TITLE OPEN activity-body CLOSE ;
service-block = "service" NAME TITLE OPEN activity-body CLOSE ;
use-top       = "use" QNAME [ OPEN { policy-block | "use" QNAME | spec-block | method-block } CLOSE ] ;

repository   = "repository" medium [ OPEN { repo-item } CLOSE ] ;
medium       = "yaml" | "markdown" | "jsonl" | "external" ;
repo-item    = "path" REST | "body" NAME { NAME } | "id" TEXT | op-block ;
op-block     = "op" NAME TITLE OPEN activity-body CLOSE ;

field        = NAME TITLE type { "many" | "required" } [ OPEN field-body CLOSE ] ;
type         = "text" | "number" | "date" | "choice" | "group"
             | "ref" QNAME { "|" QNAME } ;              (* "|" 앞뒤 공백은 자유 *)
field-body   = { "description" TEXT | field | option } ; (* 무엇이 오는지는 type이 정한다, 8.5절 *)
option       = NAME TITLE [ OPEN { "description" TEXT | field } CLOSE ] ;
```

### 8.3 줄 머리로 갈래를 정한다

항목 줄의 갈래는 첫 낱말과 그 다음 토큰만 보고 정한다(되짚어 읽지 않는다). 아래 1·2번은 **필드나 보기가 올 수 있는 블록(`entity`·`group`·`choice`·`option`)에서만** 적용하며, 그 밖의 블록(`model`·`policy`·`spec`·`op`·`method`·`service`·`repository`·`use`)의 글 칸(`summary`·`rule`·`rationale`·`criteria`·`description`·`id`)은 `(`로 시작해도 늘 글이다.

1. **첫 낱말 다음이 `(`이면 이름 있는 것**(필드나 보기)이다. 첫 낱말이 키워드와 같아도 그렇다. 그래서 필드 키가 `summary`·`policy`여도 칸·블록과 부딪히지 않는다(3절).
2. **단, 첫 낱말이 그 자리의 글 칸**(`summary`·`identity`·`description`·`invariant`)**이면 줄이 필드 머리(또는 `choice` 블록에서는 보기 머리 `description TITLE [OPEN]`으로 끝나고 뒤에 글이 없음)로 온전히 읽힐 때만 필드·보기다.** 필드 머리로 온전히 읽힌다는 것은 `TITLE` 뒤에 공백·`type`·꾸밈말·(줄 끝 `OPEN`)만 오고 그 밖에 아무것도 없다는 뜻이다. 그렇지 않으면 그 칸의 글이다. 업무 글은 괄호로 시작하는 일이 흔해서(`summary (주)한빛상사와 맺은 납품 계약 하나`, `description (선택) 할인 코드`) 그런 글을 막거나 예약어를 두지 않으려는 것이다.
3. 그 밖의 경우 첫 낱말은 **그 자리에서 허용된 키워드**여야 한다(`model` 블록 안의 `upstream` 등). 그 자리에 없는 낱말은 문법 오류다.

| 줄 | 읽힘 |
|---|---|
| `summary (요약) text` | 필드 (키 `summary`) |
| `summary (주)한빛상사와 맺은 납품 계약 하나` | 글 |
| `description (선택) 예약 시 받은 할인 코드` | 글 (`(선택)` 뒤가 자료형이 아니다) |

### 8.4 여러 줄 글

- `TEXT` 자리에 `"""`만 오면 여러 줄 글이 열린다. 다음 줄부터, 앞뒤 공백을 걷은 내용이 `"""` 하나뿐인 줄까지가 글이다. 단, `model`·`entity`·`policy`의 `summary`는 한 줄 전용이라 `"""` 여러 줄 글을 쓰면 문법 오류다.
- **기준 들여쓰기**는 닫는 `"""` 줄의 앞 공백이다. 빈 줄이 아닌 모든 줄은 그 공백으로 시작해야 하며(아니면 문법 오류) 그만큼 걷어 낸다. 빈 줄은 빈 줄로 남는다.
- 여러 줄 글 안에서는 `#`·`{`·`}`도 글이다. 글 끝의 줄바꿈은 넣지 않는다. 걷어 낸 결과가 비면 오류다.

### 8.5 자리마다의 개수

8.2절 문법을 어기면 **문법 오류**(모델을 끝까지 읽지 못함, `04` 1.3절), 아래 개수를 어기면 **검사 오류**(1계층, `03` 4.1절)다. 표에 없는 키워드가 그 자리에 오면 문법 오류다.

| 블록 | 꼭 하나 | 많아야 하나 | 여러 번 |
|---|---|---|---|
| 파일 | `model` 블록(첫 항목) | — | 최상위 `entity`·`policy`·`service`·`use` |
| `model` | `summary` | — | `upstream`, `policy` |
| root `entity` | `summary`, `identity`, `repository` | — | 필드, `invariant`, `use`, `policy`, `spec`, `method`, 경계 안 `entity` |
| 경계 안 `entity` | `summary`, `identity` | — | 필드, 경계 안 `entity`. 그 밖의 root 전용 항목은 오류(`5.1절`) |
| `policy` | `summary`, `rule`, `rationale` | — | — |
| `spec` | `criteria` | `where` (조건 하나 이상) | — |
| `op` · `method` · `service` 블록 | `skill` 단독, 또는 `run`·`description` 중 하나 이상 (`skill`은 `run`·`description`과 함께 불가) | `run`, `skill`, `description` | — |
| `use` 블록 | — | — | `policy`, `use <Policy>`, `spec`, `method`. 상류 Service에는 블록을 달 수 없다(`6절`) |
| 필드 블록 (`text`·`number`·`date`·`ref`) | — | `description` | — |
| 필드 블록 (`group`) | 하위 필드 하나 이상 | `description` | 하위 필드 |
| 필드 블록 (`choice`) | 보기 하나 이상 | `description` | 보기 |
| 보기 블록 | — | `description` | 하위 필드 |
| `repository yaml`·`jsonl` | — | `path` | `op` |
| `repository markdown` | `body` | `path` | `op` |
| `repository external` | `id`, `op get` | — | `op` |

- 필드의 `many`·`required`는 각각 많아야 한 번, 순서는 자유다.
- `choice`·`group` 필드는 블록이 꼭 있어야 한다(보기·하위 필드가 그 안에 있다). 빈 블록(`{` 다음 줄 `}`)은 문법상 허용되고 개수 규칙으로 걸린다.
- 이름의 유일 범위(2절)·`ref` 대상·`use` 대상·경로 같은 뜻 검사는 1계층 검사가 맡는다(`03` 4.1절).
- **경고**: 한 줄 `TEXT`가 `"`나 `:`로 시작한다(3절), 활동(`op`·`method`·`service`)의 `description`이 10줄을 넘는다(5.5절).

### 8.6 이 절에서 닫은 자리

산문이 열어 두었거나 모양만 보여 준 자리를 아래처럼 닫았다.

| | 자리 | 닫은 모양 | 까닭 |
|---|---|---|---|
| P1 | 주석 (3절 "줄 맨 앞 `#`") | 앞 공백 뒤 첫 글자가 `#`인 줄 | 블록 안 들여쓴 자리에도 주석을 쓸 수 있어야 한다. 글 중간의 `#`은 여전히 글이다 |
| P2 | 글 칸 뒤 `(`로 시작하는 한 줄 글 | 줄이 필드 머리로 온전히 읽힐 때만 필드, 아니면 글(8.3절) | 업무 글은 괄호로 시작하는 일이 흔하다. 글을 막거나 예약어를 두지 않는다 |
| P3 | `where` 연산자 | 앞뒤에 공백 필수 | 한 가지는 한 가지로 적는다(1절). `a=b`와 `a = b`를 둘 다 받지 않는다 |
| P4 | `policy`의 `rule`·`rationale` | `summary`와 함께 셋 다 필수 | 원칙은 구체 기준과 까닭이 함께 읽혀야 판단된다(5.3절의 세 칸) |
| P5 | `repository markdown`의 `body` | 필수(본문 섹션 하나 이상) | 5.6절 모양이 블록을 필수로 보였고, 본문 섹션이 없는 `markdown`은 frontmatter만 있는 `yaml`과 같아 매체를 고른 까닭이 없다 |
| P6 | 경로·위치·명령 (`path`·`upstream`·`skill`·`run`) | 줄 끝까지(`REST`), 공백 포함 | 경로에 공백이 들어갈 수 있다. 따옴표 규칙을 따로 두지 않는다 |
| P7 | 토큰 사이의 공백 | 하나 이상 필수(`ref` 후보의 `\|` 앞뒤만 자유) | P3과 같다. 붙여 쓴 모양 일부만 받는 비대칭을 없앤다 |
