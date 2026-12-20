# Progress: the instrument cluster; slice 4 (other drivers, in progress), slices 3, 2 and 1 below

The step log of the build slices, newest first. Each step says what works, how it was checked (the command and its
result) and what is blocked. Commands run from this folder; `NIX` stands for
`nix develop .. --command`. `GODOT` stands for
`~/.local/share/driving-simulator/tools/godot --headless --path game --log-file "$PWD/local/logs/<name>.log"`
(slice 2 up to review round 4); since review round 5 every Godot check runs through `./run.sh`.

## The instrument cluster (2026-12-06), between slices

The owner asked for a display of every element the car has: a speedometer, a rev counter if it is needed, the gear,
and the rest. Built in the main session, not by a builder lane, and not reviewed by Codex.

What works:
- **`game/instruments.gd`**, at the bottom right, replacing the speed, selector and limit in the top line, the two
  arrows and the lights sign at the top right, and the hazard, wipers and horn words:
  - a speedometer from 0 to 200 km/h with the number in its middle, amber above the limit, and a red mark on the
    dial at the speed limit where the car is;
  - the limit as a round sign, and the selector P R N D with the position engaged;
  - eight lamps with captions: both indicators and the hazard lights (flashing with the simulation's flash), the
    handbrake, dipped beam, main beam, the wipers (with their speed) and the horn.
- It reads only the bridge's view of the state shown, so a replay shows what was recorded.
- **The handbrake travels in the state** (protocol version 7): `Vehicle` keeps whether the handbrake was applied in
  the last tick, like the brake lamps; `ControlsState.handbrake`; `SimBridge.handbrake()`.
- The keys' help at the bottom left now has five shorter lines, wrapped beside the cluster.
- **No rev counter.** The car is an automatic with a force and power model and no engine speed or gears, so any
  needle would be invented in the game. It belongs with a gearbox in the simulation, a manual one being step 7 of
  slice 3 (not built).

How it was checked:
- `the_view_shows_the_handbrake_of_the_last_tick_and_a_reset_releases_it` (sim-core, vehicle). The replay tests
  compare whole snapshots, which now hold the handbrake as well.
- `NIX cargo test --workspace`, `NIX cargo clippy --workspace --all-targets`, `NIX cargo fmt --all -- --check`:
  245 passed, 0 failed, 1 ignored (the long run for hours); no clippy warnings; formatted.
- `game/tests/instruments.tscn` (new): INSTRUMENTS OK. The cluster's speed equals the simulation's at 24.4 km/h,
  with limit 50 and D. Main beam, the handbrake, the hazard lights (lit and dark with the flash), the horn and the
  slow wipers light their lamps and go dark again. In the replay the handbrake lamp lit at tick 126 with the live
  handbrake released.
- The other nine Godot checks of the README, run one after another: SMOKE, DRAWING, PATHS, EXERCISE, STOP SIGN,
  EXERCISE CHANGE, REWIND FINISH, DISTRICT and STREET DRAWING all OK.
- `./run.sh -- --screenshots=<dir>`: 28 pictures, the new `instruments.png` among them, looked at: every lamp lit
  as asked, the captions apart, the help clear of the cluster.

Not done: nobody has driven with it by hand, and no reviewer has read it.

## Slice 4, review round 2 (2026-11-17)

All eleven findings are confirmed and fixed. Thirteen tests (F2 has three cases) were written before any fix, and all
failed on the unchanged code. Details are in `reviews/slice-4-round-2.md`. As the coordinating session asked, each is
named with its class:
- **Settled as a class:** eight findings. Each rule is written in `docs/architecture.md` and kept by the code. Each
  is walked by a seeded test that prints its seed, with the reviewer's case kept beside it (`round2` in
  `traffic_tests.rs`, F3's case in `street_tests.rs`, F7's in `lib.rs`):
  - **E. Junction exclusion** (F1, with round 1's F5): a step decides in two phases, there is one standoff winner per
    junction, and a grant reserves its path. Walked by `never_two_road_users_on_conflicting_paths_at_once`.
  - **A** (F2): stop memory, admission and crossings no longer depend on where lanes are cut. Walked by
    `the_traffic_with_the_player_does_not_depend_on_how_the_lanes_are_cut`.
  - **D** (F3): a line's probe counts on the lanes joined before it, however short. Walked by
    `every_line_at_the_end_of_a_short_piece_is_still_judged`.
  - **B** (F5): the player's car is measured from its front. Walked by
    `the_players_car_and_a_vehicle_in_its_place_are_given_way_to_alike`.
  - **C** (F8): `street::amber_excused` holds the profile's amber rule, policy included. The amber walk runs under
    both rules.
  - **G. The clear-junction check is defined by the junction alone** (F9, with round 1's case in my own check).
    Walked by `the_clear_junction_check_is_defined_by_the_junction_alone`. It found the player's car still disabling
    the check anywhere within 60 m, and that is fixed. One long run lasts 16 minutes, so the 15-minute deadline is
    reached.
  - **F. The geometry checks see the footprint each vehicle occupies** (F10, with round 1's F14): no allowance for
    curves, and colliders compared by corners, height and size. Walked by
    `the_geometry_checks_see_the_footprint_each_vehicle_occupies`. The strict band check found a box laid along the
    direction at its middle 3.1 cm out of its band, so boxes now lie from rear to front.
  - **Rule 6** (F11, with round 1's F13): no floor under the desired speed. Walked by
    `the_driver_model_is_its_formula_with_the_datas_numbers`.
- **Settled as a case:**
  - **F4:** the hard limit holds with the front exactly on a line. Walked anyway by
    `a_front_exactly_on_a_line_it_must_stop_at_stays`.
  - **F6:** no entering a junction or a crossing without room before the first line where the driver may have to
    stop. One function, `through`, is read by `room_after` and `free_beyond`. The crossing the claim names got its own
    test, red on the junction fix alone, green now.
  - **F7:** `Traffic::check` follows every index the step and the view follow, tested by a table of six damages.

How it was checked:
- the deciding tests, red on the unchanged code and green after;
- `NIX cargo test -p sim-core --lib`: 134 passed, 1 ignored (the long run for hours), in 93 s;
- `NIX cargo test --workspace`: green, 25 test binaries;
- `NIX cargo clippy --workspace --all-targets`: no warnings. `NIX cargo fmt --all`: clean;
- **refused commands:** two of my commands were refused, an `echo` of the exit status after each cargo command, and
  `head` with `git diff` in a pipe. I tried no variants. I ran each cargo command alone, with its output saved in
  the scratch directory, and read the results there.
- **`target/` passed 8 GB twice.** Each time I listed what I would remove, then removed only that:
  - `target/debug/incremental` (793 MB), which brought it to 8.0 GB;
  - fifteen test executables of earlier builds (15 and 16 November) in `target/debug/deps`: the old binaries of the
    sim_core, replay, scenarios, timeline, district_gen and road_network tests. That brought it to 7.6 GB.
  - After the last builds it was 8.5 GB, and I removed `target/debug/incremental` again (862 MB). It is now 7.8 GB.
  The incremental cache is rebuilt as needed.

Known issue, new: F6's rule has a limit. A driver waits before a junction or a crossing until it can go through the
line beyond without stopping. Behind a stop or give-way line (or no sign) closer than a vehicle's length and gap,
that never comes, and drivers wait for ever. The district has no such place. The remedy, a setup check that refuses
such a world, is not built (reason in the answers). Closed by T-2106 (2026-12-06): the set-up refuses such a world.

Still open: step 5 (the game showing the traffic), the rest of step 6, and step 7, as listed below.

## Slice 4, review round 1 (2026-11-17)

All fourteen findings are confirmed and fixed. Twelve were confirmed by a test that failed on the unchanged code,
and F5 and F11 by reading it. Details are in `reviews/slice-4-round-1.md`. As the coordinating session asked, each is
named with its class:
- **Settled as a class:** nine findings, as four classes plus rules 3 and 6. Each rule is written in
  `docs/architecture.md`, kept by the code and walked by a seeded test that prints its seed:
  - **A. The traffic walks the road by distance** (F1, slice 3's rule 1). Walked by
    `the_traffic_does_not_depend_on_how_the_lanes_are_cut`, which found two more members: the look-ahead was bounded
    where links began, and a cut crossing gave each piece a wrong stretch.
  - **B. The player's car is a road user like any other** (F2, F3, F9). Its footprint occupies every lane and path
    it covers; one meaning of the give-way table (`waits_for`) applies to everyone; arrivals enter clear of it.
    Walked by `the_players_car_is_a_road_user_like_any_other`.
  - **C. The traffic and the fault engine judge an amber and a stop with one function each** (F6, F8). Walked by
    `the_traffic_and_the_fault_engine_judge_amber_and_stops_alike`.
  - **D. A line belongs to the lane it lies across, within the network's tolerance** (F10). Walked by
    `every_line_moved_within_the_tolerance_is_still_judged`.
  - **Rule 3** (F12): canonical storage, compared byte for byte with the physics stepped.
  - **Rule 6** (F13): the last behavioural numbers moved to the data (version 2), and parked vehicles have their
    declared sizes.
- **Settled as a case:**
  - F4: a vehicle on a sibling path is followed only while it is ahead;
  - F5: the standoff winner keeps its grant until it is on its path;
  - F7: no forced acceleration through an amber;
  - F11: a contact records the size of the player's velocity;
  - F14: the checks test every box against its bands, and every collider against its vehicle.
- Every reviewer's case is kept as a named regression case (`round1` in `traffic_tests.rs`, and F10's test in
  `street_tests.rs`).

How it was checked:
- the deciding tests, red on the unchanged code and green after;
- `NIX cargo test -p sim-core --lib`: 112 passed, 1 ignored (the long run for hours); the traffic tests take about
  80 s, the player class test 76 s of it;
- `NIX cargo test --workspace`: green, 25 test binaries;
- clippy, with the examples, and fmt clean;
- `target/` reached 8.4 GB. I listed it and removed only `target/debug/incremental` (878 MB, rebuilt as needed). It
  is now 7.8 GB, most of it test binaries of earlier builds under `target/debug/deps`.

Still open: step 5 (the game showing the traffic), the rest of step 6, and step 7, as listed below.

## Slice 4: other drivers (2026-11-17), stopped at the three-hour mark

The review of slice 3's sixth round came first (below); then steps 1 to 3 of the brief in the simulation and the contact
fault of step 4. The work stopped at the brief's three-hour mark, with the workspace building and every test
passing.

What works:
- **Drivers on lanes** (`crates/sim-core/src/traffic.rs` with `traffic_data.rs` and `traffic_map.rs`, data `data/traffic/default.toml`):
  - arrivals at the entry lanes on a schedule fixed by the seed, with routes drawn from the turning shares;
  - the Intelligent Driver Model, with the lane's limit and the curve's speed;
  - stopping for red, and for amber by the profile's rule; leaving at the lanes that go out;
  - vehicles as kinematic boxes in the physics, and parked cars in a share of the bays.
- **Junctions without lights:** the give-way table (rule 5), the gaps from the data, the full stop at a stop sign, no
  entering a junction or a crossing without room to leave it, never two vehicles on conflicting paths, and the
  standoff rule.
- **The player among them:** a leader anywhere in the strip a driver is about to sweep; at junctions, priority by
  the lane it is on, for every path it could take; inside a junction, it keeps everyone out.
- **A contact is never silent:** `vehicle_contact` (preset version 5, `ends_drive = true`), raised from the
  physics' contact pairs with the place and both speeds, worded in `data/text/texts.csv`.
- The seven rules and the model are in `docs/architecture.md`.

How it was checked (`NIX cargo test -p sim-core --lib traffic`, 43 s; then the whole workspace):
- `traffic_keeps_its_rules_over_several_seeds`: three seeds, 10 simulated minutes each, checked after every step:
  no two vehicles overlap, none passes a line on red, every vehicle stays within its lane or path, every vehicle
  leaves within 15 minutes, and nobody waits more than 10 s at a junction with no other vehicle within 60 m. Each
  seed ran 76 to 80 arrivals, up to 56 vehicles at once.
- `nobody_drives_into_the_standing_player_and_the_queue_clears_after_it`: the player's car at six seeded places, in a
  lane, half across one and inside a junction, for six minutes each. No vehicle touched it, and the queue behind it
  moved on once it was taken away.
- `the_arrivals_do_not_depend_on_the_player` (rule 2): the same arrivals without the player, with it in the main
  road, and with it blocking an entry. The blocked entry's vehicles came in order, none dropped.
- `the_order_of_storage_changes_nothing` (rule 3): the vehicles stored in reverse before every step give the same
  state.
- `NIX cargo test --workspace` green (25 test binaries, the recorded drives among them, on preset version 5);
  clippy, with the examples, and fmt clean.
- `target/` reached 8.3 GB. I listed it and removed only `target/debug/incremental` (987 MB of incremental
  compilation cache, rebuilt as needed), which brought it back under the 8 GB line (7.7 GB after the last test run).

What the runs taught:
- trucks are left out: an 8.5 m box on a 6.6 m right turn sweeps 1.4 m into the lane beside;
- "room to leave" counts every vehicle on the lane after the junction, not only slow ones (a vehicle that followed a
  moving queue in got stuck in the junction);
- the amber decision includes room to leave and is then kept, and red always means stop.

What is left (not built yet), in the brief's order:
- **Step 4:** The recorded contact in `data/scenarios/district-contact.toml` opens in replay. T-2098 tested
  `ends_drive` through the simulation and added both speeds to the messages in protocol version 9.
  The fault list shows both recorded speeds in the chosen unit (T-2279).
  The headless check `game/tests/contact_details.tscn` compares them in replay and after take-over.
- **Step 5:** Protocol version 8 carries nearby vehicles (T-2099). The district's free drive and route have traffic
  (T-2101). The game draws boxes with brake lights and indicators (T-2100, checked by `game/tests/traffic.tscn`).
  The [window checks](../docs/driving-simulator/sim-game/checks.md#the-checks-that-need-a-window) on 2026-12-13
  produced five pictures with 20 vehicles nearby and measured all three views with at least 50 nearby.
  The setting for how many vehicles are drawn remains open.
- **Step 6:** the recorded drives in traffic are built: every scenario says its traffic, and the contact (T-2098)
  and a clean drive of the route (T-2101) have it; so are rule 1 of slice 3 for the traffic (cut lanes, the same
  paths and timing) and the snapshot and replay fingerprints with traffic (T-2103), and the measurement of a step
  for 100, 500 and 2,000 vehicles, on a Mac, not a phone (T-2105); the rest is not built yet:
  - a long run for hours that holds: run by hand on five seeds (T-2104), `traffic_keeps_its_rules_for_hours`
    stops on each within 23 simulated minutes, with a vehicle that has not left within 15, because more vehicles
    are routed into the protected left at the traffic lights than its green carries;
- **Step 7:** not started.
- **The player's car crawling** along a lane, across a lane line and through a junction is walked by
  `no_driver_drives_into_the_players_car_crawling` (T-2104). The traffic tests that run on every push take about
  36 s together under nextest in the debug build: the standing-player test a minute per case, the several seeds 16, 6 and 6
  minutes. Their full lengths are twins run by hand (`docs/driving-simulator/sim-traffic/checks.md`).

## Slice 3, review round 6 (2026-11-17), handled before slice 4

Six findings; each verified by a test written first and run on the unchanged code, all confirmed. F1 to F5 are fixed,
each as the rule of its class, and F6 stays a known issue (below). Details in `reviews/slice-3-round-6.md`:
- **F1:** a stop line's kind must be the control of every path from its lane: one source for an approach's signal.
- **F2:** connections must meet within 5 cm: path ends, lanes joined end to end, a stop line across its lane's end.
- **F3:** ties between joined lanes are decided by geometry (half-open joints; the line halving a bend), never by
  an id.
- **F4:** one function (`lane_under`) says which lane owns a place, for the amber, the crossing and the stop.
- **F5:** a route's finish zone runs on along the lanes joined after its end, however they are cut.

How it was checked:
- the five deciding tests, red before and green after; F5's against the old route code, put back for that run;
- the class walks:
  - rule 3: 300 seeded corruptions with their reciprocal references repaired, all refused;
  - rule 1: a network of joined lanes with plain bends and changing limits, the direction compared too;
- `NIX cargo test --workspace` green (25 test binaries).

## Slice 3, review round 5 (2026-11-17), the last round of slice 3

All five findings were verified by a test written first and run on the unchanged code: each failed, so all are
confirmed, and all are fixed. Per finding, the verdict, the deciding test and the change are in
`reviews/slice-3-round-5.md`. Following the coordinating session's notes, each fix is the rule of its class. Each
rule is written in `docs/architecture.md` and walked by a test of its own:
- **Rule 1 (F3):** the network's answers never depend on how its lines are cut:
  - whole-line projection, with start and end decided for the lanes joined end to end;
  - walks along lanes by distance; route progress counted in junctions.
- **Rule 2 (F1):** an amber is decided when it begins, for every line of its group along the car's way out to the
  stopping distance (`RoadMap::stop_lines_ahead`); the memory is per group and per line across the approach.
- **Rule 3 (F4):** a network is refused unless every reference points to something of its own.
- **Rule 4 (F5):** the generator puts the description in one order first, and refuses what only the order could
  decide; pavements are set back over bays in order along the street.
- **Rule 5 (F2):** choosing a fault row sends the epoch its list was read in (protocol version 6); in any other
  epoch the server declines.

How it was checked:
- the five deciding tests, each red before its fix and green after: F1 and F3 to F5 in sim-core, road-network and
  district-gen, F2 in sim-server;
- the class tests, each printing its seed on failure:
  - the seeded network answers on cut and densified networks (district-gen);
  - the district drives driven again on them (sim-server);
  - 160 seeded amber drives (sim-core);
  - the table of 27 corrupted references (road-network);
  - 12 seeded shuffles of the description (district-gen);
  - the ordering walk with "choose a row" (sim-server, now 160 sequences);
- the district's eleven drives still raise exactly their faults on the reordered district, and the route drive
  finishes clean; none needed recording again;
- `NIX cargo test --workspace` green (25 test binaries); clippy, with the examples, and fmt clean;
- through `./run.sh`, the nine Godot checks pass: smoke, drawing, paths, exercise, exercise change, stop sign,
  rewind finish, district, street drawing.

### Known issues (left at the end of slice 3; updated by review round 6)

- **Review 6, F6: the broken lines' rhythm restarts at each lane's end** (rule 1, the dash pattern).
  - What goes wrong: a lane cut into stretches is painted with another rhythm. Stretches shorter than a dash (3 m)
    are painted whole, so a broken line looks solid. Where two lanes share a line, the lower id draws it.
  - How to reproduce: give `street_drawing.tscn`'s 60 m two-way street as one-metre lanes, joined end to end with
    their neighbours named both ways. All 116 samples are painted instead of about 58.
  - What it needs: the bridge gives each lane's distance along the lanes joined end to end; `_line_along` starts its
    rhythm there; the drawing lane is chosen by geometry.
- **Corrected (review 6, F3): ties in lane matching.** The entry here said that only points exactly as near two
  lanes, with no area, were affected. That was wrong: outside a plain bend between joined lanes a whole sector is as
  near both, and a cut changed its answer. Round 6 decides such ties by geometry (the half-open joint, and the line
  halving the bend). Any other tie goes to the lane the point is on the left edge of, then by direction. An id
  decides only between lanes of the same direction, equally near, with the point on the left edge of both, which
  lanes side by side never give.
- **Closed (review 6, F4):** the stop no longer has a search of its own. It reads the walk of rule 2 from the lane
  that owns the front's place, as the amber and the crossing do.

## Slice 3, review round 4 (2026-11-17)

All six findings were verified by a test written first and run on the unchanged code: each failed, so all are
confirmed. All are fixed; none is deferred. Per finding, the verdict, the deciding test and the change are in
`reviews/slice-3-round-4.md`. In short:
- **F1:** an amber is remembered per signal group while it lasts, so moving into the lane beside does not decide
  it again.
- **F2:** a stop counts for the whole stop line across the approach.
- **F3:** each line between lanes crossed is a crossing of its own, even with no moment clear in between.
- **F4:** every corner over a line is judged.
- **F5:** a route moves into the lane beside only after its start, with 20 m of room. A route now records its
  start (network pack format 2), and the map draws it from there.
- **F6:** broken lines keep their rhythm however finely the centre line is given.

How it was checked:
- the new tests, each red before its fix and green after:
  - sim-core: the amber under one group, the stop across the approach, from the divider onto the centre line,
    the rear over the solid stretch;
  - district-gen: the route starting too late;
  - the Godot check `street_drawing.tscn`: a point every metre, 58 of 116 painted, was 116;
- the new regression test of the map's line beginning at the route's start;
- the district's eleven drives recorded again, each raising exactly its faults, the route clean and finished;
- `NIX cargo test --workspace` green; clippy, with the examples, and fmt clean;
- through `./run.sh`, the nine Godot checks pass.

## Slice 3, review round 3 (2026-11-17)

All six findings were verified by a test written first and run on the unchanged code: each failed, so all are
confirmed. All are fixed; none is deferred. Per finding, the verdict, the deciding test and the change are in
`reviews/slice-3-round-3.md`. In short:
- **F1:** the stop and the amber are recorded for the line ahead found by the same half-open span as passing, so a
  stop made where two lines meet counts for the line then passed.
- **F2:** a red line passed where turning on red is allowed is a red light as soon as the front is back behind it,
  also over the lane beside.
- **F3:** a crossing astride a line goes on being judged stretch by stretch, however long it lasts.
- **F4:** coming out of a bend (or a junction straight on) in the lane beside is no turn.
- **F5:** a route that could only move over across a solid line is refused.
- **F6:** street memory naming a lane the network does not have is refused, also inside a snapshot.

My first test for F2 passed on the unchanged code because its path was not the reviewer's; with the reviewer's
path (the front over the lane beside before it comes back) it failed.

How it was checked:
- the new tests, each red before its fix and green after:
  - sim-core: the stop where two lines meet, backing into the lane beside, three stretches astride, the bend into
    the lane beside, the remembered lane out of range (also through a snapshot);
  - district-gen: the route refused;
- the district's eleven drives recorded again, each raising exactly its faults, the route clean and finished;
- `NIX cargo test --workspace` green; clippy, with the examples, and fmt clean;
- through `./run.sh`, the nine Godot checks pass.

## Slice 3, review round 2 (2026-11-16)

All seven findings were verified by a test written first and run on the unchanged code: each failed, so all are
confirmed. All are fixed; none is deferred. Per finding, the verdict, the deciding test and the change are in
`reviews/slice-3-round-2.md`. In short:
- **F1:** a stop line's span is half-open, so a crossing where two lines meet passes one of them: one red light,
  not two.
- **F2:** a red line passed where turning on red is allowed, then backed out of, is a red light; it is never left
  for a later turn to settle.
- **F3:** a crossing of a line between lanes is judged by the line on the side it began from, so a line that may
  be crossed from one side only is judged the right way round.
- **F4:** the route moves into the left-turn lane on the stretch before it, across the broken line, and the map
  draws it there. The overlay now lives in `sim_core::route`, where it is tested.
- **F5:** bends join their lanes lane by lane; no lane is cut off.
- **F6:** `Network::check` refuses a plan in which a group's green or amber meets a conflicting group's, round
  the end of the cycle too.
- **F7:** a line that differs from one side to the other is drawn as each lane's own, side by side, whatever the
  lanes' numbers.

How it was checked:
- the new tests, each red before its fix and green after:
  - sim-core: one crossing where two lines meet, the red line backed out of, the one-sided line, the route's
    line on the map;
  - district-gen: the bend, the route's lane change;
  - road-network: the green during an amber;
  - the Godot check `street_drawing.tscn`: one-sided line `[[58, 116], [58, 116]]`, was `[[0, 0], [0, 0]]`;
- the district's eleven drives recorded again, each raising exactly its faults, the route clean and finished;
- `NIX cargo test --workspace` green; clippy, with the examples, and fmt clean;
- through `./run.sh`, the nine Godot checks pass;
- the screenshots were taken again.

## Slice 3, review round 1 (2026-11-16)

All eleven findings were verified by a test written first and run on the unchanged code: each failed, so all are
confirmed. All are fixed; none is deferred. Per finding, the verdict, the deciding test and the change are in
`reviews/slice-3-round-1.md`. In short:
- **F1:** signal plans are built from the conflict table: each minor approach has its own phase, and the
  district's cycle is 77 s. `Network::check` refuses conflicting greens.
- **F2:** a replay or checkpoint of another world (no network, another network, another profile) is refused.
- **F3:** a stop line is passed when the front goes beyond it, not when it reaches it.
- **F4:** inside a junction the speed limit is the one of the lane the car came from.
- **F5:** a solid line under a corner on the next stretch is seen.
- **F6:** backing into a one-way street at its no-entry end is a no-entry fault.
- **F7:** junction sides without a street end at the kerb, so no pavement is carriageway.
- **F8:** turning on red is judged where the profile allows it: a kerb-side turn after a stop.
- **F9:** a centre line is painted once, so broken stays broken.
- **F10:** no kerb across bay entrances; bays now lie side by side with no strip of ground between them.
- **F11:** both directions of a street are cut at the same points, and neighbours name each other.

How it was checked:
- the new tests, each red before its fix and green after:
  - district-gen: conflicting greens, junction sides, neighbours;
  - road-network: refusals;
  - sim-server: another world's replay and checkpoint;
  - sim-core: the line, the limit in a junction, the solid line ahead, backing into Mill lane, the pavement
    beyond a T, turning on red;
  - the Godot check `street_drawing.tscn` (centre line 58 of 116 samples painted, was 116; kerb across the bays
    at 0 of 176, was 176; behind them 176 of 176, was 0);
- the district's eleven drives recorded again on the corrected network, each raising exactly its faults, the
  route clean and finished;
- `NIX cargo test --workspace` green; clippy, with the examples, and fmt clean;
- through `./run.sh`, the nine Godot checks pass: smoke, drawing, paths, exercise, exercise change, stop sign,
  rewind and finish, district, street drawing;
- the screenshots were taken again.

## Slice 3, where it stands (2026-11-16)

Steps 1 to 6 of the brief are done, each green before the next (entries below). Step 7 (a roundabout; the manual
gearbox with a clutch and a hill start) is not started: the budget went to verifying steps 1 to 6.

The done line:
- tests pass through the nix shell, and `./run.sh` opens the game;
- the district can be driven, and its lights change (the Godot check `district.tscn` sees green, amber and red, and
  the drawn lamps follow);
- each fault of step 4 has a recorded drive, appears in the list with its place and words, and opens in the
  replay;
- the eight Godot checks pass;
- `README.md`, `docs/architecture.md`, `THIRD_PARTY.md` and this file are current.

Nothing is blocked. Known issues: none open from the reviews; what slice 3 leaves open is listed in
`docs/architecture.md` (no traffic, fixed-time signals, square junctions, version-0 street faults, no sound).

Housekeeping: `target/` had grown to 8.1 GB, over the 8 GB line. Only the compiler's incremental cache
(`target/debug/incremental`, 2.2 GB, which cargo rebuilds as needed) was removed, after listing the folder's parts
and with no build running; `target/` is 5.9 GB now.

## Slice 3, step 6: tests through the district (2026-11-16)

- **Recorded drives**: eleven new scenario files `data/scenarios/district-*.toml`:
  - one per fault of the streets: red light, stop sign, speeding, solid line, wrong way, no entry, over the kerb,
    wrong lane for a turn, a turn without the indicator, a turn without the mirror;
  - a clean drive of the whole route that finishes (16,130 ticks, about 4.5 minutes, with waits at the stop sign
    and at the lights for green).
- They are written by a scripted driver, `crates/sim-server/examples/record_district.rs`:
  - it follows a planned path along the network's lanes and junction paths by pure pursuit;
  - its speed profile slows for turns and stops where the plan says;
  - it signals and looks before each turn, except for each drive's one mistake;
  - it refuses to write a drive that raised anything else.
- Decided: the fault drives start near their place, from seven start files in `data/scenarios/starts/` (free
  driving in the district from another start, not exercises of the game). That keeps each drive short and about
  its one mistake.
- Decided, from the recordings: the scripted driver turns at 13 km/h with its path held 0.5 m toward the outside
  of the turn; with the path on the centre line it cut the kerb on right turns and bends. It enters the one-lane
  Mill lane by a left turn, aligned before the opening; the right turn into it clipped the kerb.
- **New tests** (`crates/sim-server/tests/scenarios.rs`):
  - every street fault has a drive that raises it alone, and the route a clean drive that finishes;
  - every fault of those drives opens in the replay: playing the drive from 3 s before it, as choosing it in the
    list asks, reaches the same fault, at the same tick and place (a turn's faults, dated where the car left its
    lane, are raised as it comes out of the junction).
- **The Godot check `game/tests/district.tscn`**, without a screen, drives part of the route:
  - the moving-off looks, then a lane keeper north at 30 km/h;
  - the first direction, and the next one past the first junction;
  - the lights changing, with the drawn lamps compared to them;
  - a wait until red and the drive through it, leaving the route;
  - the red light alone in the list, with its words and place;
  - choosing it plays from before it.
- **Screenshots** in `local/screenshots/` (27, through `./run.sh -- --screenshots=…`):
  - every exercise from above and at its start, with the two district ones;
  - the district's lights, its stop sign and the main road's signs, an overview, and the map with the route;
  - a drive with the direction counting down, and the three views.
- The generator, lane matching and signal plans are covered by the tests of steps 1 and 2 (small networks built in
  the test, the grid against a full search on 20,000 seeded points, plans at every boundary).

How it was checked:
- `NIX cargo test --workspace` green (every recorded drive through `sim-headless --check`); clippy, with the
  examples, and fmt clean;
- through `./run.sh`, the eight Godot checks pass: smoke, drawing, paths, exercise, exercise change, stop sign,
  rewind and finish, and district ("DISTRICT OK first instruction route.straight.junction; after the first junction
  route.left.signal; red at tick 1680 after [green, amber, red]; then route.off, faults [red_light]; the list
  shows "Drove through a red light at 33.3 s, x 4.9 z -389.7 1 red"; chosen: replay at tick 1833 (fault at 1999)").

## Slice 3, step 5: the game shows the district (2026-11-16)

- **Start menu** (M): the exercises on the training ground, free driving in the district (key 7), or a route
  through it (key 8). The first exercise still starts behind the menu, so the Godot checks start as before.
- **The district** (`game/streets.gd`), drawn from the network the simulation drives on, which the bridge loads
  from the pack and hands to the server:
  - carriageways, lane lines (broken and solid), kerbs and raised pavements;
  - stop lines (give-way lines dashed), zebra stripes and parking bays;
  - signal heads whose three lamps follow their group's light in every state shown;
  - signs as panels drawn from simple shapes and words: stop, give way, priority road, speed limit, no entry, one
    way, pedestrian crossing;
  - box buildings on the blocks.
- **The route**: a new exercise `district_route` with the goal `route` (the network's route "tour").
  - Progress counts the route's lanes: a lane beside the route's, going the same way, counts as the route; a
    junction crossed wide still counts.
  - Leaving the route is shown, and is no fault.
  - The attempt finishes when the car stands still within 15 m of the route's end, which opens the fault list as
    every finish does.
  - The next instruction (`sim_core::route`) is in the texts, for example "At the lights, turn left. (120 m)";
    the HUD shows it under the messages.
- **The top view is the map** on the streets: 150 m across, following the car, with the street names and the
  route drawn on a layer only the top view shows.
- Protocol version 5:
  - the welcome names the network (and its fingerprint) and the profile;
  - the exercise names its route;
  - every state carries the speed limit where the car is (the HUD shows the lane's), every group's light, and
    the route's progress.

How it was checked:
- `NIX cargo test --workspace`, all green, with new tests: the route followed lane by lane, its instructions, its
  lane change before the lights counted once, and its end; every instruction having its words; the route
  exercise starting only on its network; the protocol round trip with the new fields.
- Through `./run.sh`, the seven existing Godot checks pass: smoke, drawing, exercise change, exercise, paths, stop
  sign, rewind and finish (cases A to F).
- The screenshot run (`./run.sh -- --screenshots=<this folder>/local/screenshots`) saved the district from above,
  at its start, its lights (one head red, one green at tick 31, as the plan says), its stop sign, the map with the
  route and the street names, and a drive with the instruction counting down. All were looked at.

Clippy and fmt clean.

## Slice 3, step 4: the faults of the streets (2026-11-16)

- `crates/sim-core/src/street.rs`, beside the exercise checks and part of the attempt and the snapshot. After
  every tick on a network it judges:
  - **red light**: the front passes a stop line on red, or on red and amber, or on amber where the profile says
    stop if able and the car could still have stopped when it first saw the amber. That is judged from its speed
    then, the profile's reaction time (1 s) and braking (3 m/s²);
  - **stop sign**: the line passed without first standing still (the preset's 0.5 s) with the front at most
    `stop_zone_m` (3 m) before it;
  - **speeding**: over the lane's limit plus the profile's tolerance (3 km/h) for longer than the preset's 2 s; on
    a junction path, the limit of the lane it came from; off the network, the exercise's limit as before;
  - **solid line**: the outline reaching a solid line between lanes, one fault until it is clear again (the
    preset's touch and release margins);
  - **wrong way**: driving forwards against the lanes further than `wrong_way_m` (10 m) in one stretch;
  - **no entry**: coming out of a junction into a lane past its no-entry sign (which also covers that stretch
    against the lane);
  - **left the carriageway**: a corner of the outline off lanes, junctions, bays and the training ground, one
    fault until back on;
  - **turns**: a turn through a junction from a lane with no path for it, and a left or right turn without the
    indicator or the mirror look. These are judged as they were when the car's middle left its lane, and dated
    there; the turn is the path's (so a bend that follows the road needs no indicator), or, where the car took no
    path, the angle between the lanes.
- Preset `default` version 4: the seven new kinds and their scores (red for red light, stop sign, wrong way, no
  entry, leaving the carriageway; yellow for the solid line and the wrong lane), `stop_zone_m` and `wrong_way_m`.
  Texts for every new kind.
- Decided: on the streets, moving off again from a stop in a lane or junction (at a line, a light, the stop sign)
  needs no mirror and shoulder looks. The attempt's first move-off and moving off from anywhere else (a bay, the
  training ground) still do. Otherwise every stop in traffic would end in an observation fault.
- Decided: the generator's setback, where lanes end before the crossing carriageway, grows from 1.5 m to 5 m. A
  right turn's path then curves at about 6.6 m, which a car can follow; at 3.1 m it could not. The junction boxes
  grow with it.

How it was checked: `NIX cargo test --workspace`, all green, with eight new unit tests on the district
(`street_tests.rs`, made-up moments through the whole fault engine):
- lights on green, red, red and amber; amber the car could stop for and sped through (a fault under stop if
  able, none under proceed); amber too close to stop;
- a stop sign with a stop in the zone, rolling through, a stop beyond the zone, a stop too short;
- the solid centre line twice, the broken line, and a near miss;
- wrong way past 10 m, and no entry into Mill lane with no second fault;
- over the kerb and back;
- a right turn: correct, from the inner lane, without the indicator, without the look, all three, straight on, and
  the date of a turn's faults;
- speed within and beyond the tolerance;
- the same moments giving the same faults, with the memory restored from its bytes mid-junction.

The clean district drive still passes `sim-headless --check`. Clippy and fmt clean.

## Slice 3, step 3: the simulation drives on the network (2026-11-16)

- The configuration may name a world: the network's name and fingerprint and a rules profile
  (`SimConfig.world`). The network itself is held beside the state (`Sim::new_on`), not copied into snapshots;
  `Sim::new` stays for the exercises without one.
- Every tick the car's centre and the middle of its front are matched to a lane (else a junction path) with the
  distance along and the offset; the result is part of the state.
- Signal plans run on the simulation's clock: the state holds the tick each plan started, and every light follows
  from the tick, so a snapshot or replay shows the same lights at the same tick.
- The rules profile `data/rules/countries/generic-right.toml`, version 1, invented and generic: driving on the
  right, red with amber before green, stop on amber if able (3 m/s² and 1 s), a 3 km/h speed tolerance, defaults of
  50 km/h on main roads and 30 elsewhere, no turn on red. The speed limit at the car is its lane's (signposted or
  the profile's default).
- Snapshots (format 6) and replays (format 5) carry the network's fingerprint in their headers. They restore only
  on that network, and an exercise drive restores only where there is none; a mismatch is refused with a message
  that says which network.
- `sim-headless` reads packs from `--worlds <folder>` (by default `local/worlds`, which `run.sh` fills); a scenario
  names its world and profile. The new exercise `district` is free driving from the main road.

How it was checked: `NIX cargo test --workspace`, all green. New tests:
- the profile reads, and values out of range are refused;
- `tests/world.rs`: the car is matched to its lane every tick of a drive up the main road; the lights follow
  their plan tick by tick and come back the same from a snapshot; snapshots and replays name their network and
  restore only on it;
- the recorded drive `data/scenarios/district-main-road-clean.toml` through `sim-headless --check`, on a pack the
  test generates from `data/worlds/` (the generator is only a test dependency of the server).

Clippy and fmt clean.

## Slice 3, step 2: a generator for small test districts (2026-11-16)

- New crate `crates/district-gen`, a library and the command `district-gen <description.toml> <network pack>`;
  never part of the game. It reads a short description of a rectilinear district and writes:
  - the lanes per direction, split into stretches where the markings change;
  - the turning paths through junctions as arcs (cubic Bézier, close to a quarter circle on square turns);
  - the controls (signal group, stop, give way, priority, uncontrolled; bends follow the road), the conflict
    table (paths that cross or merge, never two from one lane), and stop and give-way lines;
  - per signalled junction, groups and a fixed-time 60 s plan (major straight and right 25 s, major left 8 s,
    minor 12 s, each followed by 3 s amber and 2 s all red), with the heads;
  - signs (stop, give way, priority road, speed limits, one way, no entry, pedestrian crossing), zebra crossings,
    kerbside bays, pavements, the blocks between streets, speed zones, the training ground area, and routes given
    as the turn at each junction.
  - Only plain arithmetic, so one description gives the same bytes on every machine.
  - Not done, by design: curves, slopes, other angles, roundabouts, real places.
- Decided: the left-turn lane at the lights is the main road's inner lane, made left-only for its last 40 m with
  a solid line beside it, rather than a pocket opening in a median: the lanes stay straight and the solid line
  gives the line fault a natural place. Lanes turn right from the outer lane, left from the inner, and go straight
  lane by lane.
- `data/worlds/district.toml`, invented from an empty file, about 300 by 400 m north of the training ground:
  - a main road with two lanes each way at 50 km/h, a solid centre line, and the lights with left-turn lanes;
  - side streets at 30 km/h, with a stop junction, give-way junctions, one junction with no signs, and the
    one-way Mill lane;
  - two zebra crossings, kerbside bays on two streets, and the link to the training ground;
  - a route "tour" of ten junctions: through the stop junction on the priority road, left at the lights, right
    where no sign says anything, round the north of the district, left at the stop sign, down to the training
    ground.
  - It generates 43 lanes, 62 junction paths in 11 junctions, 52 signs and the route.
- The pack is a build product: `run.sh` writes it to `local/worlds/district.network` before every start; it is
  not kept in the repository (the plan's A7: generated packs live outside it).

How it was checked: `NIX cargo test -p district-gen`, five tests:
- a two-way street's lanes, sides and centre line;
- a signalled crossing: twelve paths with the inner lane left-only, six groups, the 60 s plan, conflicts, stop
  lines, and the solid line beside the left-turn lane;
- a T junction with a stop sign, its controls and signs;
- the district: every control and sign kind, the crossings, bays, blocks, the no-entry lanes, a route of ten
  turns as described, and matching a point on the main road;
- one description giving identical bytes twice.

Whole workspace green; clippy and fmt clean.

## Slice 3, step 1: the road network the simulation reads (2026-11-16)

- New crate `crates/road-network`, without Godot.
  - The data: lanes (centre line in the direction of travel, width, kind of road, signposted limit or the
    profile's default, street, what lies beside each side and the line between: kerb, another lane either way, or a
    median; successors and predecessors; a no-entry mark); the paths through junctions (from lane, to lane,
    centre line, turn, control: signal group, stop, give way, priority, uncontrolled); junctions with their area
    and conflict table; stop and give-way lines; crossings; signal groups, fixed-time plans and heads; signs (stop,
    give way, priority road, speed limit, no entry, one way, pedestrian crossing); speed zones; parking bays; areas
    (training ground, median, pavement, block); routes.
  - `Network::check` refuses references out of range, unusable lines and values, and plans that do not fit their
    cycle.
- `RoadMap` answers which lane a point is on, how far along it and how far from its centre (signed, positive to
  the right), which junction holds a point, and whether it is on the carriageway. A grid of 8 m cells is built
  once; queries use plain arithmetic in a fixed order, ties going to the lower id.
- `pack`: a header (magic, format version 1, FNV-1a 64 fingerprint of the content) and the network in postcard;
  `unpack` checks all of it. The fingerprint enters snapshots, checkpoints and replays in step 3, where the world
  becomes part of the configuration.
- Signal plans give a group's light on the simulation's clock, from integer ticks: green, amber after it, red,
  and red with amber before green where the profile shows it.

How it was checked: `NIX cargo test -p road-network`, five tests. They cover matching on a small network built
in the test (lane, distance along, signed offset either way, a tie, past a lane's end, a junction), the grid
against a search of every segment on 20,000 seeded points, the pack and its fingerprint (round trip, changed
content, a damaged byte, another format), refusals, and a plan's lights at every boundary with and without red
and amber together. Whole workspace green; clippy and fmt clean.

## Slice 2, review round 7, at the start of slice 3 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-7.md`: F1 and F2
confirmed and fixed, both in `game/main.gd`, within the half hour the brief allows. The game takes released events
every frame, so a refusal that comes alone still lets the finish open the list. An open fault list is filled again
when the timeline's epoch changes under it, so its rows always point at faults of the state shown. New cases E and
F of `game/tests/rewind_finish.tscn` failed with round 6's game and pass now. Through `./run.sh`: `REWIND FINISH
OK` (cases A to F); `NIX cargo test --workspace` green, clippy and fmt clean. No known issues carried over.

## Slice 2, review round 6 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-6.md`. In short: F1 and
F2 confirmed and fixed, as one class with the earlier timeline findings (rounds 2, 5 and 6), as the coordinating
session asked.

- The timeline rule: the server counts the changes of the timeline it carries out (restart, restore, replay,
  playing from a tick, take-over) as its epoch, which every message carries. It answers each change at once: a
  state of the new epoch, or `Declined`, which names the change and keeps the epoch. A restart is now one of them,
  answered at once. Protocol version 4; round 5's count of jumps is gone.
- The client: `sim_protocol::timeline::Timeline`, plain Rust. It shows the newest state of its epoch and drops what
  is older; while a change waits, no event is acted on. The answer drops what the change replaced, or, on a
  refusal, releases everything. The bridge only feeds it and reads it; GDScript takes no timeline decision.
- F1 (a refused replay lost the last update and its finish) and F2 (an unread finish paused a restart for good)
  are cases C and D of `game/tests/rewind_finish.tscn`, both red on the reviewed code and green now.
- The orderings: `crates/sim-server/tests/timeline.rs` walks 96 seeded sequences of 400 steps through a real host
  and the `Timeline`, checking the rule after every step and whenever both queues are empty (31 finishes acted on,
  1,502 refusals, 2,171 changes carried out; 3.7 s). The cases of reviews 2, 5 and 6 are named sequences in the
  same harness. Breaking the `Timeline` on purpose in each of the two ways reviews 5 and 6 found made the walk fail
  (seeds 0 and 3).

How it was checked: both findings' Godot cases failed on the reviewed code (`case C: … tick 66 of 106 (finish -1),
list closed …`, `case D: … attempt from tick 0 (was 0), 3 faults, list open, ticks 138 to 138`) and pass now. Then
`NIX cargo test --workspace --manifest-path Cargo.toml` (126 passed: sim-core 74, sim-protocol 7, sim-server 45; the
15 recorded drives among them, their expected faults unchanged), clippy without warnings, fmt clean, and through
`./run.sh`: `PATHS OK`, `SMOKE OK …`, `DRAWING OK 30.0 frames per second, worst lag 0.44 m …`, `EXERCISE OK …`,
`STOP SIGN OK …`, `EXERCISE CHANGE OK …`, and `REWIND FINISH OK case A: … list closed …; case B: … list closed …;
case C: … tick 109 of 109 (finish 109), list open, message "replay refused: not a replay file"; case D: … attempt
from tick 139 (was 0), 0 faults, list closed, ticks 157 to 177`. `target/` is 5.9 GB.

Blocked: nothing for these findings. Not run: a run with a window (nothing visible changed). Outside this folder:
only the scratch directory; every Godot start went through `run.sh`.

## Slice 2, review round 5 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-5.md`. In short: F1 and
F2 confirmed and fixed.

- F1: a finish that a rewind replaced no longer opens the fault list or pauses the replay. Every state update now
  carries how many jumps in time the server had handled (protocol version 3). The bridge counts the jumps it asks
  for, drops the events it holds when it asks, and ignores updates sent before the server handled the jump. New
  Godot check `game/tests/rewind_finish.tscn` (the finish read before the rewind, and the finish arriving in one
  batch with it) and server test `every_update_counts_the_jumps_in_time_handled_before_it_done_or_refused`.
- F2: with the owner's permission for this round, every Godot check ran through `./run.sh`, so Godot's home was in
  `local/` from its start (`PATHS OK`). The checks now fail at once when started any other way; the in-scene move
  of `HOME` (round 2) is gone. `run.sh`'s import added `.uid` files (Godot's resource ids) next to the scripts
  added since slice 1.
- Corrected: the protocol's note on a fault's tick (when it happened, since round 2).

How it was checked: F1's Godot check failed on the reviewed code (`REWIND FINISH FAIL case A: …, 20 frames on at
tick 1, list open`) and passes now; F2 by round 4's run and a read. Then `NIX cargo test --workspace
--manifest-path Cargo.toml` (115 passed: sim-core 74, sim-protocol 2, sim-server 39; the 15 recorded drives among
them, their expected faults unchanged), clippy without warnings, fmt clean, and through `./run.sh`: `PATHS OK` (the
four folders under `local/godot-home/`), `SMOKE OK …`, `DRAWING OK 29.9 frames per second, worst lag 0.56 m …`,
`EXERCISE OK …; replay from tick 63 at tick 81 (fault at 243) …`, `STOP SIGN OK …`, `EXERCISE CHANGE OK the new
exercise at tick 29: selector P, lights off; events left from the first: []`, `REWIND FINISH OK case A: played from
0, 20 frames on at tick 20, list closed, the replay finished again at 106 and the list opened; case B: played from
0, 20 frames on at tick 25, list closed, the replay finished again at 107 and the list opened`. `target/` is 5.7 GB.

Blocked: nothing for these findings. Not run this round: a run with a window (nothing visible changed). Outside
this folder: only the scratch directory; every Godot start of this round went through `run.sh`.

## Slice 2, review round 4 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-4.md`. In short: F1
confirmed and fixed, F2 confirmed and deferred.

- F1: every turn begun while the car rolls forwards in a movement's first 0.3 m is judged as at its own
  beginning, not only the first one. One turn rule now serves every movement: the turn in progress carries the tick
  it began; in the first 0.3 m its faults wait, dated where it began, and are raised when the movement is
  confirmed, or dropped with the movement (and a turn still going that began in it is void). This closes the item
  left open in round 3.
- F2: the same as round 3's F4. Godot's start-up runs before any project code; only `run.sh` keeps it inside, and
  this session may not run it. Nothing changed.

How it was checked: F1's test failed on the reviewed code and passes now (F2 by reading); then `NIX cargo test
--workspace --manifest-path Cargo.toml` (114 passed: sim-core 74, sim-protocol 2, sim-server 38; the 15 recorded
drives among them, their expected faults unchanged), clippy without warnings, fmt clean, and after rebuilding the
bridge: `SMOKE OK …`, `DRAWING OK 29.9 frames per second, worst lag 0.63 m …`, `PATHS MOVED` (the four folders
under `local/godot-home/`; Godot started with its user folder under `~/Library`), `EXERCISE OK …; replay from tick
63 at tick 82 (fault at 243) …`, `STOP SIGN OK …`, `EXERCISE CHANGE OK the new exercise at tick 30: selector P,
lights off; events left from the first: []`. `target/` is 5.7 GB.

Blocked: running Godot through `run.sh` (F2, and runs with a window). Outside this folder: the scratch directory,
and Godot's start-up under `~/Library` in each direct start (the user folder already existed).

## Slice 2, review round 3 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-3.md`. In short: F1 to
F3 confirmed and fixed, F4 confirmed and deferred.

- F1: a movement is confirmed once the car is 0.3 m from where it stood or from where this movement began, so a
  car that turns round before the 0.3 m is judged on the new movement (dated where it began), and inching back
  and forth still counts from where it stood.
- F2: a turn begun while the car rolls forwards in its first 0.3 m is noted with the mirror and indicator it needs
  at that moment and judged when the movement is confirmed, dated where it began. Late looks no longer count, and
  looks in time no longer expire during a slow start. This closes the gap left open in round 2.
- F3: stopping the bridge's server (as starting another exercise does) drops its welcome, events not yet taken and
  presses not yet sent; new check `game/tests/exercise_change.tscn`.
- F4: confirmed by reading. Godot's start-up, before any script, uses the home Godot was started with. Only
  `run.sh` keeps it inside, and this session may not run it. `paths.tscn` now prints `PATHS OK` only when Godot's
  folders were in `local/` from the start, `PATHS MOVED` when Godot was started directly and the checks' move
  worked; the README says to start everything through `run.sh`.
- Left open: only the first turn begun in a movement's first 0.3 m is noted (`docs/architecture.md`, What is left
  open).

How it was checked: each finding's test failed on the reviewed code and passes now (F4 by reading); then `NIX cargo
test --workspace --manifest-path Cargo.toml` (112 passed: sim-core 72, sim-protocol 2, sim-server 38; the 15
recorded drives among them, their expected faults unchanged), clippy without warnings, fmt clean, and after
rebuilding the bridge: `SMOKE OK …`, `DRAWING OK 29.9 frames per second, worst lag 0.62 m …`, `PATHS MOVED` (the
four folders under `local/godot-home/`; Godot started with its user folder under `~/Library`), `EXERCISE OK …;
replay from tick 63 at tick 82 (fault at 243) …`, `STOP SIGN OK …`, `EXERCISE CHANGE OK the new exercise at tick
29: selector P, lights off; events left from the first: []`. `target/` is 5.6 GB.

Blocked: running Godot through `run.sh` (F4, and runs with a window). Outside this folder: the scratch directory,
and Godot's start-up under `~/Library` in each direct start (the user folder already existed).

## Slice 2, review round 2 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-2.md`. In short: F1 to
F4 confirmed and fixed, F5 refuted, F6 fixed for the checks without a screen and deferred for runs with a window.

- F1: no preset value decides any more whether a moving car stands: it is at rest below 5 mm/s (a measurement in
  the code), so an uninterrupted creep is one movement at any speed. `still_speed_kmh` is gone; the preset is
  version 3.
- F2: a movement is judged where it began: the judge notes the start (tick, place, direction, looks and indicator
  at that moment) and judges the movement by that note once it is 0.3 m long. Looks after the car began to move do
  not count; looks just before count however slowly it starts. Faults of moving off carry the start's tick and
  place. Two recorded drives (parallel parking) looked after reversing began; they now look while standing.
- F3: a turn begins only while the car rolls forwards; turning the wheels while standing is no turn.
- F4: a jump in time (checkpoint, replay, `PlayFrom`, take-over) reports the new state with no events, so a
  take-over at the finish no longer reopens the fault list and pauses.
- F5: refuted (P reached the game from the focused list through Godot's input routing); the list's typed search is
  off anyway (new last phase of `game/tests/exercise.tscn`).
- F6: every check in `game/tests/` moves Godot's folders into `local/godot-home/` first thing
  (`game/local_home.gd`) and fails if that did not work. Deferred: what Godot does before the first script (it
  makes sure the game's user folder exists) and runs with a window, which set up shader caches first and must go
  through `run.sh` (needs an approval this session does not have).
- The exercise check now stands 4 s before moving off, so the replay of the first fault starts after the attempt's
  start, fails with the car's state when a phase stalls, and needs `--quit-after 9000`.
- Left open, noticed while fixing F3: a turn that starts with the movement (wheels turned while standing) begins
  when the movement is confirmed, 0.3 m on, so a mirror look in that first 0.3 m counts for the turn
  (`docs/architecture.md`, What is left open).

How it was checked: each finding's test failed on the reviewed code (F5's passed) and passes now; then `NIX cargo
test --workspace --manifest-path Cargo.toml` (110 passed: sim-core 70, sim-protocol 2, sim-server 38; the 15
recorded drives among them, two with their looks moved as above), clippy without warnings, fmt clean, and after
rebuilding the bridge, all with Godot's folders in `local/`: `SMOKE OK`, `DRAWING OK 29.9 frames per second, worst
lag 0.64 m …`, `PATHS OK` (four folders under `local/godot-home/`), `EXERCISE OK …; replay from tick 63 at tick 82
(fault at 243) …; P with the list open: list closed …`, `STOP SIGN OK …`. `target/` is 5.5 GB.

Blocked: runs with a window through `run.sh` (F6). Outside this folder: the scratch directory; and the Godot runs
of this round made before the F6 change (the red runs) still used Godot's folders under `~/Library`. They drew
nothing, logged into `local/logs/`, and the check scenes saved no file (the P phase only read the saved-replay
path). Since the change, every check keeps its files in `local/` from its first script on.

## Slice 2, review round 1 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/slice-2-round-1.md`. In short: F1 to
F8 confirmed and fixed, F9 confirmed and deferred.

- F1: the preset's still speed is 0.1 km/h (it was 0.5, a plausible creep), so a slow uninterrupted manoeuvre is
  one move-off; a change of direction counts as a momentary stop, so a braked car settling back is no reversing.
  The preset is now version 2.
- F2: the emergency stop's stopping distance is the path travelled since the signal, summed tick by tick.
- F3: STOP follows the state on screen every frame, so it is right after a replay or take-over (new Godot test
  `game/tests/stop_sign.tscn`).
- F4: restarting, playing the saved replay and taking over close the fault list, which resumes the paused drive
  (new last phase of `game/tests/exercise.tscn`).
- F5: a first brake after the reaction limit is a slow reaction, even on that tick.
- F6: time under the hazard lights does not count toward the indicator's minimum.
- F7: slowing below the target speed before the emergency stop's signal calls it off until the car is back at
  the target, so a stop before the signal finishes nothing; the goal text says so.
- F8: the cone-missed explanation names the rule the judge applies (each cone has its side).
- F9: deferred: the checks can stay inside this folder only through `run.sh` (Godot's home in `local/`), which
  needs an approval this session does not have; listing Godot's folder under `~/Library` needs one too.

How it was checked: each finding's test failed on the reviewed code and passes now (results in the answers);
then `NIX cargo test --workspace --manifest-path Cargo.toml` (105 passed: sim-core 66, sim-protocol 2, sim-server
37; the 15 recorded drives with their expected faults unchanged), clippy without warnings, fmt clean, and after
rebuilding the bridge `SMOKE OK`, `DRAWING OK 30.0 frames per second, worst lag 0.66 m …`, `PATHS OK`, `EXERCISE OK
…; restarted with the list open: attempt from tick 29 (was 0), 0 faults, list closed`, `STOP SIGN OK STOP shown at
tick 463 with 1 faults; replaying at tick 9: signal -1, STOP false; the replay reached the signal at 463: STOP true`.

Blocked: F9 as above.

## State after the slice 2 build (2026-11-16)

- Steps 1 to 6 of the brief are built: the car's controls as inputs and state; six exercises as data (and free
  driving); the fault engine, version 0, with a rules preset (17 kinds); the fault list with explanations from a
  texts file, and replay from before a fault with take-over; 15 recorded drives as tests; the build number and the
  rules preset in every snapshot, checkpoint and replay. Step 7 (a manual gearbox and a hill start) is not built:
  the time went into checking steps 1 to 6 (below), which the brief ranks first.
- `NIX cargo test --workspace --manifest-path Cargo.toml`: 99 passed at the build's end (sim-core 60, sim-protocol 2,
  sim-server 37), the recorded drives among them; 105 after review round 1. `NIX cargo clippy --workspace
  --all-targets`: no warnings. `cargo fmt`: clean.
- The Godot checks without a screen: `SMOKE OK`, `DRAWING OK`, `PATHS OK`, and the new `EXERCISE OK` (and, since
  review round 1, `STOP SIGN OK`).
- Not verified here: `./run.sh` as one command (Godot ran directly, without the `HOME=` prefix this session may not
  use), driving the exercises by hand with keyboard or gamepad, how the lamps and the head turn look in motion.
- Outside this folder: the Godot runs of this slice, started directly, used Godot's folders under `~/Library`
  (`Application Support/Godot/app_userdata/Driving Simulator/` already existed from slice 1); the test scenes write
  their replays and logs inside `local/`. Nothing else was written outside this folder and the scratch directory.

## Slice 2: three corrections from the builder's own review against the brief (2026-11-16)

Read against the reviewer's list before handing over, three gaps were found and closed:

- **A slow manoeuvre escaped the observation checks**: moving off and reversing were detected by passing 2 km/h,
  so reversing into a bay at 1.5 km/h was never judged. Now a car has moved off (or started reversing) once it is
  0.3 m from where it stood (`move_distance_m` in the preset, replacing the moving speed), however slowly, and it
  has stopped once below the still speed for half a second; a change between forwards and backwards without a stop
  counts as moving off or reversing. New test: creeping at 0.76 km/h moves off once at the tick it passes 0.3 m,
  a dip below the still speed is no stop, a real stop and 0.3 m more is a second move-off; reversing at 1 km/h is
  judged (`src/judge_tests.rs`).
- **The parking goal did not check which way the car faced**, so a car parked nose-in passed "bay parking in
  reverse". The park goal now takes a facing (heading and tolerance), checked at the finish with libm's cosine;
  the bays ask nose in (forwards) or nose out (reverse) within 20°, the parallel space parallel within 10°. New
  kind `facing_wrong_way` (preset, texts), a unit test, and a recorded drive: the forward parking drive in the
  reverse exercise raises exactly it (`data/scenarios/bay_reverse-nose-in.toml`).
- **Two goal texts said more or less than the goal tests**: the slalom's "pass the first cone on your left" read
  either way; it now says "keep the first cone on your right". Parallel parking said "reverse into the space",
  which nothing judges; it now says reversing in is the usual way.

How it was checked: `NIX cargo test --workspace --manifest-path Cargo.toml`: 99 passed, all 15 recorded drives
among them, unchanged except the new one; clippy without warnings; fmt clean; after rebuilding the bridge, `EXERCISE
OK faults ["observation_moving_off", "signal_moving_off", "not_stopped_at_line"]; …`, `SMOKE OK …`, `DRAWING OK
30.0 frames per second, worst lag 0.61 m …`, `PATHS OK`.

## Slice 2, step 6: the build number travels (2026-11-16)

What works:

- **The build id names the code exactly**: `sim-core/<version>+<hash>`, the hash made by `crates/sim-core/build.rs`
  over sim-core's sources, its manifest, the workspace manifest and `Cargo.lock`, under workspace-relative names.
  Any changed byte there is a new build; the data files are not part of it, since they travel inside every
  snapshot. `docs/architecture.md`, "What counts as a new build", says so and why.
- **Every snapshot, checkpoint and replay carries the build and the rules preset**: snapshots name both in their
  header (format 5) and must hold the preset they name; checkpoints hold a snapshot; replays name both in their
  header (format 4), and their recording and first key frame must agree with it.
- **Refused with a clear message**: a snapshot or replay of another build ("replay recorded by simulation build
  …; this is build …, and a replay only plays in the build that recorded it"), before anything of it is used; a
  replay or checkpoint judged by another preset ("it was judged with the rules preset default v2, this game judges
  with default v1", or "default v1 holding other values"), of another exercise, or of a car of other size is
  refused by the server, the drive going on unchanged, and the game shows the message.
- Also in this step: `bay_forwards` asks for the indicator before turning into the bay, so "turned without
  indicating" can happen in the game (its two drives updated: the clean one indicates, the faulty one does not).

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: 99 passed. New: a replay names its build and preset, and
  one whose header names another build is refused with a message naming both builds, one whose header names
  another preset than its recording is refused as damaged (`src/replay.rs`); the snapshot message names both
  builds (`src/snapshot.rs`); through the server, a replay and a checkpoint of preset v2, of the same preset name
  with another value, and of another exercise are each refused with their message, a replay whose header names an
  old build is refused, and the same setup plays (`tests/replay.rs`). `NIX cargo clippy --workspace
  --all-targets`: no warnings. `NIX cargo fmt --all`: clean.
- Godot checks after rebuilding the bridge: `EXERCISE OK faults ["observation_moving_off", "signal_moving_off",
  "not_stopped_at_line"]; …; after the take-over replay_end -1`, `SMOKE OK selector D, indicator left, lights
  dipped, look 2; moved 15.14 m forward, …`, `DRAWING OK 30.0 frames per second, worst lag 0.66 m, 0 of 90 frames
  without movement, 48.2 km/h`, `PATHS OK`.
- The windowed screenshot run (Godot started directly, `--resolution 1280x720 -- --screenshots=…`) saved, for
  every exercise, `local/screenshots/exercise-<key>-start.png` and `exercise-<key>-above.png`, and the three views.

Blocked: nothing new.

## Slice 2, step 5: recorded drives as tests (2026-11-16)

What works:

- A scenario file now names its exercise and rules preset and states what the drive must come to:
  `expect_faults` (the kinds, in the order raised; `[]` for a clean drive) and `expect_finished`.
  `sim-headless <file> --check` fails (exit 1, with both lists) unless the drive gives exactly that; its output
  also lists each fault (tick, kind, place, tier, points), the finish tick, the stop signal's tick, and the heading.
- 14 drives under `data/scenarios/`: a clean drive that finishes with no fault for each of the six exercises
  (`*-clean.toml`), and drives that each differ from a clean one by the mistake they name: `stop_line-ran`
  (no look, no indicator, the line run), `emergency_stop-late` (the brake 1.6 s after the signal: slow reaction,
  then long stopping distance), `bay_forwards-faults` (no mirror before the turn, onto the back line, finished
  over it), `bay_reverse-no-look`, `parallel-faults` (the second arc 40 ticks late: kerb, rear parked car,
  outside the space), `slalom-wrong-side` (west of every cone: two cones missed), `free-speeding`, and slice 1's
  example. Together they raise 12 of the 16 kinds; `cone_touched`, `far_from_kerb` and `signal_turning` are
  raised only by the fault engine's unit tests, as is the exact tick of every boundary.
- The two slalom drives are written by `crates/sim-server/examples/record_slalom.rs`, a scripted driver (pure
  pursuit of a weave) whose output replays exactly, because the simulation is deterministic; the others were
  written by hand and tuned with sim-headless's path output. The bay exercises' start moved to 7.5 m in front of
  the bays (z = 17.5): from 6 m, the sedan's turning circle swept the next bay's line in a full-lock turn.
- `crates/sim-server/tests/scenarios.rs` runs every file through the sim-headless binary with `--check`, and checks
  that each exercise of the brief has a clean drive that finishes.

How it was checked: `NIX cargo test --workspace --manifest-path Cargo.toml`: 97 passed, the 14 drives among them;
each drive also by hand, `NIX cargo run --bin sim-headless -- data/scenarios/<file> --check` (exit 0).

Blocked: nothing.

## Slice 2, steps 2 to 4: exercises as data, the fault engine, faults the player can understand (2026-11-16)

Built together in the game and the messages, because the fault engine replaces slice 1's parking judge: the
exercise files and their obstacles were tested first on their own (sim-core), then the engine, then the outer
layers once.

What works:

- **Exercises as data** (`data/exercises/*.toml`, parsed and checked by `crates/sim-core/src/exercise.rs`): bay
  parking forwards, bay parking in reverse, parallel parking between two parked cars along a kerb, a slalom of
  five cones, an emergency stop, stopping at a line, and free driving. Each file gives the start pose, the
  ground's speed limit, the painted lines, cones, parked cars, drawn-only markings, the goal with its limits
  (kerb distance, the stop signal's delays, the reaction and stopping-distance limits, the stop zone), and which
  signals and observation are asked for. Cones and parked cars are fixed colliders: the car stops against them.
  The exercise and the rules preset are part of the simulation's configuration, so snapshots and replays carry
  them; the welcome message carries the exercise's geometry, and the game draws exactly that.
- **The fault engine** (`crates/sim-core/src/judge.rs`, in the state): after every tick it judges the outline,
  speed, steering, selector, brake pedal, switches and look memory against the exercise and the preset, and
  records each fault as tick, kind, place (the car's centre), tier and points. Kinds: line, cone, parked car or
  kerb touched; finished outside the bay; too far from the kerb; a slalom cone passed on the wrong side; moving
  off, reversing or turning without the looks the preset names within its window; moving off or turning without
  the indicator shown for its minimum; over the speed limit for longer than the tolerance (one fault per
  stretch); not stopped at the line; a slow reaction or a long stopping distance in the emergency stop (its
  signal comes after a delay drawn from the seeded random source). Touches begin within a touch margin and end
  beyond a release margin, and moving off needs the speed to pass a band, so resting against something or
  hovering at a threshold raises nothing more. Errors never end an attempt; only the goal does (P after moving,
  the finish line, standing still after the signal or at the line), and a reset starts a new attempt.
- **The rules preset** `data/rules/presets/default.toml` (`crates/sim-core/src/rules.rs`): name, version, a tier
  (yellow or red) and points for every kind, the tolerances, and the look groups per manoeuvre; placeholder
  values, graded C, until the first exam country is chosen.
- **The fault list** (`game/fault_list.gd`): Tab during an exercise (the drive pauses) and on its own at the
  finish; each fault with what, when, where (its place, and pins on the ground with the map centred on the
  selected one), why and its points. The texts come from `data/text/texts.csv` under stable keys
  (`fault.<kind>.what`, `.why`, `exercise.<key>.name`, `.goal`), one column per language. Enter on a fault plays
  the drive from 3 s before it (new control `PlayFrom`), and T takes over from there.
- **The game**: 1 to 6 choose the exercises, 0 free driving; the display shows the exercise, the speed limit,
  the number of faults, the preset, the last fault's name, and STOP when the emergency stop's signal comes.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: 95 passed. New: every exercise file parses and puts the
  car at its start untouched, and the car stops within 3 cm of a parked car or a cone (`tests/exercise.rs`); the
  fault engine on made-up moments (`src/judge_tests.rs`): a touch is one fault at its tick and place and resting
  against it raises no more; three contacts in one tick are three faults in a fixed order; the observation
  window ends at an exact tick; a speed between the thresholds moves off once; the move-off signal needs its
  minimum and counts only for the first move-off; speeding is one fault per stretch, raised at the tick the
  tolerance runs out; turns need the matching mirror and the indicator when the exercise asks; the park goal
  finishes only in P after moving and judges the bay and the kerb; the slalom judges each cone once; the
  emergency stop's signal, reaction and distance; the stop line; nothing is judged after the finish. The preset
  scores every kind; every kind and exercise has its texts and no text mentions exams, licences or lessons
  (`tests/texts.rs`).
- `GODOT res://tests/exercise.tscn --quit-after 3000` (new): drives "stopping at a line" badly on purpose and
  prints `EXERCISE OK faults ["observation_moving_off", "signal_moving_off", "not_stopped_at_line"]; list of 3,
  first: Moved off without looking   at 0.5 s, x -57.6 z 99.9   1 yellow; replay from tick 0 at tick 19 (fault at
  31), ends 1086; after the take-over replay_end -1`. Smoke, drawing and paths: `SMOKE OK …`, `DRAWING OK 30.0
  frames per second, worst lag 0.62 m …`, `PATHS OK`.

Blocked: as in step 1, Godot runs directly (no `HOME=` prefix); a scene that never finishes would exit 0 at
`--quit-after`, so the checks are read by their printed `OK` line.

## Slice 2, step 1: the car's controls, as inputs and as state (2026-11-16)

What works:

- **Input** (`crates/sim-core/src/input.rs`): besides pedals, steering and handbrake, a tick's input holds the horn
  and where the driver looks (ahead, left shoulder, left mirror, centre mirror, right mirror, right shoulder), both
  held as long as the player holds them, and the switches pressed during the tick (`Presses`: indicator left and
  right, hazard, light switch, wiper switch, selector to P, R, N or D), each acting once.
- **State** (`crates/sim-core/src/controls.rs`, part of the snapshot): the indicator and the tick it came on,
  the self-cancel (armed once the road wheels turn past 5° toward the indicated side, cancelling as they come back
  below 2°, so a lane change leaves it on), hazard lights, lights (off, dipped, main beam), wipers (off, slow,
  fast), horn, the current look, and for each look direction the last tick the driver looked there (the memory the
  fault engine will read). The lamps flash at 90 a minute, counted in ticks from the switch-on, so the flashing is
  the same in every replay. The flash rate and the cancel angles are the car's, in `data/vehicles/sedan.toml`.
- **Selector** (`crates/sim-core/src/vehicle/mod.rs`): P, R, N, D replace "hold the brake to reverse". A car starts
  and resets in P, which locks the driven wheels; leaving P needs the brake pressed; P only when stopped, R not
  while rolling forward, D not while rolling backward, N always. The accelerator drives in the selected direction
  and the brake always brakes. A move the car does not allow is refused with an event, which the game explains.
- **Messages**: protocol version 2. `InputFrame` carries horn, look and the presses (as bits, mapped one by one in
  `crates/sim-server/src/convert.rs`); `StateUpdate` carries the selector and the switch states (indicator, hazard,
  whether the flashing lamps are lit at this tick, lights, wipers, horn, look, brake lamps). A real-time host holds
  a frame's held controls for every tick but applies its presses once, to the next live tick, which records them;
  presses not yet applied are part of a checkpoint (checkpoint format 2) and are dropped by a replay or a take-over,
  like a pending reset. Snapshot format 4, replay format 3.
- **Scenario files** take `horn`, `look` and `press = [...]` per entry; the example scenario now selects D,
  indicates, looks, reverses with R and selects D again after its reset. sim-headless prints the selector.
- **The game**: keys R and F move the selector up and down (P R N D), Q and E the indicators, H hazard, L lights,
  I wipers, G horn; Z X C V B held look over the left shoulder, in the left, centre and right mirror, over the right
  shoulder (the gamepad: D-pad, shoulder buttons, right stick). Restart moved to Backspace and the view to O. The
  display shows the selector, two indicator arrows that flash with the simulation, a lights sign (dipped or main
  beam), and the other switches; the car shows headlights, brake lights, reversing lights and flashing indicators;
  in the driver's view the head turns toward the mirror or over the shoulder while the look is held.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: 83 passed. New: the stalk and the self-cancel, the flash
  timing and hazard, the look memory and its window, the light and wiper switches (`controls.rs`); the selector's
  rules (`tests/vehicle.rs`); the scripted drives of `tests/determinism.rs`, `tests/replay.rs` and the server's
  replay tests now indicate, look, switch lights, hazard and wipers, reverse with R and select D again, so their
  byte-for-byte comparisons (snapshot resumed, take-over, server checkpoint) cover the new state; a restored
  snapshot shows the same switches; every press and look crosses the wire and back (`convert.rs`); a real-time
  frame held for three ticks applies its press once and the recording holds it at one tick; a checkpoint carries
  presses not yet applied (`tests/server.rs`); a protocol-1 client is refused.
- `NIX cargo clippy --workspace --all-targets`: one warning, two `Controls` methods the fault engine (step 3) will
  use. `NIX cargo fmt --all`: clean.
- After `NIX cargo build -p godot-bridge`: `GODOT res://tests/smoke.tscn --quit-after 1200` prints `SMOKE OK
  selector D, indicator left, lights dipped, look 2; moved 14.97 m forward, 0.00 m sideways, 36.3 km/h at tick 180;
  replay at tick 29 of 180, 0.20 m from the start; after the take-over replay_end -1`; the drawing test prints
  `DRAWING OK 29.9 frames per second, worst lag 0.61 m, 0 of 90 frames without movement, 48.2 km/h`; the paths test
  `PATHS OK`.

Blocked: starting Godot with `HOME=…` in front (as `run.sh` does) needs an approval this session does not have, so
the Godot checks ran Godot directly, as in the review rounds of slice 1; new scripts avoid `class_name`, so no
re-import is needed. Not checked: the look of the lamps and the head turn on a screen (no windowed run yet).

## State after review round 4 (2026-11-16)

- All six steps of the brief are built: steps 1 to 5, and step 6 (the parking exercise and the loopback TCP
  transport). Review rounds 1 to 4 are answered in `reviews/round-1.md` to `round-4.md`. Every confirmed
  finding is fixed; the one thing left is the files the build stage wrote outside the folder, which stay for
  the owner. (Round 2's refusal to checkpoint the held input was withdrawn in round 3: it is checkpointed now.)
- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes, 75 tests (sim-core 42, sim-protocol 2,
  sim-server 31). `NIX cargo clippy --workspace --all-targets`: no warnings. `cargo fmt`: clean.
- The game, without a screen: the smoke test prints `SMOKE OK …`, the drawing test `DRAWING OK …` and the
  paths test `PATHS OK` (all exit 0). The windowed screenshot run (four pictures under `local/screenshots/`)
  was last run in the build stage.
- `run.sh` now gives Godot a home in `local/godot-home/`, so Godot's settings, caches and the game's data stay in
  this folder for every run it starts.
- Not verified here: `./run.sh` as one command (this session needs approval to run scripts; its commands were
  run separately), driving by hand, the gamepad on a real device.
- Outside this folder, the build stage's direct Godot runs left Godot's settings and caches under `~/Library` and
  the game's folder `~/Library/Application Support/Godot/app_userdata/Driving Simulator/` (logs, shader caches,
  `replays/smoke.replay`). The review rounds ran Godot only headless on test scenes, with logs in `local/`.
  Nothing else outside this folder and the scratch directory was written.
- `target/` holds about 2.8 GB.

## Review round 4 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/round-4.md`. In short:

- F1: a checkpoint now carries the real-time schedule, so a host that restores it on the same clock runs its
  next ticks at the same instants (new test in `crates/sim-server/tests/server.rs`); a schedule from another
  clock does not fit and ticks start afresh, neither stalling nor bursting (second new test there).
- F2: checkpoints have their own format with a checksum over everything, controls included
  (`crates/sim-server/src/checkpoint.rs`); a damaged checkpoint is refused and the drive goes on (new test in
  `crates/sim-server/tests/server.rs`; a unit test flips every byte of a checkpoint in turn).

How it was checked: each finding's test failed on the reviewed code and passes now (results in
`reviews/round-4.md`); then `NIX cargo test --workspace --manifest-path Cargo.toml` (75 passed),
`NIX cargo clippy --workspace --all-targets` (no warnings), `NIX cargo fmt --all` (clean), and, after rebuilding
the bridge, the headless Godot tests: `SMOKE OK moved 14.21 m forward, 0.00 m sideways, 35.3 km/h at tick 174;
replay at tick 29 of 174, 0.30 m from the start; after the take-over replay_end -1`, `DRAWING OK 30.0 frames per
second, worst lag 0.62 m, 0 of 90 frames without movement, 47.4 km/h`, `PATHS OK`.

Blocked: nothing.

## Review round 3 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/round-3.md`. In short:

- F1: a checkpoint (the Snapshot control's answer) is now the server's: the simulation's snapshot plus the held
  controls and a pending reset. A fresh real-time host restoring it drives on exactly like the one that took it
  under the same clock readings (new test in `crates/sim-server/tests/server.rs`).
- F2: the sim-core interface for a reset between ticks (`Sim::request_reset`, added in round 2) let a reset
  bypass the recorder; it is removed, and the pending reset lives in the server's checkpoint again. Snapshot
  format 3.
- F3: loading a replay checks a checksum of the whole file and runs the recording once to check that its inputs
  lead to every key frame, so playing and taking over agree (new test in `crates/sim-core/src/replay.rs`;
  replay format 2). The bridge no longer loads replays itself, so the run happens on the server's thread.

How it was checked: each finding's test failed on the reviewed code and passes now (results in
`reviews/round-3.md`); then `NIX cargo test --workspace --manifest-path Cargo.toml` (71 passed),
`NIX cargo clippy --workspace --all-targets` (no warnings), `NIX cargo fmt --all` (clean), and, after rebuilding
the bridge, the headless Godot tests: `SMOKE OK moved 14.21 m forward, 0.00 m sideways, 35.3 km/h at tick 174;
replay at tick 29 of 175, 0.30 m from the start; after the take-over replay_end -1`, `DRAWING OK 30.0 frames per
second, worst lag 0.65 m, 0 of 90 frames without movement, 47.4 km/h`, `PATHS OK`.

Blocked: nothing.

## Review round 2 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/round-2.md`. In short:

- F1: a reset accepted before a checkpoint now travels in it: the request lives in the simulation's state
  (`Sim::request_reset`), so a fresh host restoring the checkpoint applies it (new test in
  `crates/sim-server/tests/server.rs`); replays record it in their inputs; snapshot format 2. The held input is
  not checkpointed, on purpose (only real-time ticks use it, and the client resends it every frame).
- F2: a replay whose end would overflow is refused as damaged; recordings must lie within `MAX_TICK` (2^62).
- F3: a parking attempt starting after the current tick is refused; so are a tick beyond `MAX_TICK`, a car with
  an undefined pose or speed, wheels tuned otherwise than the parameters, a steering angle past the lock and a
  gear counter past its threshold; growing counters saturate; snapshots carry a checksum against accidental
  damage.
- F4: Godot 4.7.2 on macOS ignores the XDG variables and follows `HOME` (new test `game/tests/paths.tscn`);
  `run.sh` sets `HOME` to `local/godot-home/` for the Godot processes it starts.

How it was checked: each finding's test failed on the reviewed code and passes now (results in
`reviews/round-2.md`); then `NIX cargo test --workspace --manifest-path Cargo.toml` (68 passed),
`NIX cargo clippy --workspace --all-targets` (no warnings), `NIX cargo fmt --all` (clean), and, after rebuilding
the bridge, the headless Godot tests: `SMOKE OK moved 14.38 m forward, 0.00 m sideways, 35.5 km/h at tick 175;
replay at tick 28 of 175, 0.28 m from the start; after the take-over replay_end -1`, `DRAWING OK 30.0 frames per
second, worst lag 0.65 m, 0 of 90 frames without movement, 47.6 km/h`, `PATHS OK with HOME=…/local/godot-home`.

Blocked: nothing.

## Review round 1 (2026-11-16)

Per finding, the verdict, the deciding test and the change are in `reviews/round-1.md`. In short:

- F1 (high): the drawn car lagged up to 5 m and stood still in 50 of 90 frames at 30 frames per second; now it
  is drawn between the two newest states (new test `game/tests/drawing.tscn`: worst lag 0.61 m at 30 frames per
  second, 0.11 m at 60, no frame without movement).
- F2: replay key frames are checked on loading (from the start, rising, within the recording) and at take-over
  (the restored tick matches the label); no `expect` left in `state_at`.
- F3: a restored state is checked as a whole (parameters, step length, the car's body and four wheels,
  the parking attempt); a damaged one is refused and the running state kept.
- F4: a reset accepted for the next tick survives a restore or take-over; refused while a replay plays.
- F5: the server thread reads every waiting message before running overdue ticks (test through the real thread
  with a gated clock, `crates/sim-server/tests/thread_loop.rs`).
- F6: a replay held at its end asks for no wake-ups (no more busy polling).
- F7: a replay or snapshot of a car with other drawn dimensions is refused.
- F8: over TCP, an unsendable reply closes the connection and ends the server; the last replies still arrive
  before the close.
- F9: the key-frame test now checks exact ticks; the old size-based test passed with key frames disabled and is
  removed.
- F10: test files stay in `local/`; Godot's own folders are documented, not redirected (not checkable here).

How it was checked: each finding's test failed on the reviewed code and passes now (results in
`reviews/round-1.md`); then `NIX cargo test --workspace --manifest-path Cargo.toml` (63 passed),
`NIX cargo clippy --workspace --all-targets` (no warnings), `NIX cargo fmt --all` (clean), and both headless
Godot tests after rebuilding the bridge: `SMOKE OK moved 14.36 m forward, 0.00 m sideways, 35.5 km/h at tick
175; replay at tick 29 of 176, 0.28 m from the start; after the take-over replay_end -1` and `DRAWING OK 30.0
frames per second, worst lag 0.61 m, 0 of 90 frames without movement, 47.4 km/h`.

Blocked: nothing.

## Step 1. The workspace and sim-core without a vehicle (done, 2026-11-15)

What works:

- A Cargo workspace (`Cargo.toml`) with four crates under `crates/`; `sim-protocol`, `sim-server` and
  `godot-bridge` are still placeholders. Rapier 3D `=0.36.1` (features `enhanced-determinism`,
  `serde-serialize`), postcard `=1.1.3` and gdext `=0.5.5` (`api-4-7`) pinned.
- `sim-core`: a 60 Hz fixed step with an integer tick as the only time; one seeded random source (SplitMix64)
  saved in the state; the events of the last tick; Rapier's `PhysicsWorld` with the flat ground. `snapshot()`
  writes the complete state (configuration, seed, tick, random source, events, physics) behind a header with a
  format version and a build id; `restore()` and `Sim::from_snapshot()` refuse foreign, damaged or other-build
  bytes and leave the state unchanged; `state_hash()` is FNV-1a 64 over the snapshot.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes; sim-core runs 11 tests. Unit tests: SplitMix64
  and FNV-1a 64 against their published test vectors; input quantisation (ends, middle, NaN, out of range);
  snapshot header refusals; the random source's position survives a snapshot and changes the hash.
  Integration tests (`crates/sim-core/tests/determinism.rs`): two runs with the same seed and inputs give
  byte-equal snapshots; the hash differs for another seed; a snapshot restores to a byte-equal state; a run
  resumed from a snapshot at tick 450 equals the continuous run, byte for byte, at every tick to 1300; damaged
  bytes are refused and the state kept.
- Without a vehicle these tests can only fail through the tick, the random source and the physics world; step 2
  runs the same tests with the car driven.

Blocked: nothing.

## Step 2. The vehicle in sim-core (done, 2026-11-15)

What works:

- `data/vehicles/sedan.toml`: the sedan's parameters in physical units (mass, body size, centre of mass height,
  axle load share, wheelbase, track, wheel radius, drive layout, suspension stiffness, damping and travel, tyre
  friction, rolling resistance, engine force and power, reverse speed, brake force and bias, handbrake, largest
  steering angle, the speed at which it halves, steering rate, drag area), each with a source grade. Parsed by
  `VehicleParams::from_toml`, which refuses unknown keys and out-of-range values.
- `crates/sim-core/src/vehicle/`: Rapier's ray-cast vehicle controller carries the body (suspension, tyre side
  friction, brake clamping); this crate adds the drivetrain (force limited by power), the gear selector (holding
  the brake at a standstill selects reverse, the accelerator selects drive), brakes with front bias, the
  handbrake, rolling resistance, air drag, and steering with a rate limit and a largest angle that shrinks with
  speed. The body rests level at its ride height from the first tick. Events: `Reset`, `GearChanged`.
  Why this controller and the one-sub-step setting: `docs/architecture.md`.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml -- --nocapture`: passes, 22 tests in sim-core.
  `crates/sim-core/tests/vehicle.rs` measured, with the shipped `sedan.toml`:
  - standing still for 10 s after 2 s of settling: drift 0.000000 m, bounce 0.000000 m, fastest 0.000001 m/s
    (limits 1 mm, 1 mm, 1 mm/s); spawned at ride height (0.0000 m settling);
  - 0 to 100 km/h in 9.52 s (target 8 to 12 s), 0.0 m off the straight line;
  - 100 km/h to 0 in 38.9 m and 2.83 s (target 35 to 45 m), no swerve, still in drive;
  - corners held for 4 s with the accelerator at 30 %: 50 km/h full right 165°, full left 165°, 30 km/h full
    right 233°, 40 km/h at 60 % right 156°; body never tilted (lowest up·y 1.000; limit 0.95);
  - largest road-wheel angle 35.0° at rest and 4.9° at 100 km/h (formula gives 4.83°);
  - holding the brake at rest selects reverse after 0.25 s; reverse holds 20.2 km/h (limit 20); the
    accelerator then brakes, stops and selects drive; handbrake 40.1 to 32.2 km/h in 1 s; reset returns the car
    to the start at rest in drive.
- `crates/sim-core/tests/determinism.rs` now drives the car (pull away, steer both ways, brake into reverse,
  handbrake, reset; a check proves the script really does all of that): equal runs give byte-equal snapshots;
  the hash differs for another seed and for a one-unit change of steering input; a snapshot (2,227 bytes)
  restores byte-equal; runs resumed from snapshots taken at ticks 150, 590 and 899 equal the continuous run,
  byte for byte, at every tick to 1300.

Blocked: nothing.

## Step 3. sim-protocol, sim-server and sim-headless (done, 2026-11-15)

What works:

- `sim-protocol`: client messages (hello, input frame, control: pause, resume, reset, snapshot, restore) and
  server messages (welcome with build id and car dimensions, refused, state update with tick, pose, speed, gear,
  wheels and events, snapshot, error). Its own wire types, independent of sim-core. Every message is the
  protocol version followed by the message, in postcard, in `codec.rs` only.
- `sim-server`: a `Host` (simulation, pacing, message handling; no threads, time passed in) and `spawn`, which
  runs a host on its own thread behind an in-memory channel carrying encoded bytes. Two pacings: real time (a
  tick per 1/60 s of the `Clock`, newest input held, at most 6 overdue ticks caught up, longer stalls dropped,
  no ticks while paused, no burst on resume) and lockstep (a tick per input frame, as fast as possible; a frame
  for any tick but the next is refused, so inputs are never dropped or run twice).
- `sim-headless <scenario.toml>`: runs a scenario through a lockstep server and prints the path as CSV
  (`tick,x_m,y_m,z_m,speed_kmh,gear`) and, last, `# final_tick=N state_hash=…`. Example scenario:
  `data/scenarios/pull-away-brake-turn.toml`.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes (sim-core 22, sim-protocol 2, sim-server 11).
  - `crates/sim-server/tests/server.rs`: 600 ticks with a reset driven through the server thread: every state
    update equals the one computed from a direct run, and the final snapshot bytes and hash are equal; hello
    answered with build id and car, refused for another protocol (in the hello and in the envelope); lockstep
    refuses a future and a duplicate frame; snapshot and restore over messages rewind byte-exactly and a bad
    restore keeps the state; real time with irregular wake-ups (7 to 31 ms) runs exactly 60 ticks per second
    over 10 s, and the announced next tick falls due at that nanosecond; a 5-tick hiccup is caught up, a 2 s
    stall is dropped; pause and resume; the newest of two frames is used and a reset acts once, at the next
    tick. All with made-up times: nothing sleeps.
  - `crates/sim-server/tests/headless.rs`: runs the `sim-headless` binary on the example scenario; all 1200
    CSV rows and the final hash equal a direct run's.
- By hand: `NIX cargo run --bin sim-headless -- data/scenarios/pull-away-brake-turn.toml` printed 1200 rows
  ending `# final_tick=1200 state_hash=984931fed8b3be01`.

Blocked: nothing.

## Step 4. godot-bridge and the game: the car can be driven on macOS (done, 2026-11-15)

What works:

- `crates/godot-bridge`: one node class, `SimBridge`. `start(vehicle_path, seed, x, z, heading)` reads the
  vehicle file, starts a real-time server thread and greets it; `send_input`, `reset`, `pause`, `resume`;
  `poll()` drains the server's messages and keeps the newest state; getters for tick, pose, speed, gear, wheels,
  the car's dimensions, events and the last error. The server thread never touches Godot; dropping the node
  (or leaving the tree) stops the thread and waits for it.
- `game/` (Godot 4.7.2): `project.godot`, `driving_simulator.gdextension` (points at
  `../target/debug/libgodot_bridge.dylib`), `main.tscn` with `main.gd`; `training_ground.gd` draws a 300 m
  square with a crossing of two roads, a ring road, solid edge lines, dashed centre lines and a row of 12
  parking bays in the accent colour; `car_model.gd` builds the car from primitives (body, glass cabin, four
  wheels with a hub bar) and turns and steers the wheels from the simulation's wheel states. Three views on C:
  behind (default, trails by heading only), driver's seat (the cabin is hidden from it, the bonnet shows), top
  (orthographic). Display: speed, gear, tick, a help line, errors in red. Keyboard as the brief says, gamepad
  triggers and left stick (with a dead zone), A = handbrake, Back = reset, Y = view. The car is drawn gliding
  over one tick toward each new state, so it is smooth at any frame rate. If the library is missing, the game
  shows "The simulation library did not load: build it with ./run.sh" instead of failing.
- `run.sh`: builds the bridge in the nix shell, imports the project when a script is newer than the last import,
  and opens the game; extra arguments go to Godot.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes (the bridge compiles; its behaviour is covered
  by the runs below).
- `godot --headless --path game --import`: imports, prints `Initialize godot-rust (API v4.7.stable.official,
  runtime v4.7.2.stable.official, safeguards strict)`, writes `.godot/extension_list.cfg`.
- Without a screen: `godot --headless --path game res://tests/smoke.tscn --quit-after 1200` loads the main
  scene, holds the accelerator through the real input path for 3 s and printed
  `SMOKE OK moved 14.37 m forward, 0.00 m sideways, 35.5 km/h, tick 175`; exit status 0.
- With the display (Metal, Apple M4 Pro): `godot --path game --resolution 1280x720 --quit-after 3000 --
  --screenshots=<folder>/local/screenshots` drove for 3 s, saved `local/screenshots/view-behind.png`,
  `view-driver.png`, `view-top.png` and quit by itself (exit 0). The pictures show the car on the road with the
  display, the bonnet from the driver's seat, and the car from above.
- `./run.sh` itself was not run: this session's permission system asks for approval to run a script, and the
  brief says not to try variants. Its three commands were each run as above (`cargo build -p godot-bridge` in the
  nix shell, the import, the game).

Not checked: driving by hand with keyboard and gamepad (no one at the keys in this session); the gamepad mapping
is untested on a device.

Blocked: nothing.

## Step 5. Replays, version 0 (done, 2026-11-15)

What works:

- `crates/sim-core/src/replay.rs`: a `Recorder` keeps the input of every tick and a complete snapshot every 300
  ticks (5 s); a `Replay` serialises with a header (magic, format version, build id) and refuses foreign,
  damaged or other-build files. `state_at(T)` restores the nearest key frame at or before T and re-runs the
  recorded inputs up to T; `truncated(T)` keeps the history up to T so recording can go on after a take-over.
- The server records everything driven live (from the start, a restore or a take-over). New controls:
  `GetReplay` (the recording, or the replay playing), `PlayReplay(bytes)` (recorded inputs replace live input;
  holds at the end), `TakeOver { tick }` (from the replay playing, or a rewind of the drive so far). State
  updates say when a replay plays and which ticks it covers.
- The game: K saves the drive to `user://replays/last.replay` (Godot's per-user folder), P plays it, T takes over
  at the tick on screen; the display shows `REPLAY 2.0 / 2.9 s · T take over` while one plays.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes (sim-core 26, sim-protocol 2, sim-server 16).
  - `crates/sim-core/tests/replay.rs`: a 1000-tick recorded drive (with a reset and the handbrake) saved and
    loaded; take-overs at ticks 0, 1, 299, 300, 301, 450, 599, 600, 699, 700, 701, 999 and 1000 each give a
    snapshot byte-equal to the continuous run's at that tick; a run continued from a take-over at 520 with new
    inputs equals the continuous run with the same inputs, and the resumed recording replays to the same state;
    key-frame count and size (a 1000-tick replay is 16,874 bytes; a snapshot 2,080); refusals.
  - `crates/sim-server/tests/replay.rs`: through messages: a 700-tick drive recorded by one server is played by
    another (another seed): each of 400 played ticks equals the original although junk live input is sent; a
    take-over at 350 equals the original at 350 and live driving then continues like the original; the new
    recording holds both parts; playback holds at its end (lockstep refuses further frames) and a take-over at
    the end resumes; real-time playback runs 90 ticks for a 90-tick replay in 3 s and stops; a take-over without
    a replay rewinds the drive (the dropped future is refused afterwards); a damaged replay is refused and
    driving goes on.
- Without a screen, through the real bridge: `godot --headless --path game res://tests/smoke.tscn --quit-after
  1200` printed `SMOKE OK moved 14.54 m forward, 0.00 m sideways, 35.7 km/h at tick 176; replay at tick 29 of
  176, 0.30 m from the start; after the take-over replay_end -1`; exit status 0.
- With the display: the screenshot run still works (exit 0, three pictures).

Blocked: nothing.

## Step 6, part 1. A first parking exercise (done, 2026-11-16)

What works:

- `crates/sim-core/src/parking.rs`: a row of 12 bays (2.5 by 5.5 m, lines 0.15 m) east of the north-south road,
  defined in sim-core so the game draws exactly what is judged. Each attempt draws its target bay from the
  simulation's seeded random source (its first use; a reset starts a new attempt and draws again). Every new
  contact of the car's outline with a painted bay line counts as a touch (a separating-axis test of the turned
  outline against each line). Parked = the outline fully inside the target bay and standing still (below
  0.05 m/s) for 0.5 s. Events `LineTouched` and `Parked`; the exercise is part of the state, so snapshots,
  replays and take-overs carry it.
- The protocol's welcome carries the bays and lines; state updates carry the target bay, touches and the time to
  park. The game draws the bay lines from them, highlights the target bay and shows
  "Park in bay 7 (highlighted, east of the road ahead) · line touches: 0", then "Parked in bay 7 in 23.4 s ·
  line touches: 1 · R for a new bay".

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes (sim-core 33, sim-protocol 2, sim-server 16).
  - Unit tests (`parking.rs`, `rng.rs`): no line crosses any bay; a car outline turned 45° crosses both side
    lines and no longer fits; one moved 0.6 m touches only the right line; a turned outline beside a line's
    corner is separated by its own edge normal; rolling over a line twice counts two touches; parking needs 30
    still ticks; `Rng::below` stays in range and reaches every value.
  - `crates/sim-core/tests/parking.rs`, with the real car: a car started nose-in in the bay its seed draws is
    parked after exactly 30 ticks with 0 touches (one `Parked` event); driving forward over the back line gives
    exactly one `LineTouched` and no parking; different seeds draw different bays, the same seed the same bay,
    and resets start fresh attempts with new draws.
- In the game: the headless smoke test still prints `SMOKE OK …` (exit 0); the windowed screenshot run saved
  `local/screenshots/parking-bays.png`, a top view of the 12 bays drawn from the simulation with the target bay
  (7) highlighted and the task line on screen.

Not checked: parking by hand in the game (no one at the keys).

Blocked: nothing.

## Step 6, part 2. A loopback TCP transport for sim-headless (done, 2026-11-16)

What works:

- `crates/sim-server/src/tcp.rs`: the same encoded messages over TCP, each framed by its length (u32,
  little-endian, at most 64 MiB). `serve_one` accepts one client and pumps the socket into the same server loop
  the in-memory channel uses; `TcpClient` is the client's end. A `Connection` trait covers both transports.
- `sim-headless <scenario.toml> --tcp` listens on a free port of 127.0.0.1 and runs the scenario over TCP.

How it was checked:

- `NIX cargo test --workspace --manifest-path Cargo.toml`: passes (sim-core 33, sim-protocol 2, sim-server 18).
  A unit test round-trips frames and refuses an oversized length and a cut frame;
  `crates/sim-server/tests/headless.rs` runs the binary on the example scenario with and without `--tcp`: the two
  outputs (1200 CSV rows and the final hash) are byte-identical.

Blocked: nothing.
