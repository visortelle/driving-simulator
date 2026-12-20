# Slice 4, review round 2: answers

## How this round was verified

Thirteen deciding tests were written before any fix and run on the unchanged code. All thirteen failed, so all
eleven findings are confirmed:
- F1, F2 (three cases), F4, F5, F6, F8, F9, F10 and F11 in the `round2` module of
  `crates/sim-core/src/traffic_tests.rs`;
- F3 in `crates/sim-core/src/street_tests.rs`;
- F7 in `crates/sim-core/src/lib.rs`.

F6's claim names two places, a junction and a crossing, and the reviewer's case covers the junction. I wrote a
fourteenth test for the crossing after the junction fix. It failed on that code, and passes after the crossing fix.

All eleven are fixed. Following the coordinating session's note, each is named with its class:
- **Settled as a class:** F1, F2, F3, F5, F8, F9, F10 and F11. Each class's rule is written in `docs/architecture.md`
  and kept by the code. Each is walked by a seeded test that prints its seed when it fails, with the reviewer's case
  kept beside it as a named regression case.
  - F2, F3, F5 and F8 continue round 1's classes A, D, B and C.
  - F11 continues rule 6, settled as a class in round 1.
  - F1, F9 and F10 are second cases of something round 1 settled as a case (F5, my own check's fix, and F14). They
    are now classes E, G and F.
- **Settled as a case:** F4, F6 and F7, each the first case of its class in this slice (reasons under each).

The class walks found three more members of their classes, now fixed:
- the player's car still disabled the clear-junction check anywhere within 60 m (F9);
- a box laid along the direction at its middle stuck 3 cm out of its band (F10);
- the crossing that F6's claim names (F6, settled as a case).

The whole suite is green through the nix shell (25 test binaries), and clippy, with the examples, and fmt are clean.

## F1 (high): a standoff grant does not reserve entry against conflicting drivers

- **Class:** E, junction exclusion: never two road users on conflicting paths at once. Round 1's F5 (the grant lost
  before entering) was its first case, settled then as a case. This is its second, so it is settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f1_a_standoff_grant_never_lets_two_conflicting_drivers_in_together`: the reviewer's case at the
    uncontrolled T-junction. On the unchanged code: "tick 1090: both conflicting drivers are in the junction".
  - The class walk: `never_two_road_users_on_conflicting_paths_at_once`. It runs 60 seeded cases at the district's
    junctions without lights, each with two to four drivers on paths from different lanes. Each driver either stands
    at its line, its stop made, having waited one to ten seconds, or approaches at up to 8 m/s from 3 to 30 m. After
    every step for
    a minute, never two are on conflicting paths, and everyone enters. At least five cases have three or more
    drivers.
- **Rule and change:** a step decides in two phases from the state at its start (`Snapshot::of`).
  - First, the vehicles the rules alone let enter now (`Snapshot::free`).
  - Then, at each junction, the one vehicle the standoff rule lets go (`Snapshot::winner`): the first to have
    stopped, of those the rules hold at their lines past the standoff time, then the lower identity.
  - The winner may go past those it waits for that the rules also hold, never past one they let go
    (`clear_to_enter`).
  - Its grant reserves its path until it is on it (`Snapshot::reserved`), and a reservation counts as occupancy.

## F2 (medium): lane cuts still change admission, stop memory and crossing clearance

- **Class:** A, the traffic walks the road by distance (slice 3's rule 1; round 1's F1). Settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests,** the reviewer's three cases:
  - `round2::f2_a_crossing_cut_inside_is_still_kept_clear`. On the unchanged code: "49 lanes: the driver stopped with
    its front 62.50 m along, on the crossing from 61.50".
  - `round2::f2_a_stop_is_not_lost_where_its_lane_is_cut`. On the unchanged code the line was passed at tick 809 on
    the plain lane and at tick 911 on the cut one: the stop was made again.
  - `round2::f2_an_entry_cut_short_still_sees_the_player_on_it`. On the unchanged code the cut entry let vehicle 0 in
    at tick 1067, which the uncut entry held back while the player's car stood 2.5 m into it.
  - The class walk: `the_traffic_with_the_player_does_not_depend_on_how_the_lanes_are_cut`.
    - The district is cut 1 m before every stop line, in the middle of every crossing, 1 m after every entry's start,
      and at 20 seeded places.
    - The player's car stands beyond a crossing, in an entry or before a stop line, in both networks.
    - Three seeds run three minutes each. The two networks give the same entries and leavings every tick, and the
      same places to 1 cm every half second.
- **Rule and change:** everything the drivers remember or measure belongs to the road, not to how it is cut.
  - A stop made and a wait are forgotten only when the junction path is entered (`Traffic::step`), not when a piece
    of lane ends.
  - A crossing's stretches on lanes joined end to end are one crossing (`plan`).
  - An arrival's room is read along the lanes joined end to end from the entry (`room_to_enter`).

## F3 (medium): the backward ownership probe disables controls on short terminal lanes

- **Class:** D, a line belongs to the lane it lies across, within the tolerance the network accepts (slice 3, round
  6, F4; round 1's F10). Settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:** in `crates/sim-core/src/street_tests.rs`:
  - `a_line_at_the_end_of_a_very_short_piece_is_still_judged`: the reviewer's case, the approach to the lights cut
    5 cm before its line. On the unchanged code, no fault (`[]`).
  - The class walk: `every_line_at_the_end_of_a_short_piece_is_still_judged`. Every signal and stop line of the
    district sits at the end of a piece of seeded length from 1 cm to 60 cm, and a crossing on red or without a stop
    is still the fault.
- **Rule and change:**
  - The probe twice `JOIN_M` behind a line counts for it on any lane of the run joined end to end around the line's
    lane (`RoadMap::run_around`, already in road-network), not only on the line's own lane (`street.rs`).
  - `road_network::transform::cut_across_with` takes the shortest piece as an argument. The walks can then make the
    pieces shorter than the 0.5 m `cut_across` keeps.

## F4 (medium): a vehicle exactly on a red line has no hard movement limit

- **Settled as a case:** the first case in this slice of a boundary of the hard limit. It is walked anyway, as the
  reviewer asked for exact-boundary states.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f4_a_front_exactly_on_a_red_line_stays`. On the unchanged code the driver moved onto the junction path
    on red (`Connector(34)`).
  - The walk: `a_front_exactly_on_a_line_it_must_stop_at_stays`. It places a front exactly on every signal line on
    red and every stop line with no stop made, at seeded speeds up to 3 m/s.
