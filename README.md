# adm — Agent Domain Model

자율형 에이전트가 스스로 도메인 모델을 세우고, 세션을 넘어 일관되게 일하며, 모델을 진화시킬 수 있게 해 주는 독립 도메인 모델 엔진.

- 구현: Rust 단일 네이티브 바이너리(CLI)와 코어 크레이트
- 상태: 첫 판(M0~M7) 구현. 명령 `brief`·`model`·`read`·`search`·`check`·`impact`·`export`·`import`·`op`·`ir`·`serve`
- 계약: `t61` 스펙(`spec/`), 적합성 시험 `tests/conformance/`, JSON Schema `schemas/`
- 검사: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` · 성능: `cargo test --release -p adm --test perf -- --ignored --nocapture`
