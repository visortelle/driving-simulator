# T-2230, plan 3: the traffic's data and its map leave traffic.rs

Paths are under `driving-simulator/` unless they start with `docs/`, `project/` or `tools/`. Every line number was read
in this session on 2026-12-07 between 22:40Z and 23:10Z, on the working tree.

## Answers to plan round 2

- **Root aliases (disagreement 1): taken.** The test now reads every `use` declaration, not only paths that start with
  `crate::` or `super::`. Each import must come from an allowed root; an alias of `crate`, `super` or `self`, and any
  alias of a crate item, is refused, as are a glob, a nested group and `extern crate`. Fixtures cover
  `use crate as root;` with `root::traffic::Traffic`, `use super as parent;`, `use crate::{self as root};`,
  `pub(crate) use crate as c;` and `extern crate self as sim_core;` (step 5). The scanner keeps lifetimes as code and
  reads nested block comments, raw strings and character literals; what it does not read fails the test.
- **The measurement table (disagreement 2): taken.** The figures go into `project/module-sizes.yaml` as a table of
  their own, and the simulator's module page shows it in a generated block (step 8). The exception no longer names rule
  3. `track build` is the coordinating session's, so this session asks it for a build once the data is in, and hands
  the task off only after that build, with `track check` showing no stale block on the page. The table's first column
  is `file`: the tracker reads a table with a `module` column as module dispositions for its module map, and the
  simulator's units belong there only with the graph integration, which stays a follow-up with the contracts'
  generation.
- **The exception's scope: taken.** `vehicle` is a directory (`crates/sim-core/src/vehicle/mod.rs`), so the exception
  covers the simulator's single-file modules, not every module.
- **Evidence (missing): done.** The before capture, its comparison with T-2191's, the source manifest, the binary's
  hash and the build output are in `.git/claude-handover-2026-12-06/sim-extra/T-2230/before/`, named on the work log
  (2026-12-07T23:10Z).

## Answers to plan round 1

- **`ROUNDING_M` (disagreement 1): taken.** `traffic_tests.rs:3687` reads it; my search for the moved private names
  had cut its output at 30 lines, so plan 1's inventory was wrong. Searched again without a limit: `ROUNDING_M` is the
  only moved private name the tests read (`pairs` at 3025 and `limit` at 3724 are local names). It becomes
  `pub(crate)` in the map, defined once, and traffic.rs gains `#[cfg(test)] use crate::traffic_map::ROUNDING_M;`, so
  the unchanged test resolves it. The visibility changes are ten (listed in step 2), not eight.
- **Enforcement (disagreement 2): taken.** The test is an allowlist of everything the two files may name in the crate,
  not a search for one path. It reads grouped imports, aliases and the crate root's re-exports, refuses what it
  cannot scan, and has negative fixtures (step 5).
