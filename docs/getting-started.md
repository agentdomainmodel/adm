# Getting Started

This guide walks you through installing `adm`, creating your first domain model, recording and validating an instance, and connecting `adm` to a coding agent.

**Prerequisites**: Rust toolchain (as pinned in [`rust-toolchain.toml`](../rust-toolchain.toml)) to build from source, or a prebuilt `adm` `v0.2.0` binary.

---

## 1. Install `adm`

From a local clone of this repository:

```sh
cargo install --path crates/adm --locked
```

Verify the installed version:

```sh
adm --version
# adm 0.2.0
```

> **Note for host users**: If you use `adm` inside a dedicated host that bundles its own sidecar binary (such as `agent-home`), prefer the host-managed binary rather than maintaining a separate global installation to avoid version drift.

---

## 2. Initialize a Model Root

Create a workspace directory and initialize it as an `adm` model root:

```sh
mkdir trip-planner && cd trip-planner
adm init
```

`adm init` creates a single empty file: `.adm/model.adm`. Like `git init`, it does not invent boilerplate or touch any other files in the directory.

An empty `.adm/model.adm` is a valid "undeclared yet" state:

```sh
adm brief
# → root … (found from cwd) · declared in .adm/model.adm
# → no model declared yet · design the first one with the user: adm guide modeling
```

---

## 3. Declare Your First Model

Replace `.adm/model.adm` with a minimal, closed domain model:

```adm
model trip (Family Trip) {
  summary Plans and tracks a trip's confirmed bookings and itinerary.

  policy ConfirmBeforePaying (Confirm with the user before paying) {
    summary Never finalize a paid booking without explicit user confirmation.
    rule Present the total cost, cancellation deadline, and key trade-offs before booking anything paid or non-refundable.
    rationale Financial commitments and cancellation penalties are difficult to reverse once charged.
  }
}

entity Booking (Booking) {
  summary Confirmed lodging, flight, or transit reservation.
  identity One vendor confirmation number or ticketed reservation is one Booking (unbooked candidates are excluded). Modifying dates under the same confirmation updates the Booking; cancelling and rebooking creates a new one.
  repository yaml

  vendor (Vendor) text required {
    description Provider or property name as shown on the confirmation.
  }
  status (Status) choice required {
    description Current reservation state.
    confirmed (Confirmed)
    cancelled (Cancelled)
  }
  check_in (Check-in Date) date required {
    description Arrival or departure date in ISO 8601 (YYYY-MM-DD).
  }
  total (Total Price) text required {
    description Confirmed total including tax and fees, with currency.
  }
  confirmation_source (Confirmation Source) text {
    description Email subject, confirmation ID, or receipt reference proving the reservation.
  }

  invariant A Booking with status confirmed must cite a non-empty confirmation_source.

  spec Active (Active Booking) {
    criteria Bookings that are currently confirmed.
    where {
      status = confirmed
    }
  }
}
```

Inspect the model's session map and Entity declaration:

```sh
adm brief
adm model Booking
```

`adm brief` prints the depth-0 map (`Booking`, instance count, model-wide policies, and `## Awareness`). `adm model Booking` prints the verbatim declaration, computed references, repository layout, and an instance template showing exact field keys and valid `choice` values.

---

## 4. Record an Instance and Run `adm check`

`adm` does not impose a write gate—there is no `adm create` or `adm edit`. Built-in file media (`yaml`, `markdown`, `jsonl`) are plain text files edited with standard editors, scripts, or agent file tools.

Because `Booking` uses `repository yaml` with the default path, its instances live in `adm_instances/Booking/<id>.yaml`. Create one:

```sh
mkdir -p adm_instances/Booking
cat <<'EOF' > adm_instances/Booking/namba-hotel.yaml
vendor: Hotel Royal Classic Osaka
status: confirmed
check_in: 2026-10-12
total: 420,000 KRW
confirmation_source: "Booking.com confirmation #4829104"
EOF
```

Now validate the instance and the whole model:

```sh
adm check Booking/namba-hotel
adm check
```

`adm check` runs three deterministic layers—declaration structure, instance format/types/closed places, and cross-instance references/awareness—and exits `0` with `→ 0 errors, 0 warnings`. On single-instance checks (`adm check Booking/namba-hotel`), `adm` also prints the Entity's `## Invariants` and `## References` so the agent or author can verify semantic consistency immediately.

Try reading and querying the model:

```sh
adm read Booking/namba-hotel
adm search Booking --spec Active --show vendor --show check_in
adm impact Booking.status
```

- `adm read` displays one Aggregate in its canonical view unit.
- `adm search` runs structured, declaration-aware queries (`--where`, `--spec`, `--ref-to`, `--related-to`, `--pattern --in`, `--show`, `--count`, `--values`) and explicitly surfaces unreadable or invalid records instead of returning silent zero-match results.
- `adm impact` reports declaration mentions, matching instances, incoming references, and prose candidates before you rename, split, or remove any declared element.

---

## 5. Connect a Coding Agent

`adm` never creates or edits provider-specific instruction files (`AGENTS.md`, `CLAUDE.md`, etc.). Instead, it provides three orthogonal, provider-neutral primitives:

| Command | Scope | When to use |
|---|---|---|
| `adm prompt` | Static base rules (no model root needed) | Inject once at session start as the agent's working rules |
| `adm brief` | Dynamic depth-0 map of the current model | Inject at session start (or re-run after model changes) |
| `adm guide` | On-demand guides (`modeling`, `upgrade`) | Read only when designing, reviewing, revising, or upgrading a model |

### With a Dedicated Host or Provider Plugin

Host applications (such as `agent-home`) and official provider plugins inject `adm prompt` and `adm brief` automatically via session-start hooks or `adm serve`. See the [Host & Provider Integration Guide](guide/integration.md) for wiring details.

### Manual Bootstrap (Any Coding Agent)

In any CLI or IDE coding agent without a dedicated plugin, start the session by giving the agent this prompt:

> Set up `adm` in this folder. Run `adm init`, then run `adm prompt` and `adm brief`, and follow the working rules. Before writing `.adm/model.adm`, read `adm guide modeling` and design the model with me. Verify with `adm check`.

---

## 6. Inspecting Another Model (`--root` and `.admaware`)

Every `adm` model is self-contained—declarations never import or reference another model. To inspect another model from anywhere, pass `--root <path>`:

```sh
adm --root ../shared-assets brief
adm --root ../shared-assets model Equipment
```

To keep read-only visibility into another model's root `Entity` or root instance inside your own `adm brief` (`## Awareness`), add a `.admaware` file at your model root:

```text
# Relative, absolute, or ~-prefixed path followed by <Entity> or <Entity>/<id>
../shared-assets Equipment
../shared-assets Equipment/main-server
```

---

## Next Steps

- Understand the architecture and 18 foundational concepts in [Core Concepts](guide/core-concepts.md).
- Learn how to draw clean boundaries, pick storage media, and evolve live models safely in the [Modeling & Evolution Guide](guide/modeling.md).
- Integrate `adm` into a host app, web viewer, or provider plugin with the [Host & Provider Integration Guide](guide/integration.md).
