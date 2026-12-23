# adm — Agent Domain Model

자율형 에이전트가 스스로 도메인 모델을 세우고, 세션을 넘어 일관되게 일하며, 모델을 진화시킬 수 있게 해 주는 독립 도메인 모델 엔진.

- 구현: Rust 단일 네이티브 바이너리(CLI)와 코어 크레이트
- 상태: 첫 판 구현. 명령 `init`·`prompt`·`brief`·`guide`·`model`·`read`·`search`·`check`·`impact`·`export`·`import`·`run`·`ir`·`serve`
- 계약: 적합성 시험 `tests/conformance/`, JSON Schema `schemas/`
- 검사: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` · 성능: `cargo test --release -p adm --test perf -- --ignored --nocapture`

## 코딩 에이전트와 함께 쓰기

`adm` 코어는 프로바이더별 지침 파일(`AGENTS.md`, `CLAUDE.md` 등)을 직접 건드리지 않고, 에이전트용 기본 작업 프롬프트(`adm prompt`), 현재 모델의 진입 지도(`adm brief`), 온디맨드 가이드(`adm guide`: `modeling`·`upgrade`)를 바이너리에 내장해 단일 정본으로 제공한다. 호스트나 프로바이더 공식 플러그인은 세션 시작 시 `adm prompt`와 `adm brief`를 주입해 연결한다.

```sh
cargo install --path crates/adm --locked   # 설치
cd <작업 폴더> && adm init                  # 빈 .adm/model.adm으로 모델 루트 초기화
```

`adm init`은 `git init`처럼 모델 머리줄을 지어내지 않고 빈 `.adm/model.adm`만 둔다(이미 선언 파일이 있으면 건드리지 않는다). 빈 선언 파일은 "아직 선언 전" 상태라 `adm brief`·`adm check`가 오류 없이 돌며 첫 모델 설계를 안내한다. 플러그인 없이 수동으로 시작할 때는 에이전트에게 이렇게 건네면 된다.

> Set up adm in this folder. Install it, then run `adm init` at the folder root. Run `adm prompt` and `adm brief`, and follow the working rules. Before writing `.adm/model.adm`, read `adm guide modeling` and design the model with me. Run `adm check`.

지침 글의 원본은 `crates/adm-core/guide/`(기본 작업 프롬프트 `rules.md`, 모델링 가이드 `modeling.md`·`modeling/`, 업그레이드 가이드 `upgrade.md`)다.
