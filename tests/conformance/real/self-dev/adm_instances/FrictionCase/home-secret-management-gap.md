---
title: Home 비밀 보관 체계 자리 부재와 .env 단일 전제의 마찰
status: resolved
surfaced_as: structure
observations:
  - source: market-desk
    observed_at: 2026-12-09
    detail: 레거시 비밀(1Password Agents 볼트 36개, secrets-sync 동기화 도구, ~/.ssh·~/.aws·원격 서버 배포용 임시 추출)을 agent-home으로 이관하던 중 Home 모델에 비밀 보관소 자리가 없고 AGENTS.md·model-scripts의 .env 단일 문구와 어긋남이 드러났다. 아울러 Home 공용 설정을 어느 에이전트가 맡아야 하는지 주체가 비어 있는 문제도 함께 확인되었다.
---
## symptom
agent-home은 <home>/.env를 예약 자리로 두고 전역 안전선에서도 비밀을 .env 환경변수로만 읽도록 전제하지만, 실제 운영에서 필요한 원본·사본 구분, 고정 경로 파일(~/.ssh, ~/.aws 등), 원격 서버 배포용 임시 추출, 보관소 접근용 부트스트랩 열쇠, 등록 흐름과 메타정보 자리를 담을 Home 모델의 기본 선언이 비어 있다.

## diagnosis
Home 모델이 완전히 빈 상태로 초기화되어 모든 사용자에게 공통인 기본 출발점(비밀 보관소 등)이 없고, 인증·환경 규약이 <home>/.env 단일 파일만 가정해 외부 보관소 원본과 다양한 전달 경로를 포괄하지 못한다.

## resolution
agent-home init이 모든 Home에 없는 기본 선언을 시드로 채우게 하고, 첫 기본 Entity로 중립적인 SecretVault(원본·전달·등록·약속, 인스턴스가 없으면 손으로 관리하는 <home>/.env)를 두었다. 개념 문서에 기본 출발점 절과 원본/사본·여러 전달 경로·부트스트랩 열쇠를, 명세에 Home 기본 시드 절을 넣었고, Base Context와 model-scripts는 .env 단일 전제 대신 home:SecretVault를 따르게 했다. Home 공용 설정의 주체 문제는 t23(시스템 에이전트)으로 넘겼다.
