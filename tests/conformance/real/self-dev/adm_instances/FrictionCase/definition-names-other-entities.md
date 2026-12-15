---
title: Entity 정의·요약이 다른 Entity 이름을 들어 경계를 긋는 마찰
status: open
surfaced_as: agent-behavior
observations:
  - source: self-dev (조사 체계 개정)
    observed_at: 2026-12-12
    detail: ExternalImplementation을 ReferenceSystem으로 넓히고 Finding·Survey를 세우면서 정의에 "Provider나 Codebase는 아니다", "Observation이나 agent-home이 내린 선택은 아니다", "시스템마다 확인한 사실(Finding)이나 조사의 진행(Task)은 아니다"를 적었다. 사용자가 다른 Entity를 또 읽어야 하고 의존이 생긴다고 지적했다. 직후 Finding이 Observation에 합쳐지면서 실제로 그 정의 문구들이 곧바로 낡았다. 기존 Provider 요약("실측한 동작은 Observation이 이 대상을 가리켜 적는다")에도 같은 모양이 있었다.
---
## symptom
Entity의 identity.definition이나 summary에 "다른 Entity X는 아니다", "확인한 사실은 Entity Y가 이 대상을 가리켜 적는다"처럼 다른 Entity 이름을 넣어 경계와 관계를 설명한다. 그 정의를 이해하려면 이름이 나온 Entity 선언까지 읽어야 하고, 선언 사이에 글로 된 의존이 생겨 이름이 바뀌거나 Entity가 합쳐지면 정의가 낡는다. 관계는 이미 ref 구조로 드러나므로 글로 다시 적을 필요가 없다.

## diagnosis
domain-modeling 스킬 judgment.md 1절이 definition을 "무엇을 하나로 세고, 가까운 무엇이 이것이 아닌가"로 안내한다. 모델 안에서 가장 가까운 것은 대개 다른 Entity라서, 이 안내가 다른 Entity 이름을 든 부정 정의를 부른다. 원본은 Codebase/agent-home의 packages/agent-home/assets/base-context/skills/domain-modeling/references/judgment.md다. 경계는 다른 선언 이름 없이 이 개념 자체의 말로 긋고, 관계는 ref에 맡기도록 안내를 고치는 방향을 검토한다.
