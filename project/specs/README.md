# Specs — the design of each capability

One `SPEC-<slug>.md` per capability: what it must do, why, and how — the normative rules, the performance
and authorization notes, the acceptance criteria, the alternatives rejected. A spec is **the current design,
kept current**: it is amended when the design changes, never rewritten as a proposal of its time.

- **The spec owns the text; the tracker owns the state.** Every acceptance criterion ends with the id of the
  task that tracks it. `track build` ticks the checkbox when that task is done and rewrites the status line
  under each spec's title. Edit the text here; move the work in the tasks.
- **Lifecycle** (`- **Status:**` under the title): `draft` → `live` → `parked` or `superseded by SPEC-y`.
- **A new or reworded criterion:** `project-tracker/track specs sync` creates its task or updates its quote.
  Nothing else creates criterion tasks.

## Index

<!-- track:begin index (written by `track build`; the spec files are the source) -->
| Spec | Title | Status | Phase | Depends on | Criteria done | |
|---|---|---|:---:|---|:---:|---|
| [SPEC-sim-vehicles](SPEC-sim-vehicles.md) | Vehicles, variants, gearboxes and trailers as data | live | — | — | 6/16 |  |
<!-- track:end -->

## Architecture decisions

<!-- track:begin decisions (written by `track build` from project/decisions, kind architecture; add one with `track decision new --kind architecture --outcome …`) -->
- [D-0189](../decisions/D-0189.md) **What a restored save's engine must satisfy: proven reachable, or the code's own rules with every step staying inside them** — C, agreed in round 1, with the reviewer's refinements in its wording. (2026-12-13T10:33Z)
- [D-0188](../decisions/D-0188.md) **How other drivers change lane: a give-way path at a fixed place, a lane chosen inside the junction, or an open-road change into an empty stretch** — D, agreed in round 2, with the reviewer's refinements in its wording. (2026-12-13T03:05Z)
- [D-0187](../decisions/D-0187.md) **Rule 5 and a vehicle's class: refuse a recording of another class, restore its class, or compare only the checks** — A, agreed in round 1, with the reviewer's refinements in its wording. (2026-12-12T23:38Z)
- [D-0184](../decisions/D-0184.md) **Rule 13 and rounding: exact structure with a bounded rounding of summed lengths, exact lengths, or no cut networks** — D as the target, with an interim; agreed in round 3 of 3. (2026-12-12T23:18Z)
- [D-0163](../decisions/D-0163.md) **The Driving Simulator is built from the start so that a new country or a new city is added without rewriting the game** — A — built from the start so that a country or a city can be added without rewriting the game. (2026-12-06)
- [D-0162](../decisions/D-0162.md) **The Driving Simulator is a Godot game on a simulation server written in Rust, joined by the gdext bindings** — A — Godot with the Rust bindings (gdext), client and server from the start, the simulation server written in Rust. (2026-11-15)
<!-- track:end -->

