# Slice 4, review round 1: answers

## How this round was verified

Twelve findings were verified by a test written before any fix and run on the unchanged code:
- the F1 cases (two tests), F2, F3, F4, F6, F7, F8, F9, F12, F13 and F14, in `crates/sim-core/src/traffic_tests.rs`;
- F10, in `crates/sim-core/src/street_tests.rs`.

Each failed on the unchanged code, so each finding is confirmed. One of them, the F1 occupancy case, first passed for
the wrong reason: another vehicle I had placed held the waiting car. I separated the two checks, and it then failed on
the cut network, as the reviewer predicted.

F5 and F11 were confirmed by reading the unchanged code:
- **F5:** `plan` cleared `waiting_since` once the speed reached 0.05 m/s, and the standoff exemption needed it set on
  both vehicles.
- **F11:** `lib.rs` passed `view.forward_speed`, and `contacts` stored its absolute value.

Their regression tests were written with the fixes and pass now.

All fourteen are fixed. Following the coordinating session's note, each is named with its class:
- **Settled as a class**, the class's rule written in `docs/architecture.md`, kept by the code and walked by a seeded
  test that prints its seed: F1, F2, F3, F6, F8, F9, F10, F12, F13.
- **Settled as a case:** F4, F5, F7, F11, F14.

Every reviewer's case is also kept as a named regression case: the `round1` module of `traffic_tests.rs`, and the F10
test in `street_tests.rs`.

The class walks found three more members of their classes, now fixed (details under F1 and F3).

The whole suite is green through the nix shell (25 test binaries), and clippy, with the examples, and fmt are clean.

## F1 (high): traffic treats lane cuts as physical boundaries

- **Class:** slice 3's rule 1, answers that depend on how the lines are cut, now in the traffic. Its second case, so
  settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round1::f1_a_cut_after_the_junction_changes_neither_occupancy_nor_room_to_leave`: on the cut network, the
    occupied path and the missing room after the junction were not seen (`None`);
  - `round1::f1_a_cut_before_the_junction_keeps_the_players_priority`: on the cut network, the player's priority was
    not seen.
  - The class walk: `the_traffic_does_not_depend_on_how_the_lanes_are_cut`. The district is densified and cut at 40
    seeded places, for two seeds and four simulated minutes each. Every vehicle gets the same entry and leaving ticks
    and the same place every half second, to 1 cm.
- **Rule and change:** the traffic walks the road by distance.
  - A vehicle occupies every link its body covers (`Snapshot::of`).
  - Room after a junction is measured along the lanes joined end to end (`room_after`), and so is the player's
    approach to a junction (`approach`).
  - The look-ahead is bounded at the road users themselves, never where a link begins.
  - A crossing's stretch of a lane comes from projecting its corners on the whole lane.
  - The class walk found the last two: a leader near the 150 m look-ahead was seen or not depending on where the
    pieces began, and a crossing cut in two gave each piece a wrong stretch.

## F2 (high): an arrival can spawn overlapping a stationary player outside an entry

- **Class:** the player's car is a road user like any other: every check that reads the vehicles must read it the
  same way. F2, F3 and F9 are three cases of it in this round, so settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round1::f2_no_arrival_enters_onto_a_player_standing_before_the_entry`: on the unchanged code, vehicle 0x0
    entered onto the player.
  - The class walk: `the_players_car_is_a_road_user_like_any_other`. Nine seeded cases put the player in a lane,
    across one, aslant, in a junction, before an entry, beyond a crossing, at a red light, crawling and reversing.
    With the physics stepped, no vehicle touches it, enters onto it or stands on a crossing for it. Once it is taken
    away, the queue behind it moves on.
- **Rule and change:**
  - The player's footprint occupies every lane and path it covers, and the checks read it there.
  - An arrival enters only with its box, from the lane's start back by its length, clear of the player's box by the
    data's margin (`room_to_enter`).
  - A box behind a route's start now goes on along the first link's direction, not clamped to its start
    (`along_route`).

## F3 (high): a player waiting at red blocks conflicting green traffic

