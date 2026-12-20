# Slice 3, review round 5: answers

Each finding was verified with a test written before the fix and run on the unchanged code. All five failed, so
all are confirmed; all are fixed. Following the coordinating session's notes, each fix is the rule of its class,
written in `docs/architecture.md` and walked by a test of its own (below the findings). One part of rule 1 is not
done: the drawing's dash rhythm (see "What is left"). The whole suite is green through the nix shell, clippy (with
the examples) and fmt are clean, and the nine Godot checks pass through `./run.sh`.

## F1 (medium): the amber decision is delayed by approach splits

- **Verdict:** confirmed and fixed.
- **Test:** `an_amber_begun_before_the_last_stretch_is_decided_then` in `crates/sim-core/src/street_tests.rs`, the
  reviewer's case in the district. When the amber comes at tick 1500, the front is 41 m before the outer northbound
  line at 46 km/h (stopping needs about 40 m). That is 1 m short of the 40 m stretch beside the left-turn lane. The
  car then goes faster, to 52 km/h, and passes the line before red. On the unchanged code: no fault. Now: one
  RedLight.
- **Change (rule 2):**
  - The amber is decided at the first tick the judge sees the group show it, from where the front was when that tick
    began. It covers every line of the group along the car's way: `RoadMap::stop_lines_ahead` walks the lanes and
    paths that follow on every branch, out to the stopping distance.
  - A line further on, or not on the car's way at all, is one the car could stop at.
  - The memory is per group and per line across the approach (`crates/sim-core/src/street.rs`).

## F2 (medium): choosing a fault during a pending replay load seeks in the wrong recording

- **Verdict:** confirmed and fixed.
- **Test:** `a_fault_chosen_while_another_replay_loads_is_refused` in `crates/sim-server/tests/replay.rs`.
  - The fault list is read in epoch 0. Then the player asks for another drive's replay, and a row is chosen before
    the replay's answer is read.
  - On the unchanged code the host played the other drive from the first one's tick (a state came back).
  - Now the row is declined. The test now sends the epoch its list was read in (0), which the unchanged protocol
    could not carry.
  - Also the named sequence `review_s3_5_f2_a_row_chosen_while_a_replay_loads_is_refused` in
    `crates/sim-server/tests/timeline.rs`, through the client's timeline: refused, and the replay asked for plays.
- **Change (rule 5):**
  - `Control::PlayFrom` carries the epoch the tick was read in (protocol version 6). The host declines it in any
    other epoch and changes nothing.
  - The bridge's `play_from(tick, epoch)`; `game/main.gd` sends the list's epoch (`_list_epoch`).

## F3 (medium): a subdivided centre line changes lane-end matching

- **Verdict:** confirmed and fixed.
- **Test:** `a_lane_given_by_more_points_matches_the_same_beyond_its_ends` in `crates/road-network/src/tests.rs`,
  the reviewer's lone 60 m lane given by 2 points and by 61.
  - On the unchanged code, `[0, 0.5]` matched the 61-point lane (offset 1.5 at s = 1).
  - Now `locate_lane` and `locate_on` give nothing beyond either end, for both.
- **Change (rule 1):** `crates/road-network/src/locate.rs` projects a point on a whole centre line. Whether the
  point lies before the start or after the end is decided for the line the lanes joined end to end make
  (`not_its_own`), not per segment.

## F4 (medium): signal groups from another junction bypass conflict checks

- **Verdict:** confirmed and fixed.
- **Test:** `a_path_controlled_by_another_junctions_group_is_refused` in `crates/road-network/src/tests.rs`, the
  reviewer's case. Conflicting paths at junction 0 are under groups 0 and 1, with group 1 belonging to junction 1.
  Each group is green over [0, 60) of a 300-tick cycle. On the unchanged code it was accepted; now it is refused.
- **Change (rule 3):** `Network::check` refuses a path whose signal group is not its junction's. With it come the
  other ownership checks (`check_owners`).

## F5 (medium): parking declaration order can put pavement across bays

- **Verdict:** confirmed and fixed.
- **Test:** `parking_ranges_in_either_order_leave_their_bays_clear_of_pavement` in
  `crates/district-gen/src/tests.rs`. South street's left parking is listed as 80 to 110 m, then 20 to 50 m. On the
  unchanged generator, `[-120, -204.5]` was both pavement and carriageway; now it is not.
- **Change (rules 4 and 1 of the generator):** `crates/district-gen/src/extras.rs` sets the pavement back over the
  bays in order along the street, and refuses overlapping parking on one side. The description is put in one order
  before anything is generated (`canonical`).

## The five classes

