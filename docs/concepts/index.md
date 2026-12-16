# `adm` 개념서

자율형 에이전트에게 오래 이어지는 업무를 맡기기 위해 왜 도메인 모델이 필요한지, 그리고 그 패러다임을 작업 공간에 내려놓는 독립 도구 **`adm`(Agent Domain Model)**이 어떤 정체성과 원리로 서는지를 네 장 스물한 편으로 정리한다. 문법이나 구현 세부 대신, 개념 언어와 판단 원리를 세운다.

## 1장. 근간 — 왜 에이전트에게 도메인 모델이 필요한가

- `01-foundations/01-delegating-work.md` — 시키는 것과 맡기는 것, 업무의 체계화와 모델, 소프트웨어의 옮김에서 에이전트의 직접 읽기로, 방법이 곧 제품이 된다
- `01-foundations/02-six-axioms.md` — 실행자가 에이전트라서 주어지는 네 사실, 기록의 흩어짐, 그 위에서 택하는 두 선택(여섯 공리)
- `01-foundations/03-model-and-instance.md` — 업무를 하는 방식(모델)과 개별 대상의 확정된 지금(인스턴스), 둘을 가르는 물음, 적을 자리가 없는 것
- `01-foundations/04-rethinking-ddd.md` — 왜 DDD인가, 객체지향과 기계 실행의 사정 걷어 내기, `Knowledge Level` 불필요, 개념을 다시 읽는 세 물음과 이름 원칙

## 2장. `adm` — 에이전트를 위한 도메인 모델 엔진

- `02-adm/01-what-is-adm.md` — 의미론적 업무의 빠진 인프라, `git`과의 대비(결정론적 프로그래밍 vs 의미론적 모델링), 자연어 1급 선언 언어, 세션을 관통하는 축적, 세 소비자와 비범위, 설계 원리
- `02-adm/02-isolating-the-model.md` — 작업 공간은 본래 열려 있다, 통제도 방치도 아닌 격리, 경계는 폴더가 아니라 모델, 격리의 세 기둥(단방향 의존·의미와 정합성의 격리·거짓 완전성 금지), 안전밸브이자 토양
- `02-adm/03-progressive-context.md` — 두 겹 구조와 사전학습 지식, 진입·대상·활동 세 층, 원문 그대로와 계산 출처, Evans의 인지 과부하 해법 세 원리
- `02-adm/04-actors-and-boundaries.md` — 모델·사용자·에이전트·바깥 소비자의 자리, 소유 개념을 두지 않는 까닭, 세 경계(개념·저장 매체·운명 단위)

## 3장. 도메인 모델 — 업무를 세우는 언어

- `03-domain-model/01-model-foundations.md` — 모델을 이루는 네 축과 열 요소, 키와 업무의 말, 두지 않는 것, 결정론적 보장이 필요할 때만 구조를 올린다
- `03-domain-model/02-entity.md` — 시간과 형태를 관통하는 동일성, 외부 대상의 되찾기 관문, 싱글턴 `Entity`, 모든 `Entity`의 요약과 동일성(정체·연속성), 매체를 넘는 식별자
- `03-domain-model/03-fields-and-values.md` — 필드(속성)와 값(`Value Object` 계보), 개념적 한 덩어리와 갈아 끼움, 자연어 기본과 쓰임별 자료형·갈림 선택, 메타데이터 분리, 뜻·적는 약속·경계
- `03-domain-model/04-aggregate.md` — 일관성과 시야의 경계, 4매체 공통 시야 단위, `root`와 경계 안 `Entity`, 경계를 긋는 네 질문, 경계 밖 정합성
- `03-domain-model/05-repository-and-media.md` — 매체의 접근 약속, 매체 선택 3단 기준, 내장 파일 3매체와 `external`의 두 결, 기계·에이전트 이원 조회, 정본 형태·직접 쓰기·매체 전환
- `03-domain-model/06-reference.md` — 제약된 연관(단방향·비순환·살아 있는 의존·닫힌 후보), 글 속 언급과의 경계, `root`만 가리키기, 매체 횡단 가리킴과 미삭제 원칙
- `03-domain-model/07-rules.md` — `Invariant`, `Policy`, `Specification`, 기계는 형식·에이전트는 뜻, `Policy` 걸리는 자리와 통째 펼침, 100% 일치 기계 조건
- `03-domain-model/08-activities.md` — `Repository`·메서드·`Service` 경계, OOP 상태 변경 메서드와의 단절, 정립된 활동, 목적과 수단의 분리, 얇은 활동, 글에서 코드로, 무상태성
- `03-domain-model/09-placement.md` — 자리가 곧 역할이자 시야, 자리를 정하는 세 물음, 모든 요소의 자리와 시야, 한 번만 적고 이름으로 부르기, 배치 어긋남의 신호

## 4장. 확장과 진화 — 여러 모델, 바깥 세계, 파일, 성장

- `04-expansion-and-evolution/01-upstream-models.md` — 상속 대신 단방향 `upstream` 등록, 소유를 두지 않음과 상류 `Policy`가 여는 길, 잠재와 현실·`use` 단일 관문, 연결의 세 갈래
- `04-expansion-and-evolution/02-outside-world.md` — 바깥 실체를 모델에 세우는 두 질문, 관측으로 알아낸 것, 비용 저울질, `git`과 `adm`이 만나는 코드 저장소
- `04-expansion-and-evolution/03-files-and-folders.md` — 값 vs 파일의 세 역할, 닫힌 자리와 모델 바깥 속 파일의 자리, 부속 파일 vs `Entity`, 직접 보관 vs 바깥 경로
- `04-expansion-and-evolution/04-evolving-the-model.md` — 모델의 세 출발점과 자라는 다섯 움직임(매체 전환 포함), 사용자와의 지식 정제, 목표 모델 우선과 개정 규율(확장→내용 재구성 이관→축소), 시야 다듬기와 모델 나누기
