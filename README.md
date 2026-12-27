# adm — Agent Domain Model

`adm` is a standalone, local-first **domain model engine for autonomous agents**.

Just as `git` manages file history across time for deterministic software engineering, `adm` manages **meaning, identity, relationships, rules, and consistency across sessions** for long-running semantic work. Instead of accumulating chat logs or flat prompt files, an agent and a human declare a closed domain vocabulary (`.adm/model.adm`), record only settled present state in plain-text files or external stores, and rely on deterministic validation and progressive context projection to work consistently without persistent memory.

- **Status**: `v0.2.0` (Pre-1.0 — core syntax, IR, and protocol contracts freeze at `1.0.0`)
- **Implementation**: Single native Rust binary (`adm`) and core library crate (`adm-core`)
- **Contracts**: Machine-readable JSON Schemas in [`schemas/`](schemas/) and conformance suite in [`tests/conformance/`](tests/conformance/)
- **Documentation**: Start at [`docs/index.md`](docs/index.md)

---

## Why `adm`?

Autonomous agents lose session memory on every turn or restart. Common workarounds break down as work grows:

- **Agent memory / RAG / knowledge graphs** store fragments and retrieve them probabilistically—they cannot enforce invariants, boundaries, or consistent criteria across paths.
- **Flat instruction files (`AGENTS.md`, `CLAUDE.md`, ad-hoc markdown)** lack structure, referential integrity, and scope control—rules collide and consume context on every session.
- **Database schemas and ORMs** demote natural language to comments, stripping away the domain nuance that agents actually reason with.

`adm` applies **Domain-Driven Design (DDD)** to stateless agents: natural language is first-class executable meaning, while deterministic structure (`Entity`, `Aggregate`, `Repository`, `Reference`, `Invariant`, `Policy`, `Specification`, `Method`, `Service`) provides structural validation, reverse references, impact analysis, and progressive context loading.

---

## A 30-Second Example

Declare a domain model in `.adm/model.adm`:

```adm
model trip (Family Trip) {
  summary Plans and tracks a trip's confirmed bookings and itinerary.

  policy ConfirmBeforePaying (Confirm with the user before paying) {
    summary Never finalize a paid booking without explicit user confirmation.
    rule Present the total cost and cancellation deadline before booking anything paid or non-refundable.
    rationale Charges and cancellation penalties are difficult to reverse once committed.
  }
}

entity Booking (Booking) {
  summary Confirmed lodging, flight, or transit reservation.
  identity One vendor confirmation number is one Booking (unbooked candidates are excluded).
  repository yaml

  vendor (Vendor) text required
  status (Status) choice required {
    confirmed (Confirmed)
    cancelled (Cancelled)
  }
  check_in (Check-in Date) date required
  total (Total Price) text required
  confirmation_source (Confirmation Source) text

  invariant A Booking with status confirmed must cite a non-empty confirmation_source.

  spec Active (Active Booking) {
    criteria Bookings that are currently confirmed.
    where {
      status = confirmed
    }
  }
}
```

Then inspect and verify the model from the command line:

```sh
adm brief                            # Depth-0 session map, model-wide policies, and awareness
adm model Booking                    # Full declaration, policies, references, and instance template
adm check                            # 3-layer validation across declarations, closed places, and refs
adm search Booking --spec Active     # Structured query with reliable zero-match reporting
```

---

## Quickstart

Install from this repository and initialize a workspace:

```sh
cargo install --path crates/adm --locked
mkdir my-work && cd my-work
adm init
```

`adm init` creates only an empty `.adm/model.adm` (leaving existing files untouched) so the directory is recognized as a model root.

### Connecting a Coding Agent

`adm` stays **provider-neutral**: it never edits `AGENTS.md`, `CLAUDE.md`, or runtime configuration files. Instead, the binary ships the canonical agent prompt and guides as built-in commands:

- `adm prompt` — static base working rules injected at session start
- `adm brief` — dynamic depth-0 map of the current model
- `adm guide modeling` / `adm guide upgrade` — on-demand guides loaded only when designing, revising, or upgrading a model

Host applications and provider plugins inject `adm prompt` and `adm brief` at session start. Without a plugin, you can bootstrap any coding agent manually with:

> Set up `adm` in this folder. Run `adm init`, then run `adm prompt` and `adm brief`, and follow the working rules. Before writing `.adm/model.adm`, read `adm guide modeling` and design the model with me. Verify with `adm check`.

For a complete walkthrough, see the [Getting Started Guide](docs/getting-started.md).

---

## Documentation

The documentation separates **Informative Guides** (concepts, modeling discipline, host integration) from **Normative Specifications** (syntax, semantics, protocols, diagnostics, and versioning):

- **[Documentation Home](docs/index.md)** — full index and reader paths
- **[Getting Started](docs/getting-started.md)** — installation, 3-minute Quickstart, and agent setup
- **[Core Concepts](docs/guide/core-concepts.md)** — the conceptual architecture of `adm` (`v0.2.0`)
- **[Modeling & Evolution Guide](docs/guide/modeling.md)** — Work Closure, boundaries, media selection, and safe revision
- **[Host & Provider Integration Guide](docs/guide/integration.md)** — session injection, `adm serve` JSON-RPC, schemas, and semantic upgrades
- **[Normative Specification Suite](docs/spec/index.md)** — RFC 2119 specifications for the [Language](docs/spec/language.md), [Storage & Awareness](docs/spec/storage-and-awareness.md), [CLI](docs/spec/cli.md), [Protocol](docs/spec/protocol.md), [Diagnostics](docs/spec/diagnostics.md), and [Versioning](docs/spec/versioning.md)
- **Machine Contracts**: [`schemas/`](schemas/) (13 JSON Schemas) · [`tests/conformance/`](tests/conformance/) · [`CHANGELOG.md`](CHANGELOG.md)

---

## Repository Layout & Verification

```text
crates/adm-core/       # Core parser, IR, index, validation, query engine, embedded guides (guide/)
crates/adm/            # CLI binary and stdio JSON-RPC server (`adm serve`)
docs/                  # Official English documentation (guides and normative specifications)
schemas/               # Canonical JSON Schema definitions for CLI --json, IR, and adm serve
tests/conformance/     # Language, storage, CLI, and protocol conformance fixtures
```

Run the full verification suite:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Optional release-mode performance benchmark suite:

```sh
cargo test --release -p adm --test perf -- --ignored --nocapture
```
