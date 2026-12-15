---
name: sync
description: 1Password 볼트 전체에서 `agent-home/env`·`agent-home/tool` 항목을 읽어 `<home>/.secrets.env`와 CLI 도구 공식 경로(`~/.aws/credentials`, `~/.ssh/*`) 사본을 원본에 맞춘다.
---
# 비밀 사본 동기화

Service Account가 접근할 수 있는 모든 볼트를 읽어 이 기계의 사본(`<home>/.secrets.env`, `~/.aws/credentials`, `~/.ssh/*`)을 통째로 갱신한다.
`--check`는 쓰지 않고 비교만 하며, 출력에는 경로마다 `same`·`written`·`DIFFERS`만 내고 값은 내지 않는다.
변수명·경로가 겹치거나 값 형식이 맞지 않으면 아무 사본도 쓰지 않고 종료 2로 실패한다.
반영된 규칙: `SecretVault`의 `OwnedFileSeparation`, `OnePasswordConvention`.