- **Change:** the hard limit holds with the front exactly on the line too (`d_line >= 0`, it was `> 0`; `plan`).

## F5 (medium): player priority uses centre distance where traffic uses front distance

- **Class:** B, the player's car is a road user like any other (round 1's F2, F3, F9). Settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f5_a_player_standing_at_its_line_is_passed_after_the_standoff_time`: the reviewer's placement, the front
    0.95 m before the line and the centre 3.2 m. On the unchanged code the minor road's driver waited for ever.
  - The class walk: `the_players_car_and_a_vehicle_in_its_place_are_given_way_to_alike`. It runs 120 seeded cases on
    the roads with priority at the junctions without lights.
    - The player's car has its front 0.2 to 40 m before the line, standing or at up to 12 m/s.
    - A minor road's driver, its stop made, waits for it exactly when it waits for a vehicle of the player's size
      (4.5 m by 1.9 m) in the same place, going any way the player's car could.
    - At least ten cases go each way.
- **Rule and change:** the player's distance to a junction is measured from its front, as a vehicle's is
  (`approach`: the corner farthest along the lane).

## F6 (medium): exit clearance ignores downstream mandatory stopping points

- **Class:** the room to leave a place a driver must not stop on, and what ends that room. Round 1's F9 touched the
  same room, but its defect was the player's car not being read there, a case of class B, settled and walked as
  such. This is the first case of the room's own rule, so it is settled as a case. Both places the claim names are
  kept as regression cases.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f6_no_entering_a_junction_whose_short_way_out_ends_at_red`: the reviewer's case, two signalled junctions
    20 m apart with 3.5 m of lane between them, the second on red. On the unchanged code the driver's decision held
    it nowhere before the first (room `None`): it would have entered.
  - `round2::f6_no_stopping_on_a_crossing_just_before_a_red_line`: the crossing in the claim, 1.25 m before a red
    line. On the code with the junction fix: "the driver stood on Lane(4) with its front 139.75 m along … the
    crossing from 136.50 to 140.50". It now waits before the crossing and goes on the green.
