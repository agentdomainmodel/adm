---
title: 관측 지식을 인스턴스로 세우는 원칙이 스킬과 기존 모델에 내려가지 않은 마찰
status: open
surfaced_as: agent-behavior
observations:
  - source: self-dev
    observed_at: 2026-12-10
    detail: Decision 재검토 중 프로바이더 실측 사실(agy의 결과 크기 10,241B 등)이 Provider.constraints와 Decision/tool-result-size-limit의 rationale 두 곳에 있음을 확인했다. Provider는 사실 여러 건을 verified_at 하나 아래 글 한 덩어리로 두고, integration에는 프로바이더 사실과 agent-home의 연동 설계가 섞여 있다. 개정안을 세우던 에이전트가 스킬의 Entity·값 판별(구별·이어짐)에 기대 사실을 Provider 안의 값 목록으로 두는 안(A)을 권했고, 사용자가 개념서 대조를 요청하자 이 안이 t31을 촉발한 '정본 아래 읽기 묶음'과 같은 모양이고 5-1의 바깥 코드 의존 절차가 성립하지 않음이 드러났다. 같은 세션에서 self-dev 폴더의 domain-modeling 스킬 judgment.md가 코드베이스 원본(t31 반영분)보다 낡은 사본임을 확인했다.
---
## symptom
개념서(1-3, 3-3, 5-1)는 말하지 않는 바깥 시스템을 관측해 알아낸 것을 하나씩 근거를 붙이고 부르는 인스턴스로 세우고, 바깥 코드가 기대면 식별자 불변·새 인스턴스로 대체·옛 식별자 검색으로 맞추라고 한다. 그런데 실제 모델링은 이 원칙을 따르지 않는다. 관측 사실이 대상(Provider)의 글 속성에 한 덩어리로 묶이고 다른 Entity(Decision)의 까닭에 옮겨 적힌다. 고치려 할 때도 다시 대상 아래 값 목록으로 묶는 안이 나온다.

## diagnosis
개념의 토대는 t31(FrictionCase/knowledge-placement-source-executor-defaults)로 바로잡혔지만 모델링이 실제로 일어나는 자리까지 내려가지 않았다. 첫째, t31이 고친 스킬 원본이 에이전트 폴더로 sync되지 않아 self-dev는 범위만 묻는 옛 배치 기준을 읽었다. 둘째, 고친 원본도 '지식을 선언에 두지 않는다'만 막고, 하나씩 다루는 관측 지식을 다른 대상의 값으로 묶는 경우와 5-1의 바깥 코드 의존 절차(식별자 불변, 대체와 끝난 상태 보존, 옛 식별자 검색)는 다루지 않는다. 스킬의 이어짐 질문만으로는 '코드가 기대는 사실은 바뀔 때 기대던 곳을 드러낼 손잡이가 필요하다'가 읽히지 않는다. 셋째, t31 전에 세운 기존 모델(Provider, Decision)을 새 원칙에 대어 다시 보지 않았다.
