---
title: 도구 결과 한도가 가장 좁은 프로바이더 하나에 묶여 모든 세션에 걸리는 마찰
status: open
surfaced_as: structure
observations:
  - source: self-dev (t32 세션, t34 정리)
    observed_at: 2026-12-09
    detail: 22.6KB인 ConceptBook/agent-home-concepts 하나를 읽는 데 세 번 나눠 불러야 했다. t34 문제 목록 7번으로 정리했다.
  - source: self-dev (Claude Code 세션)
    observed_at: 2026-12-10
    detail: 진행할 Task를 파악하던 중 instance_search(entity FrictionCase, content)가 15,493B, task_get(t34)가 13,423B여서 각각 10,240B에서 잘렸다. 호출한 세션은 Claude Code라 본문을 그대로 받을 수 있었다.
---
## symptom
MCP 도구 결과 한도 10,240B는 agy 한 곳의 제약(10,241B부터 본문 대신 파일 경로만 전달, Observation/agy-result-size-cutoff)인데 Adapter 최솟값으로 모든 프로바이더 세션에 걸린다. Claude Code와 Codex는 20,000B가 넘어도 본문을 그대로 받는다(Observation/claude-code-large-results, Observation/codex-large-results). UTF-8에서 한국어 한 글자가 3B라 약 3,400자마다 잘려, 긴 한국어 대상은 offset을 바꿔 가며 여러 번 나눠 읽거나 범위를 좁혀 다시 불러야 한다.

## diagnosis
한도가 호출 세션의 프로바이더와 무관하게 정해진다. t38 이후 각 프로바이더 Adapter가 resultLimit을 갖지만 가드는 그 최솟값을 쓴다. 호출 세션의 프로바이더 한도를 쓰려면 도구 호출에서 세션을 식별해야 하는데, Claude Code는 _meta에 세션 ID가 없어 pid로 찾아야 한다. 식별하지 못하면 최솟값으로 돌아가야 한다. 한도가 없는 프로바이더에 모델 시야 예산으로 상한을 따로 둘지도 정하지 않았다.
t40이 도구 전면 개편(구조 단위 부분 읽기, 덧붙는 정보의 한도 다툼 포함)을 진행 중이라, 지금 기존 가드에 프로바이더별 한도를 넣지 않고 그 개편에서 함께 다룬다(2026-12-10 사용자 판단).
