# `adm` Example Domain Models

These self-contained example models demonstrate `adm` features immediately from the command line without any host application or external dependencies.

| Example | Domain | What it demonstrates |
|---|---|---|
| [`trip-planner/`](trip-planner/) | Family Trip Planning | `yaml` + `markdown` media, child `Entity` (`Aggregate`), `ref`, `Policy`, `Invariant`, `Specification` (`where`) |
| [`service-ops/`](service-ops/) | Engineering Operations | All three built-in media (`yaml`, `markdown`, `jsonl`), intra-model `ref`, `Method` & `Service` activities, `Invariant`, `Policy`, `Specification` |

---

## Try Them in One Minute

Run from the repository root (no installation needed if running via `cargo run -p adm --`, or replace with `adm` once installed):

### 1. `trip-planner`

```sh
adm --root examples/trip-planner brief
adm --root examples/trip-planner check
adm --root examples/trip-planner model Booking
adm --root examples/trip-planner read ItineraryDay/day-01-arrival
adm --root examples/trip-planner search Booking --spec Active --show vendor --show check_in
adm --root examples/trip-planner impact Booking/namba-hotel
```

### 2. `service-ops`

```sh
adm --root examples/service-ops brief
adm --root examples/service-ops check
adm --root examples/service-ops search Incident --spec Open --show severity --show service
adm --root examples/service-ops search Deployment --spec Production --show version --show deployed_at
adm --root examples/service-ops read Service/billing-api
adm --root examples/service-ops check Incident/inc-2026-104
```

### 3. Trying Cross-Model Awareness (`.admaware`)

Because `.admaware` describes local surroundings, published models and examples omit it. To try read-only cross-model awareness locally, create a temporary `.admaware` file in one example pointing at the other and run `adm brief` (remove it afterward to keep the repo clean):

```sh
printf '../trip-planner Booking\n' > examples/service-ops/.admaware
adm --root examples/service-ops brief
rm examples/service-ops/.admaware
```