- **Class:** the player as a road user (above), and rule 5: one meaning of the give-way table for every road user.
- **Verdict:** confirmed and fixed.
- **Test:** `round1::f3_a_player_waiting_at_red_does_not_hold_up_green_traffic`. On the unchanged code, the green
  driver was held at its line (room 0.8 m). It is walked in the class test by the case at the red light.
- **Rule and change:** one function, `waits_for`, reads the table for vehicles and for the player's car alike. Between
  paths under signals neither waits for the other (the plan keeps them apart); only occupancy counts.
- **Also found by the class walk, in my own check:** it counted a vehicle's wait at red as waiting at a clear
  junction. It now counts only time spent waiting while the way is clear.

## F4 (medium): a trailing vehicle on a sibling path stops the vehicle ahead

- **Settled as a case:** the first of its kind.
- **Verdict:** confirmed and fixed.
- **Test:** `round1::f4_a_vehicle_behind_on_a_sibling_path_does_not_stop_the_one_ahead`. On the unchanged code, the
  leader's room was 0.
- **Change:**
  - A vehicle on another path from the same lane is followed only while it is ahead and its rear is less than the
    data's distance into its path.
  - A driver also follows one leader again, the nearest road user ahead, not every one within the look-ahead.

## F5 (medium): the standoff winner loses permission before entering

- **Settled as a case.**
- **Verdict:** confirmed by reading and fixed.
- **Test:** `round1::f5_the_standoff_winner_keeps_its_grant_until_it_has_entered`. It uses a cycle of priority at
  the district's uncontrolled T-junction, each driver waiting for the next. The first to have stopped goes after the
  standoff time, keeps its grant as it moves off and enters its path without stopping again.
- **Change:** a vehicle keeps a grant (`Car::granted`, the route index of the path) from the moment the standoff rule
  lets it go until it is on that path.

## F6 (medium): amber is decided at the look-ahead boundary instead of phase start

- **Class:** one rule for the traffic and the fault engine where both judge the same thing. Slice 3, round 5, F1 was
  its first case, so settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round1::f6_an_amber_is_decided_when_it_begins`. Starting 46.5 m back at 50 km/h, the unchanged code decided
    "go" at 40 m; the driver now keeps "stop".
  - The class walk: `the_traffic_and_the_fault_engine_judge_amber_and_stops_alike`. It covers 80 seeded distances and
    speeds when an amber begins, each compared with the fault engine's rule.
- **Rule and change:**
  - The amber is decided at the tick it begins, by the fault engine's own function (`street::amber_needed_m`).
  - A driver goes on only where that rule excuses it (it could not stop), it is across before red at its speed, and
    it has room to leave. Otherwise it stops: a driver of the model brakes without the reaction time the profile
    allows a person, so it can.
  - An amber first seen later is one it could have stopped for.

## F7 (medium): amber commitment overrides speed and braking constraints

- **Settled as a case** (with F6's rule).
- **Verdict:** confirmed and fixed.
- **Test:** `round1::f7_an_amber_gone_through_does_not_force_acceleration`. On the unchanged code, the driver
  accelerated at 1.8 m/s² at its desired speed; it no longer accelerates.
- **Change:** the forced acceleration is gone. A driver that goes on keeps its constrained acceleration. F6's rule
  (go only if across before red at its speed) is what makes that enough.

## F8 (medium): traffic accepts a rolling stop that the player judge rejects

- **Class:** one rule for the traffic and the fault engine (with F6).
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round1::f8_a_creep_is_no_stop`: the unchanged code counted 120 ticks of creeping at 0.04 m/s as standing.
  - The class walk compares creeping speeds from 0 to 0.04 m/s with the fault engine's measurement.
- **Rule and change:** at rest means below `judge::REST_SPEED` for every road user, and the traffic's own 0.05 m/s is
  gone.

## F9 (medium): crossing clearance ignores the player's car beyond it