- **Directories and contracts (disagreement 3): taken, as an exception and two contract sections.** The simulator's
  crates hold twenty-odd modules today, each one file in its crate's `src/`, with no exception written for them; two
  more files of the same shape follow its layout. Rules 1 and 13's directory is bent for the whole simulator, as the
  tracker's web package bends it: a module is one file of its crate (the crate is the directory) until it grows past
  one file, when it gets a directory. The exception is written on the simulator's module page, with a bullet under
  *The exceptions in force* on `docs/awsmdb/modules-standing.md` pointing to it (rule 12's list). Rule 13's layer
  table does not exist for the simulator; the exception says so, and the direction test holds the one boundary this
  task draws. The two contracts are sections of the simulator's module page (step 6).
- **The generated table (disagreement 4): plan 2 kept the hand table; round 2 showed the renderer needs no graph
  units, so plan 3 generates it (above).** Plan 2's reasoning, kept for the record: `project/module-sizes.yaml` and
  `project/module-contracts.yaml` are written onto pages by `track build`, which this session never runs (the
  coordinating session runs it at its cut), and `npm run verify` fails for every session while a block is behind its
  data. The repository's module tools also stop at the simulator: `tools/module-graph.py` scans `awsmdb/server/src`
  only (its docstring, line 2), and the units in the shared data are the server's and the tracker's as their tools
  name them, so a simulator row or contract there would name a unit no tool measures. Bringing the simulator into the shared data and tools is a tooling
  change of its own: the scan, the units, the tables, the contracts, a layer table. It is proposed to the owner as a
  follow-up task (filing needs their word). Until then the simulator's page keeps its hand table, dated, with the
  method and the files named, so anyone can reproduce it; the exception names rule 3's generated table among the
  rules it bends.
- **Cargo's location (disagreement 5): taken.** Every Cargo command below carries
  `--manifest-path driving-simulator/Cargo.toml`, run from the repository's root in `nix develop`.
- **Missing points: taken.** The task's links and docs touches are set as the files change. A performance and
  security note is below. Each capture records the hashes of every source of sim-core and the road network, before and
  after the capture, and the binary's hash. The lib.rs edit is announced to the session that holds T-2202 before it is
  made (its plan edits `lib.rs:35` only). The comparison keeps `final_tick` and leaves out only `state_hash`.
- **Risks: taken.** `baseline.py compare` exits 1 for the four drives the baseline lacks; that exit is accepted only
  when its diagnostics name exactly those four, and all 31 captures are compared before against after besides. No
  constant is duplicated: `DT` in the map is `crate::DT as f64`, as traffic.rs defines it today (line 40), not a
  second value. No test is weakened and no public path changes.

## Still worth doing

Yes. `crates/sim-core/src/traffic.rs` holds 2,720 lines, 2,521 of them production lines by `count` in
`tools/module-graph.py` (the reviewer recomputed it), past the 2,500-line trigger of rule 3 (D-0096). The split plan on
`docs/driving-simulator/modules.md` answers the rule; this task carries it out, so the changes that wait on the traffic
(T-2229, T-2190) land in a file that can be read to the end. Nothing has delivered part of it.

## What is true now

`crates/sim-core/src/traffic.rs`, top-level items:

- The data, lines 52 to 227: `TrafficConfig` (55) and its parts `DriverRanges` (68), `Gaps` (85), `Arrivals` (106),
  `Turns` (118), `Parking` (126), `KindSpec` (134), all `pub` with `pub` fields; `impl TrafficConfig` (143) with
  `from_toml` (144, `toml::from_str`), `id` (151), `check` (156). It names nothing in the crate.
- Staying with the step, lines 229 to 256: `TrafficSetup` (231, derives `Serialize` and `Deserialize`), `draw` (238),
  `arrival_identity` (249), `parked_identity` (254): the seeded draws, read while the traffic runs.
- The map, lines 258 to 687: `Footprint` (260; `new` 266 and `overlaps` 287 `pub`, `middle` 317 and `samples` 323
  private), `Yield` (350), `GiveWay` (363; field `pairs` 364 private; `new` 368 and `conflicts` 446 `pub`), `TrafficMap`
  (453; field `giveway` 454 `pub`; `entries` 456, `to_exit` 458, `limit` 460, `curve` 462, `amber_s` 464, `crossings`
  466 private; `new` 471 `pub`), `stretch` (585), `ROUNDING_M` (601), `room_after_every_junction_and_crossing` (616).
  Of the crate it names only what traffic.rs imports (`Profile`, `DrivingSide`) and `DT`; of other crates,
  `road_network`.
- The step and the decisions, lines 689 to 2520, among them `may_stop_any_time` (2304 to 2312, private: a match over
  `Control`, no other dependency). Then `#[cfg(test)] impl Traffic` (2521 to 2717) and `#[cfg(test)]
  #[path = "traffic_tests.rs"] mod tests;` (2718 to 2720); `traffic_tests.rs` starts with `use super::*`.

What the map uses of the rest, by a scan of lines 258 to 687 for every item defined from line 689 on and for `DT`,
`REST` and `VIEW_RADIUS_M`: `may_stop_any_time` (called at 653) and `DT` (560, the amber times). Its only other caller
is `through` (2300).

What the rest uses of the map's private parts: `tmap.entries` (837, 985, 1387 to 1391), `to_exit` (1501, 1520),
`amber_s` (1993), `limit` (2091, 2094, 2474), `curve` (2095), `crossings` (2182), `samples()` (1760), `middle()`
(2460). The tests read `tmap.entries` (645, 1741, 2295), `amber_s` (1346), `crossings` (2468, 2936), `middle()` (273,
276, 2043), `samples()` (383) and `ROUNDING_M` (3687), and name `TrafficMap`, `Footprint`, `GiveWay` and `Yield`.

Users outside traffic.rs: `lib.rs` (`pub mod traffic;` at 20; `pub use traffic::{TrafficConfig, TrafficSetup,
TrafficView};` at 44; `traffic::TrafficMap` at 117, 177, 193, 198; `traffic::Traffic`, `Ctx`, `Player`,
`VIEW_RADIUS_M` at 139, 267, 381, 387, 454, 458); `judge.rs:56` (`crate::traffic::Contact`);
`tests/traffic_replay.rs:19` (`sim_core::traffic::{Traffic, draw}`) and 21 to 22 (the crate root's `TrafficConfig`,
`TrafficSetup`); `tests/traffic_setup.rs:24` (the same two from the root); `sim-server/tests/traffic_messages.rs:18`
(`sim_core::traffic::{Traffic, VIEW_RADIUS_M}`). No crate names the other moved types.

The build id covers every `.rs` file under sim-core's and the road network's `src/` (`crates/sim-core/build.rs:37-41`),
so the new files join it, the id moves, and with it every final state hash (the reviewer checked `snapshot.rs:79` and
`lib.rs:563`).

## What is built

1. `crates/sim-core/src/traffic_data.rs`, new: lines 52 to 227 moved unchanged, under a module doc of a few lines
   (the traffic's data, rule 6, read from `data/traffic/*.toml` and checked; below the traffic; names nothing in the
   crate), with `use serde::{Deserialize, Serialize};`.
2. `crates/sim-core/src/traffic_map.rs`, new: lines 258 to 687 moved unchanged, and `may_stop_any_time` (2304 to 2312)
   moved down, since the map calls it; a module doc (built once per network before the first step and only read by
   the steps; below the traffic; uses the road network, the rules' profile and the traffic's data, never the step);
   `const DT: f64 = crate::DT as f64;`; the imports its lines need. Ten visibility changes, each to `pub(crate)`, each
   because traffic.rs or its tests read the item today: the fields `entries`, `to_exit`, `limit`, `curve`, `amber_s`,
   `crossings`; `Footprint::middle`, `Footprint::samples`; `may_stop_any_time`; `ROUNDING_M`. Nothing else changes.
3. `crates/sim-core/src/traffic.rs`: the moved lines go. In their place
   `pub use crate::traffic_data::{Arrivals, DriverRanges, Gaps, KindSpec, Parking, TrafficConfig, Turns};`,
   `pub use crate::traffic_map::{Footprint, GiveWay, TrafficMap, Yield};`, `use crate::traffic_map::may_stop_any_time;`
   and `#[cfg(test)] use crate::traffic_map::ROUNDING_M;`. Every `sim_core::traffic::…` path that exists today stays;
   the tests' `use super::*` finds every name; `traffic_tests.rs` is not edited. Imports traffic.rs no longer needs go;
   serde stays (`TrafficSetup` derives with it). If the compiler finds another private part the step or the
   test-only `impl Traffic` reads, it widens to `pub(crate)` the same way and is listed in the evidence.
4. `crates/sim-core/src/lib.rs`: `mod traffic_data;` and `mod traffic_map;` after `pub mod traffic;` (line 20); nothing
   else. Its `traffic::TrafficMap` paths and line 44 resolve through traffic's re-exports. T-2202's plan edits line 35
   only; the session that holds it has agreed to these two lines (2026-12-07, about 23:10Z).
5. `crates/sim-core/tests/traffic_modules.rs`, new, hermetic, std only, about 170 lines. It holds each of the two
   files to a list of what it may name, in three parts.
   - `code_of(text)`: the text without its comments (line comments, and block comments with their nesting) and without
     the contents of string, raw string (any number of `#`), byte string and character literals. A lifetime (`'a`, no
     closing quote) stays code. Whitespace around `::` is dropped.
   - Every `use` declaration, `pub` forms included, from `use` to its `;`: its path tree is read, and every path in it
     must start from an allowed root. For `traffic_data.rs` that is `serde`; for `traffic_map.rs`, `road_network`,
     `crate::profile` and `crate::traffic_data`. Refused: an alias of `crate`, `super` or `self` (`use crate as root;`,
     `use super as parent;`, `use crate::{self as root};`), any alias of a crate item, a glob, a nested group, and
     `extern crate`. So whatever a file names through an import comes from an allowed place.
   - Every other path that starts with `crate::` or `super::` (`super::` in a top-level module is the crate root): its
     first name must be on the file's list, none for the data and `DT` for the map
     (`const DT: f64 = crate::DT as f64;`). Anything else fails with the file and the name: `traffic` itself, and any
     of the crate root's names, among them its re-exports of the traffic's types (`crate::TrafficSetup`).
   - The real files: both read from `src/` and held to their lists.
   - Fixtures, each a short text. Accepted: `use crate::profile::{DrivingSide, Profile};`,
     `use crate::traffic_data::TrafficConfig;`, `use road_network::{LaneId, RoadMap};`, `crate::DT as f64`, a comment
     and a string that mention `crate::traffic::Traffic`, and `fn f<'a>(x: &'a str) -> char { '\'' }`. Refused:
     `use crate::traffic::Traffic;`, `use crate::{traffic as step};`, `use crate::{profile::Profile, traffic::Ctx};`,
     `use super::traffic;`, `use crate as root;` with `root::traffic::Traffic`, `use super as parent;`,
     `use crate::{self as root};`, `pub(crate) use crate as c;`, `extern crate self as sim_core;`,
     `crate::TrafficSetup { config, seed }`, `use crate :: traffic :: Traffic;`, `use crate::*;`,
     `use crate::{a::{b, c}};`, `use std::collections::BTreeMap;` (a root not on the list), and for the data
     `use crate::traffic_map::TrafficMap;`.
   - Red proofs, kept as evidence: the test before the two files exist, and with `traffic_map.rs` importing
     `crate::traffic::may_stop_any_time` instead of defining it.
6. The simulator's module page, `docs/driving-simulator/modules.md`:
   - the hand table goes; in its place the generated block of step 8 and the sentence that explains it (traffic.rs
     "over the guide, under the trigger": the step and the decisions stay together, since the decisions read the
     snapshot the step builds and the step calls them);
   - the split plan's section becomes the split as built: what moved where, the direction and the test that holds it;
   - `### Contract — sim-core/traffic_data` and `### Contract — sim-core/traffic_map`: what each owns, exposes
     (`pub` and `pub(crate)` apart), depends on, must never know (the step, its vehicles, the snapshot, the physics),
     and how it is replaced (another source must give the same fields the step reads);
   - *The exceptions in force*: the simulator's single-file modules have no directory of their own (rules 1 and 13;
     `vehicle` has one), its layer order is enforced only at the traffic's boundary (rule 15; it has no layer table
     yet), and its two contracts are written on this page by hand, not generated from `project/module-contracts.yaml`
     (rule 1), each with its reason and the follow-up that would end it.
   - Front matter: the two new files and the test under `code`, T-2230 under `tasks`.
