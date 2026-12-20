# T-2230, plan 1: the traffic's data and its map leave traffic.rs

Paths are under `driving-simulator/` unless they start with `docs/` or `project/`. Every line number below was read in
this session on 2026-12-07 between 22:40Z and 22:55Z, on the working tree.

## Still worth doing

Yes. `crates/sim-core/src/traffic.rs` holds 2,720 lines, 2,521 of them production lines by `count` in
`tools/module-graph.py` (the table on `docs/driving-simulator/modules.md`), past the 2,500-line trigger of the size guide
(AGENTS.md section 7, D-0096). The split plan on that page answers the rule; this task carries it out, so the changes
that wait on the traffic (T-2229, T-2190) land in a file that can be read to the end. Nothing has delivered part of it.

## What is true now

`crates/sim-core/src/traffic.rs`, top-level items:

- The data, lines 52 to 227: `TrafficConfig` (55) and its parts `DriverRanges` (68), `Gaps` (85), `Arrivals` (106),
  `Turns` (118), `Parking` (126), `KindSpec` (134), all `pub` with `pub` fields; `impl TrafficConfig` (143) with
  `from_toml` (144), `id` (151), `check` (156).
- Staying with the step, lines 229 to 256: `TrafficSetup` (231), `draw` (238), `arrival_identity` (249),
  `parked_identity` (254). They are the seeded draws (rule 2 of the module's doc), read while the traffic runs.
- The map, lines 258 to 687: `Footprint` (260; `new` 266 and `overlaps` 287 `pub`, `middle` 317 and `samples` 323
  private), `Yield` (350), `GiveWay` (363; field `pairs` 364 private; `new` 368 and `conflicts` 446 `pub`), `TrafficMap`
  (453; field `giveway` 454 `pub`; `entries` 456, `to_exit` 458, `limit` 460, `curve` 462, `amber_s` 464, `crossings`
  466 private; `new` 471 `pub`), `stretch` (585), `ROUNDING_M` (601), `room_after_every_junction_and_crossing` (616).
- The step and the decisions, lines 689 to 2520, among them `may_stop_any_time` (2304 to 2312, private, no dependency:
  a match over `Control`). Then `#[cfg(test)] impl Traffic` (2521 to 2717) and `#[cfg(test)] mod tests;` (2718 to
  2720, the file `traffic_tests.rs`, which starts with `use super::*`).

What the map uses of the rest, by a scan of lines 258 to 687 for every item defined from line 691 on and for the
constants `DT`, `REST` and `VIEW_RADIUS_M`: `may_stop_any_time` (called at 653) and `DT` (560, the amber times). The
other matches are local names (`junction`, `through`). The data, lines 52 to 227, uses none of them.

What the rest of traffic.rs uses of the map's private parts: `tmap.entries` (837, 985, 1387 to 1391), `to_exit`
(1501, 1520), `amber_s` (1993), `limit` (2091, 2094, 2474), `curve` (2095), `crossings` (2182), `samples()` (1760),
`middle()` (2460). The tests in `traffic_tests.rs` use `tmap.entries` (645, 1741, 2295), `amber_s` (1346), `crossings`
(2468, 2936), `middle()` (273, 276, 2043) and `samples()` (383), and name `TrafficMap`, `Footprint`, `GiveWay` and
`Yield` (for example 54, 149, 1862, 1878). None of them names `stretch`, `ROUNDING_M`, `pairs`,
`room_after_every_junction_and_crossing` or `may_stop_any_time`.

Users outside traffic.rs:

- `crates/sim-core/src/lib.rs`: `pub mod traffic;` (20); `pub use traffic::{TrafficConfig, TrafficSetup, TrafficView};`
  (44); `traffic::TrafficMap` (117, 177, 193, 198); `traffic::Traffic`, `traffic::Ctx`, `traffic::Player` and
  `traffic::VIEW_RADIUS_M` (139, 267, 381, 387, 454, 458).
- `crates/sim-core/src/judge.rs:56`: `crate::traffic::Contact`.
- `crates/sim-core/tests/traffic_replay.rs:19`: `sim_core::traffic::{Traffic, draw}`; lines 21 and 22 the crate root's
  `TrafficConfig` and `TrafficSetup`. `crates/sim-core/tests/traffic_setup.rs:24`: the crate root's `TrafficConfig` and
  `TrafficSetup`.
- `crates/sim-server/tests/traffic_messages.rs:18`: `sim_core::traffic::{Traffic, VIEW_RADIUS_M}`.
- No crate names `DriverRanges`, `Gaps`, `Arrivals`, `Turns`, `Parking`, `KindSpec`, `Footprint`, `Yield`, `GiveWay`
  or `TrafficMap` outside sim-core's traffic.rs and lib.rs (district-gen's `KindSpec` and road-network's
  `GiveWay` are their own types).

