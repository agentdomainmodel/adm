# Contributing to `adm`

Thank you for your interest in contributing to **`adm` (Agent Domain Model)**.

`adm` is developed as an open, local-first domain model standard and reference engine. Because every change to the declaration language, CLI surface, IR, or `adm serve` protocol affects downstream agents, models, and host applications, we keep the core small, orthogonal, and specification-driven.

---

## Core Design Principles

Every proposal and pull request is evaluated against four core principles:

1. **Host & Provider Neutrality**: Never bake a specific host app, agent runtime, or provider file convention (`AGENTS.md`, `CLAUDE.md`, etc.) into `adm` core. Changes must make sense for standalone CLI usage, team repositories, and any host integration.
2. **Orthogonality, Symmetry & Self-Containment**: Do not couple independent axes into one feature. Elements at the same layer (media, activities, CLI vs. `adm serve`) stay symmetric, and every domain model remains self-contained without knowing its observers.
3. **Context-Cost Scaling**: Default outputs (`adm brief`, `adm model`, `adm read`) must scale with the active working scope—not the total size of the model or workspace.
4. **Incremental Extensibility**: Start with small, sharp defaults rather than speculative flags or modes. Add new syntax or options only when real-world usage demonstrates repeated, universal need.

---

## Lightweight Proposal (RFC) Process

For bug fixes, documentation improvements, test additions, and internal refactors, open a pull request directly.

For **changes to the declaration language, storage semantics, CLI surface, `adm serve` protocol, IR, JSON Schemas, or diagnostic codes**, open a GitHub Issue **before** writing code. Include four short sections:

1. **Motivation**: What real-world friction or limitation does this address?
2. **Proposal & Trade-Offs**: Concrete syntax/contract proposal, alternatives considered, and why they were rejected.
3. **Compatibility & Upgrade Impact**: Impact on `adm_version`, `ir_version`, `protocol_version`, existing `.adm` models (Track 1 meaning-preserving vs. Track 2 meaning-changing), and `adm guide upgrade` milestones.
4. **Conformance & Spec Alignment**: Which documents in `docs/spec/`, schemas in `schemas/`, and fixtures in `tests/conformance/` must be updated.

See [`docs/spec/versioning.md`](docs/spec/versioning.md) for pre-1.0 (`0.x`) vs. post-1.0 compatibility rules.

---

## Development Setup & Verification

`adm` is a pure Rust workspace (`crates/adm-core` and `crates/adm`) using the Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml).

Run the full verification suite before opening a PR:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Updating JSON Schemas

If your change alters any `--json` report, `adm ir`, or `adm serve` payload, regenerate the canonical schemas and inspect the diff:

```sh
ADM_WRITE_SCHEMAS=1 cargo test -p adm --test schemas
```

### Optional Release-Mode Benchmarks

For index, parser, or query performance changes:

```sh
cargo test --release -p adm --test perf -- --ignored --nocapture
```

---

## Alignment Checklist for PRs

When changing external behavior or contracts, keep all companions in sync in the same PR:

- [ ] **Implementation**: `crates/adm-core` / `crates/adm` (note: `#![forbid(unsafe_code)]` workspace-wide)
- [ ] **Conformance & Tests**: `tests/conformance/` and targeted tests in `crates/adm/tests/`
- [ ] **JSON Schemas**: `schemas/*.json` verified by `cargo test -p adm --test schemas`
- [ ] **Specification & Guides**: Relevant files under `docs/spec/`, `docs/guide/`, and embedded `crates/adm-core/guide/`
- [ ] **Changelog**: Add a concise entry under `## [Unreleased]` in [`CHANGELOG.md`](CHANGELOG.md) across the applicable reader sections (*Users & Model Authors*, *Agents & Model Upgrades*, *Hosts & Providers*)

---

## Code of Conduct

Participation in this project is governed by our [Code of Conduct](CODE_OF_CONDUCT.md).