7. `docs/awsmdb/modules-standing.md`, under *The exceptions in force*: one bullet, the driving simulator's
   exceptions, pointing to its module page.
8. `project/module-sizes.yaml`: a table `driving-simulator`, measured on the day of the build by `tools/module-graph.py`
   (its `count`, over each source file under `driving-simulator/crates/`), with the columns `file`, `production` and
   `disposition`: traffic.rs, the two new files and every other file of 750 lines or more (today `godot-bridge`'s
   `lib.rs` and `judge.rs`, measured again). The page holds its block,
   `<!-- track:begin module-sizes:driving-simulator … -->`, empty until the coordinating session's `track build`
   writes it.

The order of the work: the before capture (made, see below); steps 1 to 4 in one pass, the moved text cut and pasted
unchanged, then the visibility changes and imports; compile; step 5 with its red proofs; the checks; the pages and
step 8; the coordinating session's `track build`, asked in the hourly bundle; `track check` with no stale block on the
page; the external review rounds; the handoff.

## What is checked, and how

All from the repository's root, in `nix develop`, each output saved with its exit code.

- The move is faithful: a script compares the lines removed from traffic.rs with the lines added in the two new files;
  they must be the same apart from the module docs, the imports, `DT`, and the ten visibility changes, each named.
- No behaviour changes. Before the first edit (done, 2026-12-07T22:58Z): `cargo build --manifest-path
  driving-simulator/Cargo.toml -p sim-server --bin sim-headless` (up to date), the binary's sha256, the sha256 of every
  source of sim-core and the road network before and after, and `python3 project/reviews/T-2151/baseline/baseline.py
  capture <before>` (31 drives). It equals T-2191's capture of 20:57Z in every line, final hashes included. After the
  split, the same into `<after>`, with no other Cargo process running before or after (`pgrep`) and the source hashes
  unchanged across it. Every file is compared: all lines but the last the same byte for byte, and in the last line
  `final_tick` the same and only `state_hash` different. `baseline.py compare <after>` exits 1, accepted only when its
  diagnostics name exactly district-contact, district-route-traffic-clean, parallel-far and slalom-cone.
