# spec04 2.1: adm model projects one element

An Entity shows its declaration as written, the shared policies it applies, references both ways, Skill methods,
the resolved repository with how to call each op, and the instance template in its medium. Elements inside an
Aggregate point at their root; `<alias>.` shows the upstream's latent map; an upstream element not used here says so.

`````console
$ adm model LodgingBooking
→ model root [CWD] (found from cwd)
# LodgingBooking (숙소 예약) · Aggregate root
→ declared at .adm/model.adm:44-79

## Declaration
```adm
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
  payment (결제) choice {
    card (카드) {
      last4 (끝 네 자리) text required
    }
    onsite (현장)
  }
  confirmation (확정 출처) ref home.Email

  invariant 상태가 확정인 예약에는 확정 출처가 있다.

  use BudgetFirst

  policy FreeCancelOnly (무료 취소 원칙) {
    summary 무료 취소 가능 예약만 잡는다.
    rule 예약 전에 취소 규정을 확인해 체크인 전날까지 수수료 없이 취소할 수 있는 요금만 고른다. 그런 요금이 없으면 잡지 않고 사용자에게 묻는다.
    rationale 일정이 바뀔 때 수수료를 물지 않기 위해서다.
  }

  method cancel (예약 취소) skill .adm/skills/lodging-booking/cancel
}
```

## Applied Policies
use BudgetFirst → .adm/model.adm:12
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
  숙소 예약을 취소하고 확인 메일을 남긴다.

## Repository
yaml · path omitted → adm_instances/LodgingBooking/<id>.yaml · 1 instance

## Instance Template
```yaml
trip: Trip/<id>                # required
amount: <text>
status: confirmed | cancelled  # required
payment:                       # or: onsite
  card:
    last4: <text>              # required
confirmation: home.Email/<id>
```

$ adm model Trip
→ model root [CWD] (found from cwd)
# Trip (여행) · Aggregate root
→ declared at .adm/model.adm:18-42

## Declaration
```adm
entity Trip (여행) {
  summary 사용자가 떠나는 여행 하나
  identity 떠나는 일 하나가 여행 하나다. 날짜가 바뀌어도 같은 여행이다.
  repository yaml
  name (이름) text required
  status (상태) choice required {
    planning (계획 중)
    done (끝남)
  }
  travelers (동행) group many {
    name (이름) text required
    relation (관계) text
  }
  entity Day (일차) {
    summary 여행의 하루
    identity 날짜 하나가 일차 하나다.
    date (날짜) date required
    plan (계획) text
    entity Stop (들를 곳) {
      summary 하루에 들를 곳 하나
      identity 장소 하나가 들를 곳 하나다.
      place (장소) text required
    }
  }
}
```

## References (other Aggregates)
outgoing
→ none
incoming
- LodgingBooking.trip (숙소 예약)

## Repository
yaml · path omitted → adm_instances/Trip/<id>.yaml · 2 instances

## Instance Template
```yaml
name: <text>             # required
status: planning | done  # required
travelers:               # many
  - name: <text>         # required
    relation: <text>
Day:
  <id>:
    date: <date>         # required
    plan: <text>
    Stop:
      <id>:
        place: <text>    # required
```

$ adm model Decision
→ model root [CWD] (found from cwd)
# Decision (결정) · Aggregate root
→ declared at .adm/model.adm:90-105

## Declaration
```adm
entity Decision (결정) {
  summary 여행 계획에서 내린 결정 하나
  identity 결정 하나
  repository markdown {
    path docs/decisions
    body background decision
  }
  title (제목) text required
  status (상태) choice required {
    proposed (제안)
    accepted (수락)
  }
  decided_on (결정일) date
  background (배경) text
  decision (결정) text
}
```

## References (other Aggregates)
outgoing
→ none
incoming
→ none

## Repository
markdown · path docs/decisions → docs/decisions/<id>.md · 0 instances

## Instance Template
```markdown
---
title: <text>                # required
status: proposed | accepted  # required
decided_on: <date>
---
## background
<text>

