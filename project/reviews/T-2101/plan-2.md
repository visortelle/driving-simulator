# Plan: T-2101, the district's free drive and its route have traffic; the training ground stays empty (plan 2)

Paths are under `driving-simulator/` unless they start with `docs/` or `project/`. Facts were read in this session in
the uncommitted working tree of 2026-12-07 at about 01:50Z; plan 1's review (`project/reviews/T-2101/plan-1.*`)
verified them. Sized `s`, planned and reviewed as `m`.

## What changed since plan 1

- The recorder's new driving (gap keeping, waiting for a gap) is switched on by a flag of the drive's plan, set only
  for the new clean route in traffic. The contact drive keeps its driver, which ignores the traffic on purpose; its
  regenerated file must be byte-identical (review 1, the disagreement).
- The baseline's compare must print exactly two lines, the two new drives, and nothing else (missing 1).
- Loader tests: an exercise with traffic under a scenario that says `"none"` gives no traffic; the refusal of traffic
  without a world stays; the inline fixtures get the new key (missing 2).
- A test asserts that the clean route in traffic exists (missing 3).
- `docs/driving-simulator/README.md:24-27` is updated, and the capability pages exist before the handoff (missing 4).
- Item 4 is not ticked without a picture (missing 5).
- The game check polls for the vehicles with a time limit, and a Rust test proves that the district's traffic shows
  vehicles near its start from the first tick (risk 4).
- The build identity changes with any sim-core source; only the state's shape does not (risk 5).
- New: T-2101 and T-2100 are delivered together, so the game never simulates traffic it does not draw.

## What exists

