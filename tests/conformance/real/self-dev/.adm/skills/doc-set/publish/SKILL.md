---
name: publish
description: 원고를 코드베이스 사본 경로로 미러링하고 docs/index.md를 다시 만든다. 링크 문제가 있으면 막고, --check로 차이만 본다.
---
# 사본 반영

`active` 세트는 원고를 `publish_path`로 미러링하고 `retired` 세트는 사본을 내리며, 활성 세트의 `name`·`summary`로 `docs/index.md`를 다시 만든다.
반영 뒤 상대 링크가 깨지면 반영하지 않고, `--check`는 차이와 링크 문제만 본다(있으면 종료 1). 커밋은 하지 않는다.
반영된 규칙: `DocSet`의 `ManuscriptIsSource`.
