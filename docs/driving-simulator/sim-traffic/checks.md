---
id: 01a25175-356c-757d-bede-f085bc0e482c
title: The other drivers' checks
type: reference
visibility: internal
status: current
updated: 2026-12-13T07:07Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2095
  - T-2104
  - T-2191
  - T-2229
  - T-2190
  - T-2249
  - T-2250
  - T-2321
  - T-2322
  - T-2088
spec: []
code:
  - driving-simulator/crates/sim-core/src/traffic_tests.rs
  - driving-simulator/crates/sim-core/tests/traffic_replay.rs
---
# The other drivers' checks

## What it covers

The checks the traffic's tests make after every step of the long runs, the long runs themselves, and the test that
walks the traffic's rules. The sources are `driving-simulator/crates/sim-core/src/traffic_tests.rs` and, for
snapshots and replays, `driving-simulator/crates/sim-core/tests/traffic_replay.rs`. How the traffic works is on
[its page](README.md).

## Reference

### After every step

After every step of the long runs, the tests check that:

- no two boxes overlap by more than 1 cm, parked vehicles included;
- every box lies within the bands of the lanes and paths it covers, to 1 cm, each corner measured plainly with nothing allowed for curves;
- every collider matches its vehicle, corner by corner, in height and in size, to 1 mm;
- no line is passed on red or on red with amber;
- every vehicle leaves within the limit of the traffic data it is driven with, 15 minutes on the district;
- every waiting line is in the order of arrival, by time and then identity, and holds only arrivals that enter on its
  lane;
- at most one vehicle enters from each entry in a step, and every arrival that came due has entered or still waits;
- nobody waits more than 10 s at a junction whose way is clear;
- nobody stands at rest with its body on a junction path for more than 3 s, unless it waits at its line.

A junction's way is clear for a driver waiting at its line when all of these hold:

- its light is green, or it has none;
- nobody is on its path or on a path conflicting with it;
- nobody is coming to such a path within 60 m;
- nobody is in the first 10 m after its path.