- **Rule and change:** a driver does not enter a junction or a crossing without room after it for its length and
  gap, read along its route.
  - That room ends at the first road user and at the first line where the driver may have to stop.
  - One function, `through`, says which lines those are: every line but a green light and a road with priority.
  - Both rooms read it: `room_after` for a junction, `free_beyond` for a crossing.
- **Its limit, written in `docs/architecture.md`:** a driver waits before such a place until it can go through the
  line beyond without stopping.
  - Where that never comes, it waits for ever: a stop or give-way line, or no sign, closer behind a junction or a
    crossing than a vehicle's length and gap; or lights whose greens never overlap.
  - The district has no such place: its junctions are 100 m and more apart, and its crossings 75 m and more from any
    junction.
  - The remedy, not built: the traffic's setup refuses a world with such a place. It needs the longest vehicle of the
    traffic's data, so it changes the setup's interface. No world in the project needs it yet.

## F7 (medium): traffic snapshot validation leaves dereferenced state unchecked

- **Settled as a case:** the first case in this slice of the restored traffic state being checked against what
  reads it. The test is a table of damages, wider than the reviewer's two.
- **Verdict:** confirmed and fixed.
- **Test:** `tests::a_snapshot_with_traffic_the_data_does_not_fit_is_refused` (`crates/sim-core/src/lib.rs`).
  - Six damages, each re-encoded with a correct checksum, must each be refused on restore: a parked vehicle's kind, a
    parked vehicle's colour, a vehicle's colour, an extra entry, an entry's lane, and a waiting arrival's kind.
  - On the unchanged code: "parked kind: accepted".
- **Change:** `Traffic::check` follows every index the step and the view follow, against the network, the traffic's
  data and the traffic map (`State::check` builds the map):
  - the vehicles' kinds, colours, routes, places, bodies, grants and ambers;
  - the parked cars' kinds, colours and colliders;
  - the entries, which must be the network's in its order, and the arrivals waiting at them.

## F8 (medium): traffic ignores the profile's amber policy

- **Class:** C, where the traffic and the fault engine judge the same thing, both call one function (round 1's F6,
  F8; slice 3, round 5, F1). Settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f8_the_profiles_amber_rule_is_the_traffics`: the reviewer's case under "proceed", 28 m from the line at
    10 m/s. On the unchanged code the driver decided to stop (`Some((2, false))`).
  - The class walk: `the_traffic_and_the_fault_engine_judge_amber_and_stops_alike` now runs its 80 seeded distances
    and speeds under both of the profile's amber rules.
- **Rule and change:** `street::amber_excused` holds the profile's rule, policy included: under "proceed", always;
  under "stop if able", only where it could no longer stop (`amber_needed_m`). The fault engine and the traffic both
  call it (`amber_now`).

## F9 (medium, test gap): the clear-junction oracle exempts every nearby queue

- **Class:** G, the clear-junction check is defined by the junction alone. Round 1 had its first case: my own check
  counted waits at red (the round-1 answers, under F3). Settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f9_the_oracle_sees_a_stall_with_a_queue_behind_it`: the reviewer's case, a follower queued 10 m behind a
    driver stuck at a clear junction. On the unchanged code: "a driver stuck 12 s at a clear junction passed the
    oracle".
  - The class walk: `the_clear_junction_check_is_defined_by_the_junction_alone`. It draws 200 seeded scenes, skipping
    those a junction cannot hold: a driver stuck at its line, with one road user near it. The check must catch it after 10 s exactly when its junction is
    clear. The road user is one of:
    - a follower queued behind it;
    - a vehicle on a path that does not conflict with its own;
    - a vehicle coming to a conflicting path from farther than 60 m, or from within 60 m;
    - a vehicle on a conflicting path;
    - a vehicle on the lane after its path, within 10 m of its start or farther on;
    - the player's car behind it, on a conflicting approach, or in the first 10 m after its path.
    The scenes are at the junctions without lights, and at the lights on green and on red.
  - **What the walk found:** the player's car still disabled the check anywhere within 60 m, including behind the
    stuck driver ("scene 7 … the check said None"). It now counts in the same places as any road user: on the
    junction, in the first 10 m after the path, or on lanes leading within 60 m to a path conflicting with it.
