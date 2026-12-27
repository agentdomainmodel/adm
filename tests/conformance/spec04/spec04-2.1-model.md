# spec04 2.1: adm model projects one element

An Entity shows its declaration as written, references both ways, Skill and run methods, the resolved repository
with how to call each op, and the instance template in its medium. Elements inside an Aggregate (bare child
Entity or entity Policy, or `<Entity>.<member>` dotted paths for child Entities, fields, choice options,
Policies, Specs, methods and ops) redirect to their root Entity.

`````console
$ adm model LodgingBooking
→ model root [CWD] (found from cwd)
# LodgingBooking (숙소 예약) · Aggregate root
→ declared at .adm/model.adm:43-78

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
  confirmation (확정 출처) text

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

## References (other Aggregates)
outgoing
- trip → Trip (여행): 사용자가 떠나는 여행 하나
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
amount: |-
  <text>
status: confirmed | cancelled  # required
payment:                       # or: onsite
  card:
    last4: |-                  # required
      <text>
confirmation: |-
  <text>
```

$ adm model Trip
→ model root [CWD] (found from cwd)
# Trip (여행) · Aggregate root
→ declared at .adm/model.adm:17-41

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
name: |-                 # required
  <text>
status: planning | done  # required
travelers:               # many
  - name: |-             # required
      <text>
    relation: |-
      <text>
Day:
  <id>:
    date: <date>         # required
    plan: |-
      <text>
    Stop:
      <id>:
        place: |-        # required
          <text>
```

$ adm model Decision
→ model root [CWD] (found from cwd)
# Decision (결정) · Aggregate root
→ declared at .adm/model.adm:89-104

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
title: |-                    # required
  <text>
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
→ declared at .adm/model.adm:80-87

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

$ adm model BudgetFirst
→ model root [CWD] (found from cwd)
# BudgetFirst (예산 우선) · Policy
→ declared at .adm/model.adm:10-14
```adm
policy BudgetFirst (예산 우선) {
  summary 여행 예산을 넘는 예약은 잡지 않는다.
  rule 예약을 잡기 전에 여행 예산의 남은 금액을 확인하고, 넘으면 사용자와 먼저 맞춘다.
  rationale 예약이 쌓인 뒤에 예산을 넘긴 것을 알면 취소 수수료가 든다.
}
```
→ model-wide Policy (declared in model block)

$ adm model ConfirmBeforePay
→ model root [CWD] (found from cwd)
# ConfirmBeforePay (결제 전 확인) · Policy
→ declared at .adm/model.adm:4-8
```adm
policy ConfirmBeforePay (결제 전 확인) {
  summary 결제는 사용자 확인을 받은 뒤에 한다.
  rule 5만 원 이상 결제는 금액과 항목을 보여 주고 승인을 받은 뒤 진행한다.
  rationale 되돌리기 어려운 지출을 에이전트 혼자 확정하지 않기 위해서다.
}
```
→ model-wide Policy (declared in model block)

$ adm model FreeCancelOnly
→ model root [CWD] (found from cwd)
→ FreeCancelOnly is inside Aggregate LodgingBooking: adm model LodgingBooking

$ adm model Stop
→ model root [CWD] (found from cwd)
→ Stop is inside Aggregate Trip: adm model Trip

$ adm model Trip.Day
→ model root [CWD] (found from cwd)
→ Trip.Day is inside Aggregate Trip: adm model Trip

$ adm model Trip.Day.Stop
→ model root [CWD] (found from cwd)
→ Trip.Day.Stop is inside Aggregate Trip: adm model Trip

$ adm model Trip.Day.Stop.place
→ model root [CWD] (found from cwd)
→ Trip.Day.Stop.place is inside Aggregate Trip: adm model Trip

$ adm model Trip.status
→ model root [CWD] (found from cwd)
→ Trip.status is inside Aggregate Trip: adm model Trip

$ adm model Trip.status.planning
→ model root [CWD] (found from cwd)
→ Trip.status.planning is inside Aggregate Trip: adm model Trip

$ adm model Trip.travelers.name
→ model root [CWD] (found from cwd)
→ Trip.travelers.name is inside Aggregate Trip: adm model Trip

$ adm model LodgingBooking.payment.card
→ model root [CWD] (found from cwd)
→ LodgingBooking.payment.card is inside Aggregate LodgingBooking: adm model LodgingBooking

$ adm model LodgingBooking.payment.card.last4
→ model root [CWD] (found from cwd)
→ LodgingBooking.payment.card.last4 is inside Aggregate LodgingBooking: adm model LodgingBooking

$ adm model LodgingBooking.FreeCancelOnly
→ model root [CWD] (found from cwd)
→ LodgingBooking.FreeCancelOnly is inside Aggregate LodgingBooking: adm model LodgingBooking

$ adm model LodgingBooking.cancel
→ model root [CWD] (found from cwd)
→ LodgingBooking.cancel is inside Aggregate LodgingBooking: adm model LodgingBooking

$ adm model Trip.nope
? 1
→ model root [CWD] (found from cwd)
→ no element `Trip.nope` · adm brief

$ adm model Trip.
? 1
→ model root [CWD] (found from cwd)
→ no element `Trip.` · adm brief

$ adm model .Day
? 1
→ model root [CWD] (found from cwd)
→ no element `.Day` · adm brief

$ adm model Trip..Day
? 1
→ model root [CWD] (found from cwd)
→ no element `Trip..Day` · adm brief

$ adm model plan-route
→ model root [CWD] (found from cwd)
# plan-route (동선 짜기) · Service
→ declared at .adm/model.adm:114-116
```adm
service plan-route (동선 짜기) {
  skill .adm/skills/plan-route
}
```
→ SKILL.md: .adm/skills/plan-route/SKILL.md
  여행의 일차별 동선을 짠다.

$ adm model
? 2
error: the following required arguments were not provided:
  <TARGET>

Usage: adm model <TARGET>

For more information, try '--help'.

hint: for the model map, run `adm brief`

$ adm model Nope
? 1
→ model root [CWD] (found from cwd)
→ no element `Nope` · adm brief

`````
