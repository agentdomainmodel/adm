# adm — Agent Domain Model

자율형 에이전트가 스스로 도메인 모델을 세우고, 세션을 넘어 일관되게 일하며, 모델을 진화시킬 수 있게 해 주는 독립 도메인 모델 엔진.

- 구현: Rust 단일 네이티브 바이너리(CLI)와 코어 크레이트
- 상태: 첫 판 구현. 명령 `brief`·`model`·`read`·`search`·`check`·`impact`·`export`·`import`·`run`·`ir`·`serve`·`guide`·`init`
- 계약: 적합성 시험 `tests/conformance/`, JSON Schema `schemas/`
- 검사: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` · 성능: `cargo test --release -p adm --test perf -- --ignored --nocapture`

## 코딩 에이전트와 함께 쓰기

Claude Code·Codex·agy 같은 코딩 에이전트는 `AGENTS.md`를 읽고 `adm`을 셸 명령으로 부른다. 에이전트가 따를 작업 규칙과 모델링 가이드는 바이너리에 들어 있어(`adm brief --with-rules`, `adm guide`), `adm`을 올리면 지침도 함께 오른다.

```sh
cargo install --path crates/adm --locked   # 설치
cd <작업 폴더> && adm init                  # AGENTS.md 맨 위에 adm 안내 블록, 빈 .adm/model.adm
```

`adm init`은 모델 머리줄을 지어내지 않고 빈 선언 파일만 둔다. 빈 선언 파일은 "아직 선언 전" 상태라 `adm brief`·`adm check`가 오류 없이 돌며 첫 모델 설계를 안내한다. `adm init`이 끝에 알려 주는 대로 에이전트에게 첫 모델 설계를 부탁하면 된다. 설치부터 에이전트에게 맡기려면 이렇게 건넨다.

> Set up adm in this folder. Install it, then run `adm init` at the folder root. Run `adm brief --with-rules` and follow the rules it prints. Before writing `.adm/model.adm`, read `adm guide modeling` and design the model with me. Run `adm check`.

지침 글의 원본은 `crates/adm-core/guide/`(작업 규칙 `rules.md`, 안내 블록 `agents-block.md`, 모델링 가이드 `modeling.md`·`modeling/`, 업그레이드 가이드 `upgrade.md`)다. 안내 블록 글을 바꾸면 `crates/adm-core/src/guide.rs`의 `AGENTS_BLOCK_REVISION`을 올린다.