1. **Rule 1: the network's answers never depend on how its lines are cut.**
   - The rule:
     - whole-line projection, with start and end decided for the line the lanes joined end to end make;
     - `RoadMap::run_around` and `locate_along` walk the lanes by distance (12 m each way for the car's corners);
     - the solid-line crossings and the junction passage use them; nothing looks one stretch ahead or behind;
     - route progress is counted in junctions, and the finish is the distance to the end along the route;
     - the route's line on the map moves over by distance along the lanes joined end to end.
   - The tests:
     - `the_networks_answers_do_not_depend_on_how_its_lines_are_cut` (district-gen), on the district and two small
       networks. Each is given with a point every metre, cut across the road at 24 seeded places (pieces down to
       1 m), and both (`road_network::transform`). At about 2,000 seeded points per network (near lane ends,
       junction mouths, kerbs, anywhere), the test compares:
       - the place on a lane and the offset, within 1 mm;
       - the carriageway, the limit, the kind and the line beside;
       - the stop lines ahead, within 1 mm.
     - `every_district_drive_is_judged_the_same_however_the_lines_are_cut` (sim-server): every recorded district
       drive, driven again on the district with a point every metre, and cut at 60 seeded places too. It gives the
       same faults at the same ticks and places, and the same attempt.
2. **Rule 2: verdicts at a line belong to the line across the approach and its group.**
   - The query `RoadMap::stop_lines_ahead` covers every branch out to a stated horizon; beyond it nothing is listed.
   - The amber reads it with the horizon at the stopping distance, so a line beyond it is one the car could stop at.
   - Test: `an_amber_is_judged_by_where_and_how_fast_the_car_was_when_it_came_however_the_road_is_cut` (sim-core).
     There are 160 seeded drives: the amber at 5 to 150 m and 10 to 60 km/h, keeping the lane or moving over, on the
     road as generated or cut. The verdict is worked out by the test from the profile's reaction time and braking;
     cases within 0.5 m of the boundary are left out.
   - **Where the rule as written does not hold:** the stop does not read the walk. It is found by the half-open span
     within the 3 m stop zone, as passing is (round 3, F1). A walk from the lane under the front can name the lane
     beside at the boundary between two lanes of different groups, and the stop and the crossing would then name
     different lines. The stop is still kept per line across the approach. The span uses no lane length, so it does
     not depend on the cut.
3. **Rule 3: a pack is refused unless every reference points to something of its own.**
   - `Network::check_owners`: successors and predecessors, the paths' ends, path and stop-line groups, plan greens,
     crossing lanes, sign and bay lanes (within 12 m), route steps.
   - Test: `every_reference_out_of_range_or_not_its_own_is_refused_by_name` (road-network). It makes 27
     corruptions, out of range and not its own per kind; heads have no owner to name, so out of range only. Each
     refusal must name what holds the reference.
4. **Rule 4: generator output is independent of description order.**
   - `canonical`: two streets or routes of one name, two junctions or crossings at one place, and overlapping parking
     are refused. A route's turns keep their order (it carries meaning).
   - Test: `the_network_does_not_depend_on_the_order_of_its_description` (district-gen). Twelve seeded shuffles of
     every list, and of each junction's minor streets, give the same pack byte for byte, with three routes in play.
   - The district's own streets were not in name order, so its lane ids and fingerprint changed. Its eleven recorded
     drives are inputs and still raise exactly their faults, so none had to be recorded again.
5. **Rule 5: a fault-list row belongs to one recording** (see F2). The seeded ordering test
   (`every_ordering_keeps_the_timeline_rule`) gains "choose a row" in its alphabet and checks that the host refuses a
   row of a list read in an older epoch. It now walks 160 sequences, not 96, so that it still meets 20 finishes with
   the longer alphabet: 153 rows chosen, 91 of them from an older list, each refused.

## What is left

- **Rule 1, the dash pattern:** not done. The drawing keeps the rhythm of broken lines along one lane however finely
  it is given (round 4, F6), but restarts it at each lane's end; where two lanes share a line, the lower id draws
  it. A lane cut into stretches is therefore painted with another rhythm. What it needs:
  - the bridge gives each lane's distance along the lanes joined end to end;
  - `game/streets.gd` takes the phase from that distance, and chooses the drawing lane by its direction, not its id;
  - the `street_drawing.tscn` check gains a cut street.
  The simulation's answers do not depend on the cut; the picture does. Listed under "Known issues" in
  `PROGRESS.md`.
- **Lane matching ties:** a point exactly as near two different lanes goes to the lower id, and ids change with
  cuts. These points have no area, so the seeded test does not meet them; a tie broken by geometry would remove it.