- **Class:** the player as a road user (with F2).
- **Verdict:** confirmed and fixed.
- **Test:** `round1::f9_a_player_beyond_a_crossing_keeps_the_crossing_clear`. On the unchanged code, the driver would
  have stopped on the crossing. It is walked in the class test by the case beyond a crossing, which also checks that
  nobody stands on a crossing.
- **Change:** `free_beyond` reads every road user, the player's car among them. A driver that can still stop waits
  before the crossing, under the hard limit.

## F10 (medium): an accepted stop-line offset disables the player's crossing judgement

- **Class:** which line owns this place. Slice 3, round 6, F4 was its first case, so settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:** in `crates/sim-core/src/street_tests.rs`:
  - `a_line_moved_within_the_tolerance_still_judges_a_red_light`, the reviewer's case. On the unchanged code, no
    fault was raised.
  - `every_line_moved_within_the_tolerance_is_still_judged`: every signal and stop line of the district, moved by
    seeded offsets along and across within the tolerance. On the unchanged code, it failed at stop line 5.
- **Rule and change:** a line belongs to the lane it lies across, within the tolerance the network accepts. The owner
  of a crossing is asked twice `JOIN_M` behind the line (`street.rs`).

## F11 (medium): contact records use forward speed instead of the player's actual speed

- **Settled as a case.**
- **Verdict:** confirmed by reading and fixed.
- **Test:** `round1::f11_a_contact_records_the_players_whole_speed`. A body moving sideways at 3 m/s against a
  parked car records 10.8 km/h.
- **Change:** `contacts` reads the size of the chassis' velocity on the ground itself. The caller no longer passes a
  speed.

## F12 (medium): storage order still changes serialized traffic state

- **Class:** rule 3. Its test checked only a projection of the state, so settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round1::f12_storage_order_changes_no_byte_of_the_state`: on the unchanged code, the bytes differed.
  - The class walk: `the_order_of_storage_changes_no_byte_of_the_state`. Seeded orders of storage before every step,
    with the physics stepped, give the same traffic and physics bytes.
- **Rule and change:** the vehicles are stored in the order of their identities after every step, and `Traffic::check`
  refuses another order. The test harness now steps the physics.

## F13 (medium): vehicle dimensions and behavioural gaps are still hardcoded

- **Class:** rule 6, parameters are data. Settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round1::f13_a_parked_van_has_the_vans_size`: on the unchanged code, a parked van was 4.6 m by 1.9 m.
  - `parked_vehicles_have_their_declared_sizes_and_fit_their_bays`: each kind alone parks with its declared size,
    and a 7 m kind parks nowhere.
- **Rule and change:** the data (version 2) now holds the hard clearance, anticipation share, queue speed, sibling
  distance, floor of a time of arrival, indicator distance, entry margin and bay margin. A parked vehicle has its
  kind's size; a kind that does not fit a bay with the margin is not parked there.
- **What stays in code, and why:**
  - the step, which is the simulation's;
  - the rest speed, which is the fault engine's measurement (F8);
  - the drawing radius, which is what is drawn, not what is simulated.

## F14 (medium): the lane-band invariant does not inspect a vehicle's occupied band

- **Settled as a case:** a test gap.
- **Verdict:** confirmed and fixed.
- **Test:** `round1::f14_a_vehicle_wider_than_its_lane_is_off_its_band`. On the unchanged code, a 4 m wide vehicle
  passed as within its 3.25 m lane.
- **Change:** the checks after every step now test each box's corners against the bands of the lanes and paths it
  covers (`Traffic::band_excess`). The allowance is the (L/2)²/2R a straight box sweeps on a curve, and behind an
  entry the first lane's band goes on. They also check that every collider is where its vehicle is, that no two boxes
  overlap with the parked cars included, and the harness steps the physics.

## Left as it was

- **The player class test takes about 76 s:** nine cases, eight simulated minutes each, with physics.
- **The long run for hours** stays ignored by default (`traffic_keeps_its_rules_for_hours`).
- **Step 5 of the brief** (the game showing the traffic) and the rest of step 6 are not built. They are listed in
  `PROGRESS.md`.
