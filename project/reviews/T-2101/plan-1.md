# Plan: T-2101, the district's free drive and its route have traffic; the training ground stays empty (plan 1)

Paths are under `driving-simulator/` unless they start with `docs/` or `project/`. Facts were read in this session in
the uncommitted working tree of 2026-12-07 at about 01:50Z. The task is sized `s`; it is planned and reviewed as `m`,
since it touches the data's shape, two loaders, the game's start, the recorder's driver and the district check.

## What exists

- A scenario can have traffic since T-2098's step A (in review, same working tree): `Scenario::traffic:
  Option<Traffic>` (`crates/sim-server/src/scenario.rs:33`), `Traffic { data, seed }` with the data file relative to
  the scenario (`:47`), absent meaning none. `Scenario::parse` refuses traffic without a world (`:100`);
  `Scenario::load` (`:108`) reads the data and sets `world.traffic` (`:146`). The one scenario with traffic is
  `data/scenarios/district-contact.toml`, whose line 12 is `traffic = { data = "../traffic/default.toml", seed = 7 }`,
  after `profile`.
- `data/scenarios/` holds 28 scenario files: 12 written by `crates/sim-server/examples/record_district.rs` (its
  `Plan::traffic: Option<u64>`, `:313`; it writes the traffic line after `profile`, `:893-899`), 2 by
  `record_slalom.rs` (its header, `:55-56`, ends with `rules`) and 14 by hand; and 8 start files under `starts/`.
- `data/exercises/` holds the game's nine exercises (`game/main.gd:20-21`); `district` and `district_route` drive on
  the district (`main.gd:25`). An exercise file is small: `district_route.toml` is a key, a speed limit, a start and
  its route's name. `Exercise` derives `Serialize` and `Deserialize` with `deny_unknown_fields`
  (`crates/sim-core/src/exercise.rs:109-111`); `Exercise::from_toml` is `toml::from_str` and a check (`:143-151`).
  `Exercise` is a field of `SimConfig` (`crates/sim-core/src/lib.rs:70`), which the state holds (`lib.rs:122`) and
  every snapshot encodes with postcard (`crates/sim-core/src/snapshot.rs:79`). The drive's traffic is
  `WorldConfig::traffic` (`lib.rs:85`) in that same state. Twenty-odd tests build a `SimConfig` from an exercise file
  with `Exercise::from_toml` (grep), the district's among them (`crates/sim-server/tests/replay.rs:487`).
- The game starts an exercise by its key: `start_exercise(key)` (`main.gd:168`) takes the exercise file
  `EXERCISE_FILE % key` (`:18`, `:169`) and calls the bridge's `start_world` for a key in `WORLDS` (`:173`), else
  `start`. The bridge's `start_server` (`crates/godot-bridge/src/lib.rs:1045`) reads the vehicle, exercise and rules
  files and builds the world with `WorldConfig::new` (`:1067`): no traffic. The bridge depends on sim-server
  (`crates/godot-bridge/Cargo.toml`). It has no tests.
- The start menu (`main.gd:578-599`, "Where do you want to drive?") has three buttons: the training ground, "Free
  driving in the district (key 7)" and "A route through the district (key 8)". It is built by `_build_hud`
  (`main.gd:145`) before the bridge exists (`main.gd:151`).
- Game checks that start a district exercise: `game/tests/district.gd:38` starts `district_route` (a lane keeper at
  30 km/h in the outer lane waits 35 m before the lights until its group shows red, then drives through: the only
  fault is the red light), and `game/tests/street_drawing.gd:154` starts `district` (the kerbs at the bays, read
  from the drawn streets). The bridge's `vehicles_near` (`lib.rs:833`, T-2099) lists the vehicles and parked cars
  near the player, empty without traffic. The shipped traffic parks a car in 35 % of the kerbside bays
  (`data/traffic/default.toml:64`), from the first tick.
- The system model: rule 18, "The client decides nothing about it" (the traffic); rule 24, "nothing a client sets
  changes the traffic" (`docs/driving-simulator/system-model.md`, The traffic).
- The recorder's driver: `decide` (`record_district.rs:957`) decides every five ticks from the whole simulation, so it
  can read `Sim::traffic_view` (`crates/sim-core/src/lib.rs:441`): each vehicle's centre, heading, size, speed and
  whether it is parked (`crates/sim-core/src/traffic.rs:793-806`). `route_plan` (`record_district.rs:595`) drives at
  the limit less 10 km/h (40 km/h on a 50 road; `:606`), stands at the stop sign and waits at the lights for green;
  it brakes at `DECELERATION` = 1.5 m/s² (`:29`). A junction's paved area is a convex polygon
  (`Junction::area`, `crates/road-network/src/lib.rs:135-136`). Moving off again from a stop in a lane or a junction
  needs no look on the streets (`crates/sim-core/src/judge.rs:381-383`), so standing in a queue raises nothing.
- Tests: `every_recorded_drive_raises_exactly_its_faults_through_sim_headless`
  (`crates/sim-server/tests/scenarios.rs:52`) runs every scenario file; `every_exercise_file_parses_and_starts_the_car_
  at_its_start_without_touching_anything` (`crates/sim-core/tests/exercise.rs:10`) reads every exercise file.

## What is built

1. **One shape for "which traffic"**, in sim-core's exercise module: `TrafficChoice`, either `"none"` or
   `{ data = "<file, relative to the file that says it>", seed = N }`; anything else is refused with what it may be.
   - Not a field of `Exercise`: the state already holds the drive's traffic as `WorldConfig::traffic`, and a second
     record of it inside `Exercise` could contradict a scenario's own choice; it would also change every snapshot.
     `Exercise::from_toml` takes the `traffic` key off the table before it deserializes, so `deny_unknown_fields`
     still guards every other key, and `exercise::traffic_of(text) -> Result<TrafficChoice, String>` returns the
     file's choice. An exercise file without the key is refused by `traffic_of`, not by `from_toml`: the tests' own
     exercises stay valid, while every file the game or a scenario starts says its traffic.
2. **Exercises.** `data/exercises/district.toml` and `district_route.toml` say
   `traffic = { data = "../traffic/default.toml", seed = 1 }`; the seven of the training ground say
   `traffic = "none"`. The start files under `data/scenarios/starts/` say nothing: they are read only for scenarios,
   and a scenario says its own traffic.
3. **Scenarios.** `Scenario::traffic` becomes a required `TrafficChoice` in place of T-2098's `Traffic`: a scenario
   without the key is refused, naming its file. A scenario does not read its exercise's choice: a recorded drive states
   the traffic it was judged in. `record_district` writes the line for every drive (`"none"` after `profile`), and
   `record_slalom` after `rules`; the 14 hand-written files get `traffic = "none"` by hand at the same place. Every
   regenerated file differs from the one before only by that line (sha256 of each file with the line taken out,
   before and after; `git diff` cannot show it, since the folder is intent-to-add).
4. **One way from a choice to a traffic setup**, in sim-server beside the scenario's loader:
   `traffic_setup(choice, folder) -> Result<Option<TrafficSetup>, String>` reads the data file relative to `folder`
   and parses it, naming the file when it cannot. `Scenario::load` uses it with the scenario's choice; the bridge with
   the exercise's.
5. **The game.** `start_server` reads the exercise's choice with `traffic_of` and, for a world, sets `world.traffic`
   through `traffic_setup`; a choice of traffic without a world is refused with the exercise's path. Nothing else
   turns traffic on or off: there is no switch in the bridge or the game (rules 18 and 24).
6. **The district check keeps what it tests.** Its route drive tests the route, the lights, the lamps and the red
   light of slice 3, which traffic would make a different drive (a queue at the red light ends it in a contact), and
   the game's pacing is real time, so a drive in traffic would not repeat. It starts its own copy of the route's
   exercise, `game/tests/district_route_quiet.toml` (the route's key, start and route name, `traffic = "none"`), through
   one more argument of `start_exercise(key, exercise_file := "")`: a file given there replaces `EXERCISE_FILE % key`.
   The check's copy is the check's data, as its lane keeper's coordinates are. `street_drawing.gd` starts `district`
   as now: its kerbs come from the drawn streets, which the traffic does not change.
7. **The menu shows which drives have traffic (item 4).** One read-only bridge function,
   `exercise_has_traffic(exercise_path) -> bool` (`traffic_of`; false and a message on the console when the file
   cannot be read). After the bridge exists (`main.gd:151-152`), the two district buttons read "…, in traffic" when
   their exercise says so; the training ground's button says nothing (its seven exercises have none).
8. **The clean route in traffic (item 3).** In `record_district.rs`, `decide` reads `Sim::traffic_view` only for
   drives with traffic, so every drive without it is recorded exactly as now:
   - it keeps a gap: the nearest driving vehicle whose centre is within 1.5 m of the path's next 60 m (more than the
     41 m the car needs to stop from 40 km/h at 1.5 m/s²) caps the planned speed at the one from which the car stops
     2 m behind that vehicle's back at `DECELERATION`;
   - where the route gives way (its stop sign; any give-way line), it waits at the line until no driving vehicle is
     inside the junction's area or would reach it within 5 s (its distance to the area over its speed).
   A new drive, `district-route-traffic-clean`: the route's plan with traffic. The recorder tries traffic seeds from 1
   up and writes the first drive that is clean and finishes (`expect_faults = []`, `expect_finished = true`), with
   its seed in the file and in its first comment. If seeds 1 to 50 give none, it writes nothing and prints the faults
   each seed gave, and the plan comes back for review: the bar is not lowered.

## Tests and evidence

- sim-core (unit): `traffic_of` reads `"none"` and a table, and refuses an absent key, another string, a table without
  a seed and an unknown key; `Exercise::from_toml` gives the same `Exercise` with and without the key. Seen red first.
- Item 1: a test (`crates/sim-core/tests/exercise.rs`) that reads each file of `data/exercises/`: `district` and
  `district_route` say traffic from `../traffic/default.toml`, the seven others `"none"`; and a sim-server test that
  `traffic_setup` turns each of the two into the shipped data with its seed.
- sim-server (unit): a scenario without `traffic` is refused with its file's name; `"none"` loads without traffic; a
  table loads with it; `traffic_setup` with a missing data file names it.
- Item 2: `every_recorded_drive_raises_exactly_its_faults_through_sim_headless` over every scenario, each saying its
  traffic; the 27 drives of the T-2151 baseline (`project/reviews/T-2151/baseline/README.md`) compare the same.
- Item 3: the new scenario, through the same test; its seed and the faults of the seeds before it in the handoff.
- The game, in the district check (`game/tests/district.gd`), two new parts beside the route drive:
  - starting `district` gives vehicles near the player within 2 s (parked cars stand from the first tick), and
    starting the check's quiet route gives none: the exercise's choice reaches the simulation through the bridge;
  - the menu's two district buttons say "in traffic" and the training ground's does not (item 4's district check).
  The ten checks without a screen pass, each with its run command and OK line.
- `cargo test --workspace`, clippy with `-D warnings` and `cargo fmt --check`, each with its exit code.

## Item 4's picture

The picture of the menu needs a window, which this session does not open: the item stays open until the owner (or a
session with a window) takes it with `./run.sh`. The start menu is about to be replaced by T-2149's (a mode, then a
vehicle); after this build, a comment on T-2149's work log says that the new menu keeps showing which drives have
traffic, through `exercise_has_traffic`.

## Documentation

- The traffic's page (T-2095's, published before this task's handoff): the choice's shape; that an exercise says it
  for the game and a scenario for a recorded drive, and why a scenario does not take its exercise's; the clean route
  in traffic. The simulation's page (T-2091's): a scenario file names its traffic. The fault engine's page: the 29
  recorded drives. `track docs touch` on each page changed.
- `driving-simulator/docs/architecture.md`, where it describes the scenario and exercise files: the traffic line,
  pointing to the traffic's page; `PROGRESS.md`'s step 5 line on traffic in the district.

## Performance, authorization, boundaries

- Performance: the game's district now simulates its traffic every tick (T-2105 measures the step); nothing changes
  on the training ground. The recorder's driver reads the view once per decision, only in a drive with traffic.
- Authorization and privacy: none; local data files.
- Boundaries: sim-core owns the choice's shape and its parsing and reads no file; sim-server owns reading files
  (`Scenario::load`, `traffic_setup`); the bridge calls `traffic_setup` and owns `exercise_has_traffic`; the game owns
  which file it starts; the recorder owns its driver. The simulation's state does not change shape: its traffic is
  `WorldConfig::traffic`, as before, so snapshots and replays are unchanged.

## Order and risks

- T-2098's change is saved as patches (`~/.local/state/awsmdb-sim-extra/T-2098/t2098-ad2-u0.patch` and
  `t2098-speed-u0.patch`), so its review base stays exact while this task edits `scenario.rs`, `record_district.rs`
  and `tests/scenarios.rs` too; this task's own change is saved the same way.
- Risk: no seed from 1 to 50 gives a clean route with a gap keeper this simple (a stop sign whose 5 s rule misjudges a
  fast vehicle). Then the recorder reports each seed's faults and the plan is revised.
- Risk: T-2149's menu lane changes `start_exercise` or the menu at the same time. It is paused until 2026-12-07
  08:00Z; this task's change to `main.gd` is a default argument and a label pass, which its builder will see.
- T-2100 (the vehicles drawn) builds on item 5: it starts `district` and gets traffic, with no argument.