- A scenario can have traffic since T-2098's step A (in review, same working tree): `Scenario::traffic:
  Option<Traffic>` (`crates/sim-server/src/scenario.rs:33`), `Traffic { data, seed }` (`:47`), the data file relative
  to the scenario; `Scenario::parse` refuses traffic without a world (`:100`); `Scenario::load` (`:108`) sets
  `world.traffic` (`:146`). The module's tests build scenarios from inline text (`:212-277`). The one scenario with
  traffic is `data/scenarios/district-contact.toml:12`.
- `data/scenarios/` holds 28 scenario files (12 from `record_district.rs`, 2 from `record_slalom.rs`, 14 by hand) and
  8 start files. `record_district.rs` writes the traffic line after `profile` (`:893-899`); its `Plan::traffic:
  Option<u64>` (`:313`) is set only by the contact plan, whose driver deliberately drives into the queue at the red
  light (`:568-588`); `tests/scenarios.rs` asserts that it hits at over 30 km/h. `record_slalom.rs`'s header ends with
  `rules` (`:55-56`).
- The game's nine exercises (`game/main.gd:20-21`); `district` and `district_route` drive on the district (`:25`).
  `Exercise` (`crates/sim-core/src/exercise.rs:109-111`, `deny_unknown_fields`) is parsed by `from_toml` (`:143-151`)
  and is part of `SimConfig` (`crates/sim-core/src/lib.rs:70`), which every snapshot encodes (`snapshot.rs:79`). The
  drive's traffic is `WorldConfig::traffic` (`lib.rs:85`). The snapshot's build id hashes the sources of sim-core and
  road-network (`crates/sim-core/build.rs:15`), so any change to sim-core's source refuses older recordings (rule 5).
  About 24 call sites build an `Exercise` from text with `from_toml` (review 1 counted).
- The game starts an exercise by key (`main.gd:168`) from `EXERCISE_FILE % key` (`:18`, `:169`), through the bridge's
  `start_world` (`:173`) or `start`. The bridge's `start_server` (`crates/godot-bridge/src/lib.rs:1045`) builds the
  world without traffic (`:1067`). The bridge depends on sim-server. The menu (`main.gd:578-599`) is built (`:145`)
  before the bridge exists (`:151`).
- Game checks on the district: `game/tests/district.gd:38` starts `district_route` and runs the red light on purpose;
  `game/tests/street_drawing.gd:154` starts `district` and checks kerbs. `vehicles_near` (`lib.rs:833`) lists
  vehicles and parked cars within the drawing radius (460 m); the data parks a car in each kerbside bay with
  probability 0.35, by the seed (`data/traffic/default.toml:64`).
- The system model: rule 18, the client decides nothing about the traffic; rule 24, nothing a client sets changes it.
- The recorder's `decide` (`record_district.rs:957`) can read `Sim::traffic_view` (`lib.rs:441`): centre, heading,
  size, speed, parked (`crates/sim-core/src/traffic.rs:793-806`). The route drives at the limit less 10 km/h (`:606`),
  brakes at 1.5 m/s² (`:29`). `Junction::area` is a convex polygon (`crates/road-network/src/lib.rs:135-136`). On the
  streets, moving off again from a stop in a lane needs no look (`crates/sim-core/src/judge.rs:381-383`).
- The baseline's `compare` (`project/reviews/T-2151/baseline/baseline.py:83-99`) prints one line per difference, a
  scenario missing from `drives.tsv` as "<name>: not in the baseline (a new drive)", and exits 1 if any.
- `docs/driving-simulator/README.md:24-27` says the player drives alone and other drivers are not in the game's
  drives yet. The capability pages (T-2091 to T-2095) are this session's and wait for T-2090's approval.
- T-2100 (the vehicles drawn in the game) has a reviewed build plan (plan 4, verdict build) and is `todo`; T-2099,
  whose bridge function it draws from, is `in-progress` with its one external round clean, waiting only for its
  documentation round. T-2149 (the new start menu) is `todo` and unclaimed (`project/tasks/T-2149.md:6`).

## What is built

1. **One shape for "which traffic"**, in sim-core's exercise module: `TrafficChoice`, either `"none"` or
   `{ data = "<file, relative to the file that says it>", seed = N }`; anything else is refused with what it may be.
   Not a field of `Exercise` (the state holds the traffic as `WorldConfig::traffic`; a second record could contradict
   a scenario's choice). `Exercise::from_toml` takes the `traffic` key off the table before it deserializes, so
   `deny_unknown_fields` still guards every other key; `exercise::traffic_of(text)` returns the file's choice and
   refuses a file without one. The 24 call sites of `from_toml` are untouched.
2. **Exercises.** `district.toml` and `district_route.toml` say `traffic = { data = "../traffic/default.toml",
   seed = 1 }`; the seven of the training ground `traffic = "none"`. Start files say nothing (read only for scenarios).
3. **Scenarios.** `Scenario::traffic` becomes a required `TrafficChoice` in place of T-2098's `Traffic`; a scenario
   without it is refused, naming its file. A scenario never reads its exercise's choice. The inline fixtures in
   `scenario.rs`'s tests get the key. Both recorders write it for every drive (`"none"` after `profile`, or after
   `rules`); the 14 hand-written files get `traffic = "none"` by hand at the same place. Before the build, a sha256
   list of every scenario with its traffic line taken out; after regenerating, the same list must match for every
   earlier file, and `district-contact.toml` must be byte-identical.
4. **One way from a choice to a traffic setup**, in sim-server beside the loader: `traffic_setup(choice, folder) ->
   Result<Option<TrafficSetup>, String>`, naming a file it cannot read or parse; used by `Scenario::load` and the
   bridge.
5. **The game.** `start_server` reads the exercise's choice (`traffic_of`) and, for a world, sets `world.traffic`
   through `traffic_setup`; traffic without a world is refused with the exercise's path. No switch anywhere turns
   traffic on or off (rules 18 and 24).
6. **The district check keeps what it tests.** Its route drive runs the red light of slice 3 on purpose, at real-time
   pacing, which traffic would make a different drive. It starts its own copy of the route's exercise,
   `game/tests/district_route_quiet.toml` (the route's key, start and route name, `traffic = "none"`), through one more
   argument, `start_exercise(key, exercise_file := "")`: a file given there replaces `EXERCISE_FILE % key`.
   `street_drawing.gd` starts `district` as now (its kerbs come from the drawn streets).
7. **The menu (item 4).** One read-only bridge function, `exercise_has_traffic(exercise_path) -> bool`. After the
   bridge exists (`main.gd:151-152`), the two district buttons read "…, in traffic" when their exercise says so; the
   training ground's button does not.
8. **The clean route in traffic (item 3).** A new flag of the recorder's plan, `watches_traffic: bool`, false for
   every existing plan, the contact's included. With it, `decide` reads `Sim::traffic_view`:
   - it keeps a gap: the nearest driving vehicle whose centre is within 1.5 m of the path's next 60 m caps the planned
     speed at the one from which the car stops 2 m behind that vehicle's back at 1.5 m/s² (from 40 km/h it needs
     41.2 m);
   - where the route gives way (its stop sign; any give-way line), it waits at the line until no driving vehicle is
     inside the junction's area or would reach it within 5 s (its distance to the area over its speed).
   This driving lives only in the recorder, to write one fixture; nothing in sim-core or the server decides priority
   with it. A new drive, `district-route-traffic-clean`: the route's plan with traffic and the flag. The recorder tries
   traffic seeds from 1 up and writes the first drive that is clean and finishes, its seed in the file and in its
   first comment; if seeds 1 to 50 give none, it writes nothing, prints each seed's faults, and the plan comes back.

## Tests and evidence

- sim-core (unit, red first): `traffic_of` reads `"none"` and a table, refuses an absent key, another string, a table
  without a seed and an unknown key; `from_toml` gives the same `Exercise` with and without the key.
- Item 1: `crates/sim-core/tests/exercise.rs` reads each file of `data/exercises/`: `district` and `district_route`
  say the shipped data with a seed, the seven others `"none"`. A sim-server test: `traffic_setup` turns each of the two
  into the shipped data with seed 1, and a simulation of the `district` exercise with it has a non-empty
  `traffic_view` at its first tick (parked cars near the start), which the game check relies on.
- sim-server (unit): a scenario without `traffic` is refused with its file's name; `"none"` loads without traffic; a
  table loads with it; a scenario saying `"none"` whose exercise (`district_route.toml`) declares traffic loads
  without traffic; traffic without a world is still refused; `traffic_setup` on a missing data file names it.
- Item 2: `every_recorded_drive_raises_exactly_its_faults_through_sim_headless` over every scenario; the baseline's
  `compare` prints exactly "district-contact: not in the baseline (a new drive)" and
  "district-route-traffic-clean: not in the baseline (a new drive)" and nothing else (the 27 the same); the sha256
  lists of plan step 3.
- Item 3: `every_street_fault_has_its_own_district_drive_and_the_route_a_clean_one` (`tests/scenarios.rs:74`) also
  asserts a `district_route` drive with traffic, no faults and `expect_finished = true`; seen red before the drive is
  recorded. The seed found and each earlier seed's faults go into the handoff.
- The game, in `game/tests/district.gd`, beside the route drive: starting `district` gives vehicles near the player
  within 10 s, polled every frame; starting the check's quiet route gives none in the same time; the menu's two
  district buttons say "in traffic" and the training ground's does not. The ten checks without a screen pass, each
  with its run command and OK line.
- `cargo test --workspace`, clippy with `-D warnings`, `cargo fmt --check`, each with its exit code.

## Item 4's picture

The picture of the menu needs a window, which this session does not open. Item 4 is not ticked without it; the
handoff says so plainly, and the owner is asked for it (or a session with a window takes it with `./run.sh`). T-2149
will replace this menu; after the build, a comment on its work log says that the new menu keeps showing which drives
have traffic, through `exercise_has_traffic`.

## Documentation (at the handoff, after T-2090's approval publishes the pages)

- The traffic's page: the choice's shape; an exercise says it for the game and a scenario for a recorded drive, and
  why a scenario does not take its exercise's; the clean route in traffic. The simulation's page: a scenario names its
  traffic. The fault engine's page: 29 recorded drives. `docs/driving-simulator/README.md:24-27`: other drivers on the
  district's drives. `track docs touch` on each.
- `driving-simulator/docs/architecture.md` where it describes scenario and exercise files; `PROGRESS.md`'s step 5.

## Performance, authorization, boundaries

- Performance: the game's district simulates its traffic every tick (T-2105 measures the step); nothing changes on the
  training ground. The recorder reads the view once per decision, only for the flagged plan.
- Authorization and privacy: none; local data files.
- Boundaries: sim-core owns the choice's shape and parsing and reads no file; sim-server owns reading files
  (`Scenario::load`, `traffic_setup`); the bridge calls them and owns `exercise_has_traffic`; the game owns which file
  it starts; the recorder owns its driver. The state's shape does not change (traffic stays `WorldConfig::traffic`);
  the build id changes, as with any sim-core source change, so recordings from before this build are refused (rule 5).

## Order, coordination and risks

- Before the build: a snapshot of the tree as this task's review base, and copies of every file it shares with
  another open task (`scenario.rs`, `record_district.rs`, `tests/scenarios.rs`, `main.gd`, `exercise.rs`, the bridge's
  `lib.rs`). T-2098's change is already saved as patches (`~/.local/state/awsmdb-sim-extra/T-2098/t2098-ad2-u0.patch`,
  26,431 bytes; `t2098-speed-u0.patch`, 2,685 bytes), so its review base stays exact.
- T-2101 and T-2100 are delivered together: the game must never simulate traffic it does not draw (a player would hit
  invisible cars). T-2100's build follows this one at once, on T-2099's reviewed code; neither is handed off without the
  other, and each handoff says so.
- Risk: no seed from 1 to 50 gives a clean route; the recorder reports each seed's faults, and the plan is revised.
- Risk: T-2149's lane starts while this builds; it is `todo` and unclaimed, and this task's change to `main.gd` is a
  default argument and a label pass after the bridge starts.