- `cargo test --manifest-path driving-simulator/Cargo.toml --workspace` passes, with the new test file added;
  `cargo nextest run --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::` passes all 44;
  `cargo clippy --manifest-path driving-simulator/Cargo.toml --workspace --all-targets -- -D warnings` and
  `cargo fmt --manifest-path driving-simulator/Cargo.toml --all --check` exit 0.
- The count: `count` of `tools/module-graph.py` for the three files. Expected about 1,910, 180 and 455.
- `docs-lint` and `project-tracker/track check` clean, after the coordinating session's build: no `docs.openwork`
  warning that the page's size table is behind `project/module-sizes.yaml`.

## Performance and security

A move of source between modules of one crate. Algorithms, allocations, arithmetic, serialization and every public
path stay the same; no input, output or personal data is added. Code generation may place functions differently, so
no speed change is claimed in either direction, and the step's cost is not measured again.

## The pages

- `docs/driving-simulator/modules.md` and `docs/awsmdb/modules-standing.md`, as steps 6 and 7.
- `docs/driving-simulator/system-model.md:214`: "The code is `crates/sim-core/src/traffic.rs`" names the two new files.
- `docs/driving-simulator/sim-traffic/driving.md`: line 22 keeps traffic.rs as the source of the driving; one clause
  says the give-way table (line 45) is built in `traffic_map.rs`.
- `docs/driving-simulator/sim-traffic/README.md` (lines 101 and 269) and `driving-simulator/PROGRESS.md:151` name the new
  files, measured against the 20,000-character budget with `pageSize`. These two, with `traffic_tests.rs`, are also
  T-2104's, which is in review: they are edited only after its approval, and `traffic_tests.rs` not at all.

## Out of scope

Splitting the step from the decisions (it would first need the snapshot's types in a module below both). The jam
(T-2229) and the large grid (T-2190). The simulator's place in the module graph, its contracts in the shared data
and a layer table for it: proposed to the owner as a follow-up.
