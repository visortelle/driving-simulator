---
id: 01a24d52-d360-776d-8666-85b70cf90323
title: Driving Simulator — the system model
type: topic
visibility: internal
status: current
updated: 2026-12-13T22:45Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2090
  - T-2103
  - T-2099
  - T-2106
  - T-2091
  - T-2094
  - T-2186
  - T-2188
  - T-2191
  - T-2230
  - T-2150
  - T-2231
  - T-2258
  - T-2276
  - T-2259
spec: []
code:
  - driving-simulator/crates
  - driving-simulator/data
---
# Driving Simulator — the system model

## In short

Whoever builds or reviews a task of the Driving Simulator judges it against the whole game, not only the ticket: a
person, a subagent or the external reviewer. [The project's overview](README.md) says what the game is and what the
owner has settled. This page holds the rules every change keeps: what each forbids, the test or check that keeps it,
and where it comes from. In brief:

- the simulation runs on one fixed clock, apart from the game, and the same inputs give the same states;
- a fault is judged the same way on every device and in every replay;
- a new country or a new city can be added without rewriting the game;
- a device setting changes how much is drawn, never who is on the road;
- the road network's answers depend neither on how its lines are cut nor on the order of its description;
- the traffic is simulation state, draws from no shared random stream and moves in one step for all;
- every number has a source, and no text claims that the game helps to pass an exam;
- a review's finding is answered by its class.

`project-tracker/track system driving-simulator` prints the overview and this page together. Read both before the
first task or review of a session.

## The detail

### Where a rule comes from

Each rule names its source:

- **The owner:** their words, kept unchanged in `project/reviews/T-2084/words.md`, and the decisions that record them
  (D-0162, D-0163).
- **The plan:** the ground rules of `driving-simulator/development-plan.md`, which the planning session wrote from two
  research reports on 2026-11-15, and the rules it wrote into the slices' briefs (`driving-simulator/docs/briefs/`).
- **A review:** a rule settled as the rule of a class of findings. The answers and their deciding tests are in
  `driving-simulator/reviews/`.

A rule the owner has not stated is marked **proposed**. It binds every task all the same, until a decision changes it
([what is not settled](README.md#what-is-not-settled)). A change that would bend a rule is a design change: it needs a
decision (`track decision new`), never a quiet exception in the code. Where the code does not keep a rule yet, the
rule says so under "Not kept yet", with the task that brings it.

### The game

1. **A new country or a new city can be added without rewriting the game**. The proposed means: a country and a city
   are each a pack of data, and the code names none.
   - Forbids: code that names a country or a city, or behaves by one. A country's rules and a city's streets are
     never written in code.
   - Kept by: the rules profile (`data/rules/countries/generic-right.toml`), the rules preset
     (`data/rules/presets/default.toml`), the world (`data/worlds/district.toml`) and the traffic
     (`data/traffic/default.toml`) are data, and no crate names a country. No test proves the rule.
   - Not kept yet: how a country or a city is packed and proved is designed by T-2111.
   - Source: the aim is the owner's, 2026-12-06 (D-0163). The means, packs of data, is the planning session's
     proposal, which T-2111 settles; proposed.
2. **The game draws what the simulation says; the simulation decides**. The simulation is a server written in Rust,
   and the Godot game is its client. The game sends what the player does and draws the newest state.
   - Forbids: game logic in the bridge or in the game's scripts. A client decides nothing a drive's outcome depends
     on, and no crate but `godot-bridge` knows Godot.
   - Kept by: `sim-core` depends on no Godot crate (`crates/sim-core/Cargo.toml`);
     `a_run_driven_through_the_server_equals_the_direct_run` (`crates/sim-server/tests/server.rs`); the checks
     without a screen under `game/tests/`.
   - Source: the owner, 2026-11-15 (D-0162).

### The simulation

3. **One clock**. The simulation advances in fixed steps of 1/60 s only. Its whole state is saved and restored, and
   every random number comes from a seed saved in the state. The simulation has one random source; the traffic's
   draws are keyed by the drive's traffic seed instead (rule 19).
   - Forbids, inside `sim-core`: a wall clock, threads and global state. Nor a random source whose seed is not in
     the state, an iteration order that changes results (no `HashMap`), or a float function that Rust documents as
     platform-dependent anywhere but `src/fmath.rs`.
   - Kept by: `crates/sim-core/tests/determinism.rs`. Two runs with one seed and the same inputs are equal, a snapshot
     restores to an equal state, and a run resumed from a snapshot equals the continuous run. No lint holds the
     forbidden list: the review does.
   - Source: the plan's ground rule "One clock" and slice 1's brief; proposed.
4. **The same inputs give the same states**. A tick's whole input is recorded, so a replay equals the drive and a
   take-over continues like the original.
   - Forbids: anything that changes a drive's outcome reaching the simulation other than as recorded input.
   - Kept by: `the_state_after_a_take_over_at_tick_t_equals_the_continuous_run_at_t` and
     `a_run_continued_after_a_take_over_equals_the_continuous_run` (`crates/sim-core/tests/replay.rs`);
     `a_replay_plays_with_its_own_inputs_and_a_take_over_continues_like_the_original`
     (`crates/sim-server/tests/replay.rs`). For the vehicles near the player that the game is sent:
     `the_lists_sent_do_not_depend_on_storage_and_a_replay_sends_the_drives_lists`
     (`crates/sim-server/tests/traffic_messages.rs`).
   - Source: slice 1's brief; proposed.
5. **A recording belongs to the build that made it**. Every snapshot, checkpoint and replay carries the simulation's
   build id and its rules preset. The build id is a hash of the code and manifests of `sim-core` and `road-network`,
   of the workspace's manifest and lock file, of the build script and of the compiler's version. A file of another
   build, rules preset, exercise or world is refused, and so is one whose car has other drawn dimensions. The car's
   other values are restored as the recording holds them. A refusal's message says which.

   The server also refuses a replay or checkpoint whose driven vehicle has a different class from the current setup,
   even when its drawing and required observation checks match (D-0187).
   - Forbids: playing a replay or restoring a snapshot in another build. The build id leaves out no file that decides
     a result.
   - Kept by: `crates/sim-core/build.rs`;
     `the_build_id_covers_the_build_script_and_the_compilers_version` and
     `a_new_build_script_or_compiler_gives_a_new_build_id_and_old_snapshots_are_refused`
     (`crates/sim-core/tests/build_id.rs`);
     `a_replay_or_checkpoint_of_another_preset_exercise_or_build_is_refused_with_a_clear_message`,
     `a_replay_or_checkpoint_of_another_world_is_refused`,
     `a_replay_or_snapshot_of_a_car_with_other_dimensions_is_refused`,
     `another_class_alone_is_refused` and `another_mirror_arrangement_is_refused` (`crates/sim-server/tests/replay.rs`).
   - Source: the plan's ground rule "The simulation apart"; proposed.
6. **A fault is judged the same way on every device and in every replay**.
   - Forbids: a verdict that depends on the frame rate, the wall clock or a drawing setting.
   - Kept by: the recorded drives under `data/scenarios/`, each raising exactly its faults
     (`crates/sim-server/tests/scenarios.rs`; `sim-headless <scenario> --check`). A change to the simulation keeps
     the 27 recorded drives on the same path with the same faults, against the baseline in
     `project/reviews/T-2151/baseline/`.
   - Source: slice 2's brief; proposed.
7. **A vehicle's existence never depends on a device setting**. A setting changes how much is drawn, never who is on
   the road. A scored drive locks the settings that could change its result, and records them.
   - Forbids: a client setting that adds, removes or changes a road user, or changes a verdict.
   - Kept by: the settings check, `driving-simulator/game/tests/settings.gd` (parts D to F). A drive recorded under one
     set of settings is played after every setting was changed, and it reaches the same tick, pose, faults, finish and
     road users nearby. The settings check leaves the key and gamepad bindings at their defaults; the controls check,
     `driving-simulator/game/tests/controls.gd` (part F), changes every one the player can change, and the drive it
     recorded reaches the same state. The setting for how many vehicles are drawn (T-2102) comes with a test that a
     drive is the same at every level.
   - Source: the plan's ground rules; proposed. It answers the owner's question of 2026-11-15, whether phones can run
     the same model with relaxed settings the player can set.
8. **Every number has a source**. Each value shipped carries its source, licence, date and quality grade, stated in
   its data file.
   - Forbids: a number in a data file without them; a tuned number passed off as a measured one.
   - Kept by: every file under `data/vehicles`, `traffic`, `rules`, `worlds` and `exercises`, whose first comment gives
     the four after the labels `Source:`, `Licence:`, `Date:` and `Grade:` or `Grades:`. A file whose grades differ says
     which value has which: beside the value, at the head of its table, or in its header. The grades mean the same
     everywhere: A official or measured, B a typical published value, C an estimate or tuned, D a design choice. The
     test `every_data_file_states_the_source_licence_date_and_grade_of_its_values`
     (`crates/sim-core/tests/data_provenance.rs`) refuses a file that lacks a field, naming both. Whether a grade is
     true to its source, the review checks.
   - Source: the plan's ground rule; proposed.
9. **Licences**. Code that ships in the game is under `MIT`, a `BSD` licence, `Apache-2.0` or `Zlib`, plus gdext
   under `MPL-2.0`, whose files are never modified. Nothing ships under `GPL`, `LGPL` or `AGPL`, and the whole
   dependency tree is audited.
   - Forbids: a dependency under another licence; a modified gdext file.
   - Kept by: `driving-simulator/THIRD_PARTY.md`, kept by hand; no tool audits the tree yet.
   - Source: the plan's ground rule and slice 1's brief; proposed.
10. **No real map data in the designed city's file**. It starts empty, so a map's licence does not reach it.
    - Forbids: OpenStreetMap's or any other map's data in that file.
    - Kept by: nothing to check yet: the designed city does not exist (T-2114, which waits on the owner's D-0165).
      Today's district is generated from a short invented description (`data/worlds/district.toml`).
    - Source: the plan's ground rule; proposed.
11. **No claim of passing**. No text of the game or of a store states or suggests that the game helps to pass an
    exam, saves lessons or counts toward a licence. No text presents the placeholder rules as a country's law.
    - Forbids: such a text in `data/text/texts.csv` or anywhere the player reads.
    - Kept by: `every_fault_kind_and_exercise_has_its_texts_once` (`crates/sim-core/tests/texts.rs`) rejects "exam",
      "licence", "license", "lesson", "driving test" and the words "law", "laws", "official" and "national".
      [`practice_profile_text`](sim-game/checks.md#the-checks-without-a-screen) checks the menu and drive against the selected profile.
    - Source: the plan's ground rule and slice 2's brief; proposed. The owner's aim is that the game helps in a real
      exam ([what is settled](README.md#what-is-settled)). This rule is about what the game claims, not what it aims
      at.
12. **Done means measured**. A stage ends with tests and measurements. A claim of speed or cost comes with the command
    that measured it, the machine and the date.
    - Forbids: a number on a page or in a handoff without them.
    - Kept by: the review.
    - Source: the plan's ground rule; proposed.

### The road network

The review of slice 3 settled five rules, each as the rule of a class of findings. Each is walked by a seeded test
that prints its seed when it fails. Source of all five: a review; proposed.

13. **The network's answers never depend on how its lines are cut**. A place is projected on a whole centre line, and
    whatever looks along lanes walks them by distance. A tie between joined lanes is decided by geometry, never by an
    id.
    - Forbids: an answer decided per stretch of a lane; a tie broken by an id.
    - Kept by: `the_networks_answers_do_not_depend_on_how_its_lines_are_cut` (`crates/district-gen/src/tests.rs`),
      `every_district_drive_is_judged_the_same_however_the_lines_are_cut` (`crates/sim-server/tests/scenarios.rs`),
      `the_traffic_does_not_depend_on_how_the_lanes_are_cut` (`crates/sim-core/src/traffic_tests.rs`).
    - Not kept yet: the game draws a broken line with a rhythm that restarts at each lane's end. [The road network's
      page](sim-world/README.md#known-gaps) records it with the way to reproduce it; T-2179 brings it.
14. **A verdict at a line belongs to the line across the approach and its signal group**. One walk finds what lies
    ahead of a place: the stop lines (`RoadMap::stop_lines_ahead`) and the junction paths (`RoadMap::paths_ahead`).
    One function says which lane owns a place (`lane_under`).
    - Forbids: a second search for lines ahead or for the lane that owns a place.
    - Kept by: `an_amber_is_judged_by_where_and_how_fast_the_car_was_when_it_came_however_the_road_is_cut`
      (`crates/sim-core/src/street_tests.rs`: seeded drives, the verdict worked out by the test from the profile);
      `the_paths_ahead_are_each_listed_once_at_their_shortest_distance_however_the_lanes_are_cut`
      (`crates/road-network/src/tests.rs`).
15. **A network is refused unless every reference points to something of its own** (`Network::check_owners`). Each
    approach has one source for its signal, and connections meet within 5 cm.
    - Forbids: loading a network with a dangling or foreign reference, two controls for one approach, or ends that do
      not meet.
    - Kept by: `every_reference_out_of_range_or_not_its_own_is_refused_by_name` and
      `a_path_whose_ends_do_not_meet_its_lanes_is_refused` (`crates/road-network/src/tests.rs`).
16. **The network does not depend on the order of its description**. The generator puts the description in one order
    first, and refuses what only the order could decide.
    - Forbids: two streets, routes, junctions or bays that only their order tells apart.
    - Kept by: `the_network_does_not_depend_on_the_order_of_its_description` (`crates/district-gen/src/tests.rs`:
      seeded shuffles give the same pack, byte for byte).
17. **A row of the fault list belongs to one recording**. Choosing a row sends the epoch its list was read in. In any
    other epoch the server declines, and the client leaves things as they were.
    - Forbids: playing a row of a list read before the drive changed.
    - Kept by: `every_ordering_keeps_the_timeline_rule`, whose seeded walk chooses rows too, and
      `review_s3_5_f2_a_row_chosen_while_a_replay_loads_is_refused` (`crates/sim-server/tests/timeline.rs`).

### The traffic

The seven rules of slice 4's brief, which the planning session wrote before the traffic was built. The code is
`crates/sim-core/src/traffic.rs`, with its data and its map below it in `traffic_data.rs` and `traffic_map.rs`; its
numbers are in `data/traffic/default.toml`. Source of all seven: the plan; proposed.

18. **The traffic is simulation state on the fixed clock**. It is part of the state: complete in snapshots, simulated
    again in replays, the same on every device. The client decides nothing about it.
    - Forbids: traffic held or moved by the client.
    - Kept by: the traffic is a field of the state that a snapshot saves whole (`crates/sim-core/src/lib.rs`).
      `a_snapshot_in_the_middle_of_traffic_resumes_like_the_uninterrupted_run` and
      `a_replay_in_traffic_reaches_every_key_frame_and_a_take_over_continues_like_the_drive`
      (`crates/sim-core/tests/traffic_replay.rs`) carry a drive in traffic through both, seeded. A re-cut network is
      rule 13's test `the_traffic_does_not_depend_on_how_the_lanes_are_cut`.
19. **No shared random stream**. Every draw is a function of the drive's traffic seed, the vehicle's identity and a
    counter of its own. Who arrives where and when, with which route, vehicle and driver, does not depend on what the
    player or another road user does. Nor does it depend on how many vehicles are simulated. A blocked entry delays
    its arrivals in order and drops none.
    - Forbids: a draw from a stream that other draws advance.
    - Kept by: `the_arrivals_do_not_depend_on_the_player` (`crates/sim-core/src/traffic_tests.rs`). Its arrivals
      are the same without the player, with it standing in the main road and with it blocking an entry; the blocked
      entry's vehicles come in order, none dropped. That no other road user and no count of vehicles changes a draw
      follows from the keyed draws (`traffic::draw`); no test walks it.
20. **One step for all**. Each step reads the state as it was at the start of the step, then writes. The order in
    which vehicles are stored or visited changes nothing.
    - Kept by: `the_order_of_storage_changes_no_byte_of_the_state` (`crates/sim-core/src/traffic_tests.rs`). For
      the vehicles near the player that the game is sent:
      `the_lists_sent_do_not_depend_on_storage_and_a_replay_sends_the_drives_lists`
      (`crates/sim-server/tests/traffic_messages.rs`).
21. **Plain arithmetic only**: add, subtract, multiply, divide, square root, compare.
    - Forbids: a logarithm, an exponential or a trigonometric function in the traffic.
    - Kept by: the review; no lint.
22. **Who gives way to whom is worked out once**. One table over the pairs of conflicting junction paths
    (`GiveWay`) is built from the network and the rules profile. One function (`waits_for`) reads it for every road
    user, the player's car included.
    - Forbids: a second place that decides priority.
    - Kept by: `the_players_car_and_a_vehicle_in_its_place_are_given_way_to_alike` and
      `never_two_road_users_on_conflicting_paths_at_once` (`crates/sim-core/src/traffic_tests.rs`).
    - Not kept yet: the fault engine does not read the table; designing that is T-2109.
23. **Parameters are data**. Everything the drivers do by numbers is in `data/traffic/default.toml`, versioned, with
    its sources, and carried with the drive's seed.
    - Forbids: a number of the driver model in code. What stays in code is the step (the simulation's) and the rest
      speed (the fault engine's).
    - Kept by: `the_driver_model_is_its_formula_with_the_datas_numbers` (`crates/sim-core/src/traffic_tests.rs`).
24. **Relax quantities, not behaviour**: rule 7 as the traffic keeps it. A client may come to set how many vehicles
    are drawn; nothing a client sets changes the traffic.

### How a review is answered

25. **A finding is answered by its class**. Before a fix, name the class the case belongs to. At the second case of a
    class, do not patch the case. Write the rule that covers the class and make the code keep it. Add a seeded test
    that walks the class and prints its seed when it fails.
    - Forbids: patching the second case of a class one case at a time.
    - Kept by: the review: each round's answers in `driving-simulator/reviews/` name the class of every finding.
    - Source: the planning session's notes at the end of slice 3, written into slice 4's brief; proposed.

### Where the rules' detail is

The design behind these rules is in `driving-simulator/docs/architecture.md` today. It moves to one page per
capability: the simulation (T-2091), the car (T-2092), the rules and faults (T-2093), the road network (T-2094), the
other drivers (T-2095) and the game (T-2096). A rule stays stated here once; a capability's page cites it by its
number.

How large each module of the code is against the shared size guide, with the traffic's split plan, is on
[the modules page](modules.md).