## decision
<text>
```

$ adm model MailLog
→ model root [CWD] (found from cwd)
# MailLog (메일 기록) · Aggregate root
→ declared at .adm/model.adm:81-88

## Declaration
```adm
entity MailLog (메일 기록) {
  summary 보낸 메일 한 통의 기록
  identity 보낸 메일 한 통이 기록 하나다.
  repository jsonl
  to (받는 이) text required
  sent (보낸 때) date
  tags (꼬리표) text many
}
```

## References (other Aggregates)
outgoing
→ none
incoming
→ none

## Repository
jsonl · path omitted → adm_instances/MailLog.jsonl · 2 instances

## Instance Template
→ one line per instance in adm_instances/MailLog.jsonl
```jsonc
{
  "id": "<id>",       // required: the instance name
  "to": "<text>",     // required
  "sent": "<date>",
  "tags": ["<text>"]  // many
}
```

$ adm model home.Email
→ model root [CWD] (found from cwd)
# home.Email (메일) · Aggregate root from upstream home
→ declared at home/.adm/model.adm:17-26

## Declaration (upstream home)
home/.adm/model.adm:17-26
```adm
entity Email (메일) {
  summary 사용자의 Gmail 메일 한 통
  identity 메일 한 통이 하나다.
  repository external {
    id Gmail 메시지 id
    op get (메일 읽기) {
      description Gmail MCP 도구로 메일 하나를 읽는다.
    }
  }
}
```

## Declaration (added here)
.adm/model.adm:115-120
```adm
use home.Email {
  spec UrgentReply (긴급 회신 필요 메일) {
    criteria 받은 지 24시간이 지나도록 회신하지 않은 거래처 메일.
  }
  use home.AskBeforeDelete
}
```

## Applied Policies
use home.AskBeforeDelete → home/.adm/model.adm:11
```adm
policy AskBeforeDelete (지우기 전 확인) {
  summary 지우기 전에 사용자에게 묻는다.
  rule 사용자 자료를 지우기 전에 무엇을 지우는지 보여 주고 확인을 받는다.
  rationale 지운 자료는 되돌리기 어렵다.
}
```

## References (other Aggregates)
outgoing
→ none
incoming
- LodgingBooking.confirmation (숙소 예약)
- ReplyTask.mail (회신 할 일)

## Repository
external
→ not read by adm: write through the store's own tools
→ no fields declared: op get output is shown as is
- get → adm read home.Email/<id> (shows how the agent gets it)

$ adm model home.Contact --json
{
  "root": "[CWD]",
  "anchor": "cwd",
  "target": "home.Contact",
  "kind": "entity",
  "head": "home.Contact (연락처) · Aggregate root from upstream home",
  "declared_at": "home/.adm/model.adm:28-34",
  "notes": [],
  "declaration": [
    {
      "label": "upstream home",
      "source": "entity Contact (연락처) {/n  summary 사용자가 연락하는 사람 하나/n  identity 사람 하나가 연락처 하나다./n  repository yaml/n  name (이름) text required/n  use AskBeforeDelete/n}",
      "span": {
        "file": "home/.adm/model.adm",
        "start_line": 28,
        "end_line": 34
      }
    },
    {
      "label": "added here",
      "source": "use home.Contact",
      "span": {
        "file": ".adm/model.adm",
        "start_line": 122,
        "end_line": 122
      }
    }
  ],
  "applied_policies": [
    {
      "name": "home.AskBeforeDelete",
      "source": "policy AskBeforeDelete (지우기 전 확인) {/n  summary 지우기 전에 사용자에게 묻는다./n  rule 사용자 자료를 지우기 전에 무엇을 지우는지 보여 주고 확인을 받는다./n  rationale 지운 자료는 되돌리기 어렵다./n}",
      "span": {
        "file": "home/.adm/model.adm",
        "start_line": 11,
        "end_line": 15
      }
    }
  ],
  "outgoing": [],
  "incoming": [],
  "methods": [],
  "repository": {
    "medium": "yaml",
    "place": "path omitted → home/adm_instances/Contact/<id>.yaml",
    "path": "[CWD]/home/adm_instances/Contact",
    "count": 3,
    "notes": [],
    "ops": []
  },
  "template": {
    "language": "yaml",
    "text": "name: <text>  # required/n"
  },
  "after": [],
  "map": []
}

$ adm model home.
→ model root [CWD] (found from cwd)
# upstream home (Home) · home
→ declared in home/.adm/model.adm
사용자 공통 정보와 공유 자산을 담는다.

## Map (latent unless used here)
- `policy AskBeforeDelete (지우기 전 확인)` 지우기 전에 사용자에게 묻는다.
  → shared Policy · apply with "use home.AskBeforeDelete" inside an Entity
- `entity Email (메일)` 사용자의 Gmail 메일 한 통
  → external · used here as home.Email
- `entity Contact (연락처)` 사용자가 연락하는 사람 하나
  → yaml · 3 instances · used here as home.Contact
- `service backup (백업) skill .adm/skills/backup`
  → used here as home.backup

$ adm model BudgetFirst
→ model root [CWD] (found from cwd)
# BudgetFirst (예산 우선) · Policy
→ declared at .adm/model.adm:12-16
```adm
policy BudgetFirst (예산 우선) {
  summary 여행 예산을 넘는 예약은 잡지 않는다.
  rule 예약을 잡기 전에 여행 예산의 남은 금액을 확인하고, 넘으면 사용자와 먼저 맞춘다.
  rationale 예약이 쌓인 뒤에 예산을 넘긴 것을 알면 취소 수수료가 든다.
}
```
→ applied to: LodgingBooking

$ adm model ConfirmBeforePay
→ model root [CWD] (found from cwd)
# ConfirmBeforePay (결제 전 확인) · Policy
→ declared at .adm/model.adm:5-9
```adm
policy ConfirmBeforePay (결제 전 확인) {
  summary 결제는 사용자 확인을 받은 뒤에 한다.
  rule 5만 원 이상 결제는 금액과 항목을 보여 주고 승인을 받은 뒤 진행한다.
  rationale 되돌리기 어려운 지출을 에이전트 혼자 확정하지 않기 위해서다.
}
```
→ model-wide Policy (declared in model block)

$ adm model home.NoPlainSecret
→ model root [CWD] (found from cwd)
# home.NoPlainSecret (비밀값 평문 금지) · Policy
→ declared at home/.adm/model.adm:4-8
```adm
policy NoPlainSecret (비밀값 평문 금지) {
  summary 비밀값을 평문으로 두지 않는다.
  rule 비밀값은 금고에만 두고 파일·인스턴스에는 이름만 적는다.
  rationale 평문 비밀값은 한 번 새면 되돌릴 수 없다.
}
```
→ model-wide Policy of upstream home: it applies here too

$ adm model home.AskBeforeDelete
→ model root [CWD] (found from cwd)
# home.AskBeforeDelete (지우기 전 확인) · Policy
→ declared at home/.adm/model.adm:11-15
```adm
policy AskBeforeDelete (지우기 전 확인) {
  summary 지우기 전에 사용자에게 묻는다.
  rule 사용자 자료를 지우기 전에 무엇을 지우는지 보여 주고 확인을 받는다.
  rationale 지운 자료는 되돌리기 어렵다.
}
```
→ applied here to: home.Email

$ adm model FreeCancelOnly
→ model root [CWD] (found from cwd)
→ FreeCancelOnly is inside Aggregate LodgingBooking: adm model LodgingBooking

$ adm model Stop
→ model root [CWD] (found from cwd)
→ Stop is inside Aggregate Trip: adm model Trip

$ adm model plan-route
→ model root [CWD] (found from cwd)
# plan-route (동선 짜기) · Service
→ declared at .adm/model.adm:124
```adm
service plan-route (동선 짜기) skill .adm/skills/plan-route
```
→ SKILL.md: .adm/skills/plan-route/SKILL.md
  여행의 일차별 동선을 짠다.

$ adm model home.backup
→ model root [CWD] (found from cwd)
# home.backup (백업) · Service
→ declared at home/.adm/model.adm:36
```adm
service backup (백업) skill .adm/skills/backup
```
→ SKILL.md: home/.adm/skills/backup/SKILL.md
  공유 자산을 백업한다.

$ adm model
→ model root [CWD] (found from cwd)
→ for the model map, run adm brief

$ adm model Nope
? 1
→ model root [CWD] (found from cwd)
→ no element `Nope` · adm brief

`````
