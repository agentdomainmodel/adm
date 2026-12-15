---
title: 모델 개정의 이관을 내용 재구성이 아닌 기계적 복사로 다루는 마찰
status: open
surfaced_as: agent-behavior
observations:
  - source: self-dev (조사 체계 개정)
    observed_at: 2026-12-12
    detail: ExternalImplementation·ImplementationFact를 ReferenceSystem·Observation·Survey로 재편하면서 관측 31건과 사실 3건은 필드 모양만 바꿔 옮겼다. t43에서 spawn-env 관측 5건으로 실제 조사를 했는데 Survey는 하나도 세우지 않았고, 사용자가 Survey 인스턴스가 비어 있음을 묻고서야 세웠다. 그때도 근거 관측 하나를 읽지 않고 답을 써서, 읽은 뒤에 답을 고쳤다. 이관 중에는 Finding 선언을 인스턴스 이관보다 먼저 지워 고아 인스턴스를 만들었고, CLI 쓰기에 actor를 붙이지 않아 이력 주체가 user로 남았다.
---
## symptom
모델 개정 때 이관을 바뀐 선언에 걸린 인스턴스의 모양만 맞추는 일로 좁혀 다룬다. 내용을 읽지 않고 필드를 옮겨 붙이고, 새로 세운 Entity가 담아야 할 기존 업무 기록(닫힌 Task에 남은 조사 등)은 찾아 세우지 않은 채 개정을 마쳤다고 보고한다. 개정은 업무 체계를 새 형태로 바꾸는 큰 일이므로, 기존 기록을 새 형태에 맞게 다시 읽고 재구성해 매듭지어야 한다. 일이 크면 크다고 사용자에게 알리되 끝까지 정리한다.

## diagnosis
domain-modeling 스킬 evolution-and-home.md 3절의 정합 점검은 바뀐 선언에 영향받는 기존 인스턴스를 맞추는 일만 다룬다. 새 선언이 담을 기존 업무 기록을 찾아 세우는 일은 절차에 없다. 이관을 '기계적 대량 변환'과 '의미 재해석 변환'으로 나누는 안내도, 모양이 같으면 내용을 읽지 않고 스크립트로 옮겨도 된다는 읽기를 부른다. 원본은 Codebase/agent-home의 packages/agent-home/assets/base-context/skills/domain-modeling/references/evolution-and-home.md다.
