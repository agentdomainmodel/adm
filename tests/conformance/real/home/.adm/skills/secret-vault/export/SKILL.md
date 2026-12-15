---
name: export
description: 이 기계에 평문 사본을 두지 않는 `agent-home/export` 항목을 지정 볼트에서 빈 임시 폴더로 꺼낸다(원격 서버 배포, 프로비저닝, 민감 작업 일회성 실행 등).
---
# 비밀 임시 추출

지정 볼트에서 `agent-home/export`(또는 `agent-home/export/<대상>`) 태그 항목을 빈 `0700` 임시 폴더로 꺼내 `export.env`와 첨부 파일을 만든다.
꺼낸 파일을 보내거나 지우는 일은 부르는 쪽 책임이며, 표준 출력에는 파일 이름만 낸다.
태그 항목이 없거나 이름이 겹치면 아무것도 남기지 않고 종료 2로 실패한다.
반영된 규칙: `SecretVault`의 `OnePasswordConvention`.