The build id: `crates/sim-core/build.rs:37-38` hashes every `.rs` file under the `src/` of sim-core and the road
network, so the new files join it by themselves. The id moves, and with it every recorded drive's final state hash.

## What is built

1. A new `crates/sim-core/src/traffic_data.rs`: lines 52 to 227 moved unchanged, under a module doc of three lines
   (the traffic's data, rule 6, read from `data/traffic/*.toml` and checked; below the traffic, which reads it), with
   the imports those lines need (`serde`, and whatever `check` names; the compiler lists them).
2. A new `crates/sim-core/src/traffic_map.rs`: lines 258 to 687 moved unchanged, and `may_stop_any_time` (2304 to
   2312) moved down from the step, since the map's room check calls it (653) and the step calls it in `through`
   (2300), its only other caller; a module doc of a few lines (built once per network before the first step, only read by the steps; below
   the traffic, using the road network, the rules' profile and the traffic's data, never the step); its own
   `const DT: f64 = crate::DT as f64;` for line 560; the imports the lines need (`road_network` items,
   `crate::profile`, `crate::traffic_data::TrafficConfig`). Visibility widens to `pub(crate)` only where traffic.rs or
   its tests read a part today: the six fields `entries`, `to_exit`, `limit`, `curve`, `amber_s`, `crossings`; the
   methods `middle` and `samples`; the function `may_stop_any_time`. Nothing else changes.
3. `crates/sim-core/src/traffic.rs`: the moved lines go; in their place
   `pub use crate::traffic_data::{Arrivals, DriverRanges, Gaps, KindSpec, Parking, TrafficConfig, Turns};`,
   `pub use crate::traffic_map::{Footprint, GiveWay, TrafficMap, Yield};` and
   `use crate::traffic_map::may_stop_any_time;`. Every `sim_core::traffic::…` path that exists today stays valid, so
   no public path changes; the tests' `use super::*` keeps finding every name they use, and `traffic_tests.rs` is not
   edited. The module doc (lines 1 to 26) stays; its rules 5 and 6 name `GiveWay` and `TrafficConfig`, which it still
   exports. Imports traffic.rs no longer needs go (serde's derive, if nothing else derives with it).
4. `crates/sim-core/src/lib.rs`: `mod traffic_data;` and `mod traffic_map;` beside `pub mod traffic;` (two lines).
   The lines that name `traffic::TrafficMap` and line 44 stay as they are and resolve through traffic's re-exports.
   The alternative, lib.rs naming the new modules directly, changes six more lines of a file other sessions also
   edit, for no change in what any path resolves to. The plan's choice is the two lines.
5. A hermetic test that keeps the direction, `crates/sim-core/tests/traffic_modules.rs`: it reads
   `src/traffic_data.rs` and `src/traffic_map.rs`, strips comments, and fails if either names the step (a path
   `traffic::`, `crate::traffic::` or `super::traffic::`), or if the data names the map (`traffic_map`). About 30
   lines. It fails today, since the files do not exist; it fails on a version of the split where the map imports
   `crate::traffic::may_stop_any_time`, which is the red proof kept as evidence.

The order of the work: capture the recorded drives on the tree before the first edit (below); then steps 1 to 4 in one
pass, the moved text cut from traffic.rs and pasted unchanged; compile; then the test of step 5; then the pages.

## What is checked, and how

- The move is faithful: a script compares the lines removed from traffic.rs with the lines added in the two new files.
  They must be the same, apart from the module docs, the imports, the `DT` constant and the eight visibility
  changes listed in step 2, each named in the evidence.
- No behaviour changes. Before the first edit, `target/debug/sim-headless` is built from the tree as it is and
  `python3 project/reviews/T-2151/baseline/baseline.py capture <before>` records the 31 drives; after the split, the same
  with the new build into `<after>`. Every CSV is the same byte for byte apart from its final line (the state hash,
  which the build id moves), and `baseline.py compare <after>` names only the four drives the baseline lacks
  (district-contact, district-route-traffic-clean, parallel-far, slalom-cone), as it did for T-2191 at 20:50Z.
- `cargo test --workspace` passes, with one more test than before (the new file); the traffic tests by name
  (`cargo nextest run -p sim-core --lib traffic::`, 44 today) all pass; `cargo clippy --workspace --all-targets -- -D
  warnings` and `cargo fmt --check` exit 0. All from the repository's root in `nix develop`, each output saved with its
  exit code.
- The count: `tools/module-graph.py`'s `count` for the three files. Expected about 1,900 for traffic.rs, about 180 for
  the data and about 445 for the map; the modules page takes the measured numbers.
- `docs-lint` and `project-tracker/track check` clean.

## The pages

- `docs/driving-simulator/modules.md`: the table takes traffic.rs's measured count, with the disposition "over the
  guide, under the trigger" and the reason (the step and the decisions stay together: the decisions read the snapshot
  the step builds, and the step calls them); the section on the split plan becomes the split as built (what moved
  where, the direction, the test that keeps it). Front matter: the two new files under `code`, T-2230 under `tasks`.
- `docs/driving-simulator/system-model.md:214`: "The code is `crates/sim-core/src/traffic.rs`" names the two new files
  beside it.
- `docs/driving-simulator/sim-traffic/driving.md`: line 22 names traffic.rs as the source of the driving mechanism,
  which stays there; one clause says the give-way table it describes at line 45 is built in `traffic_map.rs`.
- `docs/driving-simulator/sim-traffic/README.md`: the code paragraph (line 101: traffic.rs "holds the draws, the
  give-way table, what is worked out once from the network, …") and the Where list (line 269) name the new files.
  The page is near the 20,000-character budget (`PAGE_BUDGET`, counted without generated blocks and link paths), so
  the two lines are rewritten to fit, measured with the same count before the handoff.
- `driving-simulator/PROGRESS.md:151` names traffic.rs for the drivers on lanes; it takes the two new files.

The traffic page, `traffic_tests.rs` and PROGRESS.md belong to T-2104 as well, which is in review. The coordinator's
approval check reads whether a file the task links is newer than its last round, so this task edits the traffic page
and PROGRESS.md only after T-2104's approval, and does not edit `traffic_tests.rs` at all. traffic.rs, modules.md and
driving.md belong to T-2191, which was approved at 22:08Z; a later task changing them is the ordinary case the
`docs.drift` warning reports.

## Risks

- A name the tests use that traffic.rs no longer imports. The re-exports cover the four types; if the compiler finds
  another, it goes into traffic.rs's imports, never into `traffic_tests.rs`.
- The test-only `impl Traffic` (2521 to 2717) may read a map part kept private. The compiler names it; it widens to
  `pub(crate)` like the others and is listed in the evidence.
- Code generation can differ when code moves between modules of one crate. The recorded drives pin behaviour, and
  arithmetic does not change with a module's place. The step's cost is not measured again by this task.
- Other sessions: none of these files is T-2202's (`input.rs`, `replay.rs`, `snapshot.rs`, `sim-protocol/`, sim-server's
  scenario, convert, host and checkpoint, `sim-headless`, the two examples, the bridge). lib.rs takes two lines.

## Out of scope

Splitting the step from the decisions: the decisions read the snapshot the step builds, so it would first need the
snapshot's types in a module below both (the modules page says so). The jam (T-2229) and the large grid (T-2190).