A road user is where its body is: on every lane and path its box covers, as the rules count it. The first 10 m after
a path are measured along the waiting driver's route, however its lanes are cut, as rule 13 of
[the system model](../system-model.md#the-road-network) asks.

The player's car counts in more places, since the check does not know which way it will go. It counts anywhere on
the junction, in the first 10 m after the path, and on any lane from which a conflicting path starts within 60 m.
A driver that waits while the player's car is on the junction is not caught, even when the car is on a path that
does not conflict with the driver's.

The stand on a junction path counts a vehicle below the rest speed with any part of its box on a path and no wait at
a line recorded. Its limit is 180 ticks, 3 s, from the first step that saw the vehicle standing there. Its failure
names the vehicle, the path, since when, and the nearest vehicle ahead along its route within 60 m, with its
distance and speed. Only the long runs make this check: other tests stand vehicles on paths on purpose.

### The long runs

`traffic_keeps_its_rules_over_several_seeds` runs three seeds: one for 16 simulated minutes, so that the 15-minute
deadline is reached, and two for 6. `traffic_keeps_its_rules_for_hours` runs five seeds of two hours each. A seed
stops at its first failure, and the test fails at the end with every seed's failure and what the traffic says of
the vehicles it names.

Run on 2026-12-12, the two-hour run held on all five seeds, with every check after every step. The district had
at most 36 driving vehicles at once, excluding parked vehicles. None was on the road longer than 630 s of the
900 allowed.

`traffic_keeps_its_rules_on_a_large_grid` runs the measurement grid of 72 streets each way with data of its own: the
shipped data at twice its arrival rates, no parked cars and a limit of 1,800 s. The count is held at 2,000 vehicles:
reached within 30 simulated minutes, then kept within a tenth of it for 40 minutes, on five seeds.

On 2026-12-12 the run took 33 minutes in the release build on an Apple M4 Pro, and every check held on all five seeds,
the limit included. The slowest vehicle of each seed was on the road between 964 and 1,392 s, and the count stayed
between 1,960 and 2,003. The grid's slowest vehicles wait at the lights of its edge's exits, which give their approach
12 s of a 94 s cycle, since a driver takes the way out with the fewest junctions.

### Run by hand

These checks are left out of the normal test run, and so is the measurement of [what one step costs](step-cost.md). Each check runs from the repository's root with `nix develop --command
cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact traffic::tests::`
followed by its name and `--nocapture`:

| Test | What it adds to the normal run |
|---|---|
| `traffic_keeps_its_rules_for_hours` | The two-hour run above. |
| `traffic_keeps_its_rules_over_several_seeds_in_full` | The two shorter seeds for 10 minutes. |
| `the_players_car_is_a_road_user_like_any_other_in_full` | Every case for three minutes with the player and five after it. |
| `no_driver_drives_into_the_players_car_crawling_in_full` | Up to three minutes crawling, up to three more at a junction's line, and five after. |
| `the_arrivals_do_not_depend_on_the_player_in_full` | Six minutes, the entry blocked for three. |
| `round1::f2_no_arrival_enters_onto_a_player_standing_before_the_entry_in_full` | 20 minutes instead of 5. |
| `traffic_keeps_its_rules_on_a_large_grid` | The large grid above: five seeds of 40 minutes with 2,000 vehicles. |

The large grid's run is meant for the release build, about 30 minutes: `nix develop --command cargo test --release
--manifest-path driving-simulator/Cargo.toml -p sim-core --lib -- --ignored --exact
traffic::tests::traffic_keeps_its_rules_on_a_large_grid --nocapture`.

### The walking tests

The `round3` tests in `traffic_tests.rs` cover an uncontrolled merge, pedestrian crossings and collider positions.
Eight ties at the merge check that each driver enters and that the first driver's rear clears before the next enters.
Cars and vans wait at a blocked crossing, including at its exact edge and with two crossings in either travel direction.
They move when the player leaves. Moving, raising or turning a collider alone tests the same 1 mm limit as moving its body.

In `tests/traffic_setup.rs`, `round3_kind_and_colour_indices_fit_at_load_and_at_start` checks both ways to supply traffic data.
The file reader and a drive started directly accept 256 kinds or colours per kind and refuse larger lists.

In `src/lib.rs`, the snapshot checks refuse a future entry and waits outside the interval from entry to the saved tick.
Both endpoints are valid. A refused wait leaves the running drive unchanged.

These tests walk the traffic's rules over seeded or listed cases:

| Test | What it walks |
|---|---|
| `a_snapshot_in_the_middle_of_traffic_resumes_like_the_uninterrupted_run` | Rule 18 of [the system model](../system-model.md#the-traffic): three seeds of the shipped traffic at twice its arrivals. Each takes a snapshot at the first tick, from a seeded one, at which more than five vehicles drive, some standing and some moving. Restored into a new simulation and in place, it reaches the same state hash as the run that was not stopped, tick for tick, for 10 s. A twin left out of the normal run takes eight seeds for a minute each. |
| `a_replay_in_traffic_reaches_every_key_frame_and_a_take_over_continues_like_the_drive` | Rule 18: a drive in traffic recorded and played from its first key frame reaches the drive's state hash at every key frame, and is the same replay once saved and loaded. A take-over at a key frame the seed picks continues tick for tick like the drive. |
| `the_traffic_does_not_depend_on_how_the_lanes_are_cut` | Rule 13 of [the system model](../system-model.md#the-road-network): two seeds over four simulated minutes, the district given with a point every metre and cut at 40 seeded places. Every vehicle enters and leaves at the same tick, and its place agrees within 1 cm. |
| `the_traffic_with_the_player_does_not_depend_on_how_the_lanes_are_cut` | Rule 13 with the player's car standing: cuts 1 m before every stop line, in the middle of every crossing and 1 m after every entry's start, and 20 seeded cuts, over three seeds. |
| `the_arrivals_do_not_depend_on_the_player` | Rule 19: three seeds of two minutes, with no player, with the player in the main road, and with the player blocking an entry for the first minute. |
| `arrivals_follow_the_vehicle_shares` | Five seeds put the first arrival's draw just below, at and just above 75 %, and just below and at 50 %. A draw of 50 % picks a car with the default shares and a van with equal weights. |
| `indicators_and_brake_lamps_follow_the_thresholds` | The left or right indicator stays off at 40.01 m, lights at 40 m, stays on at 39.99 m and through the turn, then goes off. Both indicators stay off going straight. Brake lamps stay off at 0.49 and 0.50 m/s² of braking and light at 0.51 m/s² or at rest. |
| `an_arrival_takes_the_lane_its_route_needs_and_its_turns_keep_the_shares` | 2,000 arrivals at each of the district's two entries: at the first junction, and at the second after straight on, the turns keep within 0.03 of the turning shares. Every route is one chain from an entry to a way out. |
| `the_arrivals_routes_do_not_depend_on_how_the_lanes_are_cut` | Rule 13: two seeds of 1,000 arrivals per entry, on the district with one lane cut where the lane beside it is not, and with 40 seeded cuts. Every arrival takes the same lane and the same junction paths. |
| `routes_keep_the_shares_where_paths_share_a_turn_or_a_lane` | One more path at the first junction. A second straight path, into the lane beside, leaves the shares as they are. A straight path into the lane the left turn reaches takes about a third of the straight routes. Every route stays one chain. |
| `on_a_grid_with_two_lanes_each_way_every_arrival_takes_a_candidate_and_reaches_a_way_out` | A generated grid of six streets each way, its main streets with two lanes each way, on three seeds. Every arrival enters on one of its entry's lanes, and its route is one chain to a way out. |
| `a_waiting_line_with_both_entries_arrivals_survives_a_snapshot` | Rule 18: a player's car stands in the outer entry lane until a waiting line holds arrivals of both entries. The traffic and the physics, through postcard, pass the state check and run ten minutes to the same bytes. |
| `the_plan_reads_the_decisions_worked_out_once_and_they_are_those_worked_out_afresh` | Rule 20: each vehicle's amber and its decision at the junction ahead, as the plan reads them from the snapshot, are those worked out afresh, at every step. It walks a standoff whose winner and grant the standoff rule covers, and three minutes of the district's traffic at twice its arrivals. |
| `the_order_of_storage_changes_no_byte_of_the_state` | Rule 20: two seeds, the vehicles' storage shuffled before every step, the traffic's and the physics' bytes compared every 600 ticks. |
| `the_players_car_and_a_vehicle_in_its_place_are_given_way_to_alike` | Rule 22: 120 cases in which a minor road's driver waits for the player's car exactly when it would wait for a 4.5 m by 1.9 m vehicle in its place. |
| `never_two_road_users_on_conflicting_paths_at_once` | Rule 22: 60 cases of two to four drivers at the district's junctions without lights that have four paths or more; everyone enters within a minute. |
| `a_tie_where_neither_has_priority_never_lets_both_in` | Rule 22: where the give-way table gives neither of two road users priority, two drivers due at exactly the same instant. In the district all 24 such pairs are under signals: at each, two exact ties never put both on their paths at once, and both enter within two cycles. A pair with neither priority nor signals fails the test. |
| `the_driver_model_is_its_formula_with_the_datas_numbers` | Rule 23: 2,000 drivers drawn from the data's ranges, at desired speeds from 0.01 to 20.01 m/s and speeds from 0 to 25 m/s, free or behind a leader. |
| `an_unchanged_limit_after_a_cut_is_no_braking_event` | The test checks rule 13 of [the system model](../system-model.md#the-road-network) on two parallel 200 m lanes at 45 and 36 km/h. A driver at 11 m/s has its front 20 m along the slower lane. Both lanes are cut at 24 m, then tested on four seeds with one cut behind the front and two ahead. Acceleration matches the uncut case bit for bit. It also matches when the front is exactly at the start of a 25 km/h piece cut 3 m farther on. |
| `a_lower_limit_ahead_is_braked_for_however_the_lane_is_cut` | A 25 km/h piece lies exactly 10 m ahead of a driver at 11 m/s on a 36 km/h lane. The braking it needs decides the acceleration, bit for bit the same with a cut before it and after it. |
| `a_curve_ahead_is_braked_for_however_the_lane_is_cut` | A turn lies 50 m ahead, beyond the distance at which a driver judges whether to enter the junction. The curve speed decides the acceleration, which stays bit for bit the same with a cut before or after the turn. |
| `braking_that_needs_exactly_the_threshold_is_not_asked_for` | A lower limit 17.5 m ahead needs exactly 0.3 times the driver's comfortable deceleration. The driver keeps accelerating because only a demand above that threshold calls for braking. |
| `the_players_car_is_a_road_user_like_any_other` | Nine cases of a minute, then until the queue has moved on. The player's car stands in a lane, across one, aslant, in a junction, before an entry, beyond a crossing and at a red light. It also crawls at 1 m/s and reverses at 0.5 m/s. A vehicle has moved on once it has been 15 m from where it stood, or has left. |
| `no_driver_drives_into_the_players_car_crawling` | Nine cases: the car crawls at 0.5 to 2 m/s along a lane of the main road, astride the line between two lanes the same way or across the centre line, or through a junction. Each case is about one traffic: behind the car in its lane or in the lane on its left, against it in that lane, or crossing its path. At a junction the car waits at its line for that traffic. It never appears or moves where a road user could not stop for it; no vehicle's box touches it. Every case meets its traffic and holds a queue of it, and once the car is gone that queue moves on. |
| `the_traffic_and_the_fault_engine_judge_amber_and_stops_alike` | 80 ambers under both amber rules, 5 to 100 m from the line at 4 to 13.8 m/s; stops with creeps up to 0.04 m/s, which count only below the rest speed. |
| `a_front_exactly_on_a_line_it_must_stop_at_stays` | A driver whose front stands exactly on a line it must stop at does not move past it, at eight lines or more. |
| `the_geometry_checks_see_the_footprint_each_vehicle_occupies` | 150 collider changes of up to 4 mm, caught exactly when past 1 mm, and 40 vehicles widened by up to 1.6 m, whose band excess is what their corners measure. |
| `the_clear_junction_check_is_defined_by_the_junction_alone` | 400 cases over twelve scenes, each played on the district and on the district cut 1 to 9 m after the start of every lane leaving a junction. A driver held at its line, with one seeded road user or the player's car near it, is caught after 10 s exactly when its junction is clear. Everybody is placed by distance from a line; a tail left on a conflicting path holds the driver, one that has just left it does not. |
| `a_driver_does_not_follow_another_onto_a_path_when_the_queue_after_it_leaves_room_for_one` | [The room after a junction](driving.md#the-room-after-a-junction): twelve seeds, half with the lane after cut within its first 16 m. A standing queue leaves room for one car or van, and another crosses the path ahead at 3.5 to 5 m/s. The driver behind waits at its line, the one ahead stands clear, and nobody is left on the path. A creeping queue holds it too. |
| `a_line_of_cars_through_a_green_keeps_flowing_while_the_lane_after_moves` | The room after a junction: twelve seeds at a green. A car is on the path ahead, and the one before it moves in the lane after at 3.5 to 5 m/s, beyond the driver's own length and gap. The driver enters without stopping. |
| `a_road_user_within_the_drivers_own_length_and_gap_after_the_path_holds_it_moving_or_not` | The room after a junction: twelve seeds, with the path empty and with a car on it. A road user faster than the queue speed with its rear within the driver's length and gap holds the driver at its line. |
| `each_road_user_on_the_path_lengthens_the_room_and_a_line_within_it_holds_the_driver` | The room after a junction: twelve seeds. A stop, give-way or no-sign line beyond the driver's own length and gap holds it while a car is on the path, and not while the path is empty. With two vehicles on the path, or the player's car, a queue 5 to 35 cm short of the room they add holds the driver, and one as far beyond it does not. |
| `the_long_runs_catch_a_vehicle_standing_on_a_junction_path_and_name_what_holds_it` | The stand on a junction path: caught after 3 s exactly, naming the vehicle, the path and the vehicle ahead. Not caught while the vehicle waits at its line, moves above the rest speed or has stood less than 3 s, nor while the check is off. |
| `the_standoffs_turn_passes_a_driver_without_room_to_the_next_to_have_stopped` | [Rule 16 of the traffic](README.md#how-they-drive): three seeds, six cases each, at the cycle of priority of the district's uncontrolled T-junction. The first to have stopped has no room, the player's car standing in its lane after. The junction has no winner until the second driver has waited 4 s. That driver wins the turn on that tick and enters first, followed by the third. The first stays at its line, and no two are ever on conflicting paths. |
| `the_standoffs_turn_never_goes_to_a_driver_held_by_its_signal` | The test checks rule 16 of the traffic in two snapshots, one at red and one at amber. In each, the driver has already waited 5 s at the line and the junction has no winner. |
| `the_standoffs_turn_goes_to_a_driver_at_a_stop_sign_once_its_stop_is_made` | Rule 16 of the traffic: a driver at a stop sign waits for the player's car standing at its line on the main road. It has no turn before its stop is made, and the junction's turn once it is. |
| `where_every_waiting_driver_is_held_by_its_own_line_or_room_nobody_takes_the_turn` | Rule 16 of the traffic: two drivers whose paths join one lane, the player's car standing in it. Neither takes the turn, no grant is given, and nobody enters in 10 s. |
| `parked_vehicles_have_their_declared_sizes_and_fit_their_bays` | Each kind on its own has its declared size and fits its bay with the margin; a 7 m vehicle parks in no 6 m bay. |