- **Rule and change:** a driver waiting at its line is stuck if, for more than 10 s, all of these hold:
  - its signal is green, or it has none;
  - nobody is on its path or on one conflicting with it;
  - nobody is coming to such a path within 60 m;
  - nobody is in the first 10 m after its path.
  Who queues behind it does not count. The 15-minute deadline for leaving is now reached: one long run, seed
  0x5EED_4001, lasts 16 minutes.

## F10 (medium, test gap): the geometry oracle still does not check the actual occupied collider footprint

- **Class:** F, the geometry checks see the footprint each vehicle occupies. Round 1's F14 was its first case,
  settled then as a case. This is its second, so it is settled as the class.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f10_a_collider_turned_about_its_centre_disagrees_with_its_vehicle`: the reviewer's case, a collider
    turned a quarter turn about its centre. On the unchanged code: "a collider a quarter turn off passed".
  - The class walk: `the_geometry_checks_see_the_footprint_each_vehicle_occupies`, in a seeded run of the district.
    - **Colliders:** seeded vehicles' colliders are moved, turned about their centres or raised, or declared wider or
      taller, by seeded amounts around the 1 mm line (0 to 4 mm). Each change is caught exactly when it is past
      1 mm.
    - **Bands:** every vehicle, widened by a seeded amount up to 1.6 m, has the band excess its corners measure
      plainly. That is each corner's distance from the centre lines of the lanes and paths it covers, less their
      half widths, on straight lanes and curved paths alike. The old curve allowance would fail this by its whole
      size.
- **Rule and change:**
  - `Traffic::band_excess` allows nothing for curves; the check fails at 1 cm out.
  - `Traffic::collider_mismatch` compares the physics' own cuboid and pose with the vehicle's box: the corners on
    the ground, the height and the size. The check fails at 1 mm.
- **What the strict band check found:** laid along the direction at its middle, a van entering a left turn stuck
  3.1 cm out of its band, where the path's first chord turns about 7.6°. A vehicle's box now lies along the line
  from its rear to its front, both on its route, as a car's body follows its axles (`centre_of`).

## F11 (low): IDM retains an undocumented desired-speed floor

- **Class:** rule 6, parameters are data. Round 1's F13 settled it as a class; the reviewer names this as a
  remaining member.
- **Verdict:** confirmed and fixed.
- **Tests:**
  - `round2::f11_no_floor_under_the_desired_speed`: the reviewer's case. On the unchanged code a driver "accelerated
    at 1.79712 m/s² at its desired speed of 0.1 m/s".
  - The class walk: `the_driver_model_is_its_formula_with_the_datas_numbers`. It draws 2,000 drivers from the
    data's ranges, at seeded speeds and desired speeds from 1 cm/s to 20 m/s, free or behind a leader at a seeded
    gap and speed. The acceleration is the model's formula with the data's numbers, to 1e-9.
- **Rule and change:**
  - The floor is gone: at its desired speed, a free driver does not accelerate.
  - The formula on the architecture page now shows the `max(0, …)` of s* that the code has always had (the form of
    Treiber and Kesting's book).
  - The one remaining guard is numerical: a gap under 1 cm counts as 1 cm, so that the division is defined.

## Left as it was

- **F6's limit** (above): on a world with a stop or give-way line closer behind a junction or crossing than a
  vehicle, drivers wait for ever before it. The district has none, and the setup check that would refuse such a world
  is not built.
- **The long run for hours** stays ignored by default (`traffic_keeps_its_rules_for_hours`).
- **The sim-core tests take about 95 s,** most of it the player class test.
- **Step 5 of the brief** (the game showing the traffic) and the rest of step 6 are not built. They are listed in
  `PROGRESS.md`.
