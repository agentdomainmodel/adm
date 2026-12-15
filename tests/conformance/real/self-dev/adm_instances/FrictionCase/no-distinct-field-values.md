---
title: 열린 값 속성의 기존 값을 중복 없이 볼 도구가 없는 마찰
status: open
surfaced_as: structure
observations:
  - source: self-dev (조사 체계 개정)
    observed_at: 2026-12-12
    detail: TopicReuse가 관측에 주제를 달기 전에 기존 주제어를 찾게 하는데, 관측 34건의 주제어 7개를 보려고 instance_search(field topic)를 부르니 34줄이 나왔다. 중복 없는 목록은 agent-home instance export 결과를 python으로 걸러야 얻었다.
---
## symptom
instance_search에는 한 속성의 값을 중복 없이 세어 보여 주는 모드가 없다. field로 불러도 인스턴스마다 한 줄씩 나와, 주제어처럼 기존 값을 먼저 찾아 재사용해야 하는 열린 값 속성의 값 목록을 보려면 인스턴스 수만큼의 결과를 받아 직접 걸러내거나 CLI export를 스크립트로 가공해야 한다. 인스턴스가 쌓일수록 결과가 길어진다.

## diagnosis
검색 도구가 인스턴스 단위로만 결과를 내고 값 단위 집계(facet)를 내지 않는다. 열린 값을 재사용하도록 요구하는 Policy가 있을 때 그 확인에 드는 비용이 인스턴스 수에 비례한다.
