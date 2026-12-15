---
name: update
description: 로컬 경로가 있는 참고 시스템의 로컬 클론을 원격 기본 브랜치의 최신 커밋 하나만 가진 얕은 클론으로 맞춘다. 클론이 없으면 얕게 받고, 전체 이력을 가진 클론도 얕은 클론으로 바꾼다.
---
# 최신으로 올리기

`ReferenceSystem/<id>`를 하나 이상 받아 인스턴스의 `path`·`upstream`을 읽고, 클론이 없으면 `--depth 1`로 받고 있으면 기본 브랜치 최신 커밋 하나만 남긴다(`--dry-run`은 바꿀 내용만 본다).
로컬 변경이나 살아 있는 다른 worktree가 있으면 건드리지 않고 종료 3으로 알린다.
대상마다 `주소 경로 커밋 날짜 .git 크기` 한 줄을 내며, 이 커밋을 관측의 `verified`에 쓴다.
반영된 규칙: `ReferenceSystem`의 `LatestCodeSurvey`, `MinimalHistory`.
