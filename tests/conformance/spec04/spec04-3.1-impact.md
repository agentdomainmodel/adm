# spec04 3.1: adm impact shows what follows a change

Structural mentions in declarations with `file:line`, instance data (instances holding the value, references to the target),
and text mentions as candidates. adm does not know the models that use this one as an upstream.

`````console
$ adm impact LodgingBooking
→ model root [CWD] (found from cwd)
# impact of LodgingBooking (숙소 예약) · entity
→ models that use this one as upstream are not known to adm

## Declarations
- .adm/model.adm:121 `booking (예약) ref LodgingBooking`
- .adm/model.adm:148 `booking (예약) ref LodgingBooking`

## Instances
→ 2 instances of LodgingBooking
- LodgingBooking/kyoto · adm_instances/LodgingBooking/kyoto.yaml
- LodgingBooking/namba-hotel · adm_instances/LodgingBooking/namba-hotel.yaml
→ 1 reference to LodgingBooking
- ReplyTask/r-1 › booking → LodgingBooking/namba-hotel · adm_instances/ReplyTask/r-1.yaml:2

## Text mentions (candidates)
- .adm/model.adm:48 identity 아직 예약하지 않은 후보는 숙소 예약이 아니다. 날짜와 인원이 바뀌어도 같은 예약이고, 취소하고 다시 맺으면 새 예약이다.
- .adm/skills/lodging-booking/cancel/SKILL.md:3 description: 숙소 예약을 취소하고 확인 메일을 남긴다.

$ adm impact LodgingBooking.status
→ model root [CWD] (found from cwd)
# impact of LodgingBooking.status (상태) · field
→ models that use this one as upstream are not known to adm

## Declarations
- .adm/model.adm:85 `status = cancelled`

## Instances
→ 2 instances with LodgingBooking.status
- LodgingBooking/kyoto › cancelled · adm_instances/LodgingBooking/kyoto.yaml
- LodgingBooking/namba-hotel › confirmed · adm_instances/LodgingBooking/namba-hotel.yaml

## Text mentions (candidates)
- .adm/model.adm:68 invariant 상태가 확정인 예약에는 확정 출처가 있다.

$ adm impact LodgingBooking.status.cancelled
→ model root [CWD] (found from cwd)
# impact of LodgingBooking.status.cancelled (취소) · option
→ models that use this one as upstream are not known to adm

## Declarations
- .adm/model.adm:85 `status = cancelled`

## Instances
→ 1 instance choosing LodgingBooking.status = cancelled
- LodgingBooking/kyoto › cancelled · adm_instances/LodgingBooking/kyoto.yaml

## Text mentions (candidates)
- .adm/model.adm:15 rationale 예약이 쌓인 뒤에 예산을 넘긴 것을 알면 취소 수수료가 든다.
- .adm/model.adm:48 identity 아직 예약하지 않은 후보는 숙소 예약이 아니다. 날짜와 인원이 바뀌어도 같은 예약이고, 취소하고 다시 맺으면 새 예약이다.
- .adm/model.adm:57 description 사용자나 숙소가 예약을 취소했다. 일정을 바꿔 다시 잡으면 새 예약이다.
- .adm/model.adm:73 summary 무료 취소 가능 예약만 잡는다.
- .adm/model.adm:74 rule 예약 전에 취소 규정을 확인해 체크인 전날까지 수수료 없이 취소할 수 있는 요금만 고른다. 그런 요금이 없으면 잡지 않고 사용자에게 묻는다.
- .adm/model.adm:83 criteria 취소된 예약. FreeCancelOnly 원칙이 지켜졌는지 볼 때 쓴다.
- .adm/skills/lodging-booking/cancel/SKILL.md:3 description: 숙소 예약을 취소하고 확인 메일을 남긴다.

$ adm impact Trip.Day
→ model root [CWD] (found from cwd)
# impact of Trip.Day (일차) · entity inside
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Instances
→ 1 instance with Trip.Day
- Trip/osaka-2026 › Day/day-1 › 2026-05-03 · adm_instances/Trip/osaka-2026.yaml

## Text mentions (candidates)
- .adm/model.adm:33 identity 날짜 하나가 일차 하나다.
- .adm/skills/plan-route/SKILL.md:3 description: 여행의 일차별 동선을 짠다.

$ adm impact Trip.Day.Stop.place
→ model root [CWD] (found from cwd)
# impact of Trip.Day.Stop.place (장소) · field
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Instances
→ 1 instance with Trip.Day.Stop.place
- Trip/osaka-2026 › Day/day-1/Stop/namba › 난바 · adm_instances/Trip/osaka-2026.yaml

## Text mentions (candidates)
- .adm/model.adm:38 identity 장소 하나가 들를 곳 하나다.

$ adm impact LodgingBooking.FreeCancelOnly
→ model root [CWD] (found from cwd)
# impact of LodgingBooking.FreeCancelOnly (무료 취소 원칙) · policy
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Text mentions (candidates)
- .adm/model.adm:83 criteria 취소된 예약. FreeCancelOnly 원칙이 지켜졌는지 볼 때 쓴다.

$ adm impact LodgingBooking.Cancelled
→ model root [CWD] (found from cwd)
# impact of LodgingBooking.Cancelled (취소된 예약) · spec
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Text mentions (candidates)
- .adm/model.adm:83 criteria 취소된 예약. FreeCancelOnly 원칙이 지켜졌는지 볼 때 쓴다.

$ adm impact LodgingBooking.cancel
→ model root [CWD] (found from cwd)
# impact of LodgingBooking.cancel (예약 취소) · method
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Text mentions (candidates)
- .adm/skills/lodging-booking/cancel/SKILL.md:2 name: cancel

$ adm impact BudgetFirst
→ model root [CWD] (found from cwd)
# impact of BudgetFirst (예산 우선) · policy
→ models that use this one as upstream are not known to adm

## Declarations
- .adm/model.adm:70 `use BudgetFirst`

## Text mentions (candidates)
→ none

$ adm impact plan-route
→ model root [CWD] (found from cwd)
# impact of plan-route (동선 짜기) · service
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Text mentions (candidates)
- .adm/skills/plan-route/SKILL.md:2 name: plan-route

$ adm impact home.
→ model root [CWD] (found from cwd)
# impact of home. · upstream
→ models that use this one as upstream are not known to adm

## Declarations
- .adm/model.adm:3 `upstream home home`
- .adm/model.adm:66 `confirmation (확정 출처) ref home.Email`
- .adm/model.adm:120 `mail (메일) ref home.Email required`
- .adm/model.adm:124 `use home.Email`
- .adm/model.adm:128 `use home.AskBeforeDelete`
- .adm/model.adm:131 `use home.Contact`
- .adm/model.adm:137 `use home.backup`

## Instances
→ 2 ref values written with home.
- LodgingBooking/namba-hotel › confirmation → home.Email/abc123 · adm_instances/LodgingBooking/namba-hotel.yaml:3
- ReplyTask/r-1 › mail → home.Email/abc123 · adm_instances/ReplyTask/r-1.yaml:1

## Text mentions (candidates)
→ none

$ adm impact home.AskBeforeDelete
→ model root [CWD] (found from cwd)
# impact of home.AskBeforeDelete (지우기 전 확인) · upstream element
→ models that use this one as upstream are not known to adm

## Declarations
- .adm/model.adm:128 `use home.AskBeforeDelete`

## Text mentions (candidates)
→ none

$ adm impact Nope
? 1
→ model root [CWD] (found from cwd)
→ no element `Nope` · adm brief

$ adm impact LodgingBooking/namba-hotel
→ model root [CWD] (found from cwd)
# impact of LodgingBooking/namba-hotel (숙소 예약) · instance
→ models that use this one as upstream are not known to adm
→ incoming refs from external Entity PartnerMessage are not indexed

## Declarations
→ none

## Instances
→ 1 reference to LodgingBooking/namba-hotel
- ReplyTask/r-1 › booking → LodgingBooking/namba-hotel · adm_instances/ReplyTask/r-1.yaml:2

## Text mentions (candidates)
→ none

$ adm impact home.Email/abc123
→ model root [CWD] (found from cwd)
# impact of home.Email/abc123 (메일) · upstream instance
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Instances
→ 2 references to home.Email/abc123
- LodgingBooking/namba-hotel › confirmation → home.Email/abc123 · adm_instances/LodgingBooking/namba-hotel.yaml:3
- ReplyTask/r-1 › mail → home.Email/abc123 · adm_instances/ReplyTask/r-1.yaml:1

## Text mentions (candidates)
→ none

$ adm impact Trip/jeju
→ model root [CWD] (found from cwd)
# impact of Trip/jeju (여행) · instance
→ models that use this one as upstream are not known to adm

## Declarations
→ none

## Instances
→ 0 references to Trip/jeju

## Text mentions (candidates)
→ none

$ adm impact Nope/x
? 1
→ model root [CWD] (found from cwd)
→ no element `Nope/x` · adm brief

`````
