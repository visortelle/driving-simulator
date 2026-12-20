# Plan: T-2183, a lane change needs the indicator and the mirror look (plan 3)

Author: claude, 2026-12-08. Every fact below with a file and line comes from a read in this session. Plan 3 is plan 2
(`T-2183-plan-2.md` beside this file) with the changes that round 2 of the review asked for
(project/reviews/T-2183/plan-2.answer.json). The changes are listed first, and the plan follows in full with them
applied.

## What changed since plan 2, point by point

- **Disagreement, the first observation of the middle.** A new straddle no longer starts `Unseen` by default.
  - When a straddle is created (street.rs:379-391) while the middle is on a lane, one
    `locate_along(lane, middle, RUN_REACH_M)` places the middle against the new crossing's line at once, with the
    same test as in the update loop.
  - With the middle on a lane, the corners are measured along that lane's run only (street.rs:295-316). So the new
    straddle's lane is in the middle's own run, and the middle starts `Near`. A middle located across at creation
    starts `Crossed` and is never judged; that is a guard, and I know no case that reaches it.
  - With the middle on a junction path or off any path (street.rs:300-307), it starts `Unseen`.
  - So a car that starts astride with its middle on the near side, and crosses on the very next tick, is judged on
    that tick by the update loop. Plan 2's claim that at least 0.7 m always remains is withdrawn.
- **A further change, from my own reading of the bend test while answering the point above.** The middle's state is
  now kept only while the middle is on a lane.
  - Each tick, the state moves only when the road's location of the middle (`centre`, street.rs:299-300) is on a lane
    and its location along the crossing's lanes is found.
  - Otherwise a state other than `Crossed` goes back to `Unseen`, so a judged crossing needs the middle seen on the
    near side and then across, both on the street, with no tick in a junction between.
  - Why: in `round_a_bend_into_the_lane_beside_is_no_turn` (street_tests.rs:837-859), the car leaves A's inner lane
    at x 1.625 toward x 3.0 while its middle is still on A. Its right corners can reach the line at x 3.25 there,
    which creates a straddle on A's line, `Near`.
  - The middle then passes through the bend and comes out in B's outer lane. Under plan 2, any later location of
    the middle across that line would have been judged, which would make a lane change of a bend that review F4 says
    is following the road.
  - The state returns to `Unseen` in the bend, so the crossing is never judged; a crossing that begins and ends on a
    street is judged as before.
  - `run_around` joins lanes by their plain links only (road-network locate.rs:257-271), so a run never passes through
    a junction. This rule does not depend on what `locate_along` returns past a run's end.
- **A further change, also my own: a margin at the line.** `across` is now the middle more than the touch margin
  (`tolerances.touch_margin_m`, 0.02 m in default.toml:29, used at street.rs:379) past the line, not merely past it.
  - Without it, a car whose middle runs along the line could be judged by rounding alone, as it passes from one
    stretch to the next.
  - `astride_a_line_through_several_stretches_the_solid_one_is_seen` (street_tests.rs:816-825) drives exactly so, at
    x 3.25 over three stretches, and asserts its faults exactly.
  - A middle 1 cm short of the line at creation, as in round 2's example, starts `Near` and is judged once it is
    2 cm past. The faults are dated at that tick, at most a few centimetres of sideways movement after the line.
- **The recorded drives that move sideways,** read for this round (record_district.rs:445-536):
  - solid-line drifts 1 m left over the centre line, toward the lanes going the other way, and its middle stays in
    its lane;
  - wrong-way moves into the lane going the other way;
  - kerb goes over the kerb, which is no line between lanes.
  So of the drives `record_district.rs` writes, the tour is the only one that crosses between lanes going the same
  way. Every other drive, those its turns write and those written another way, is checked by the scenario test, which
  holds each drive to its faults (scenarios.rs:54), and by the baseline compare.
- **The tests for it, in the same class as the junction exemption:**
  - a middle located on the near side at the straddle's creation that crosses on the next tick, to the left and to
    the right;
  - a start already astride, with the middle just short of the line, crossing on the second tick;
  - a snapshot taken on the creation tick and restored, continuing to the same judgement;
  - coming out of the bend astride, which raises no lane-change fault;
  - a car whose outline reaches a line just before a junction and whose middle comes out of the junction across it,
    which raises none, and one whose middle comes out on the near side and crosses on the street after, which is
    judged.
- **Red first, made exact.** The tests that expect a new fault must fail before the judgement exists: the side and the
  pair, the boundaries, weaving, the first-tick crossing, the cut road and the snapshot. That failure is kept as
  evidence. The clean and the excluded cases pass before and after: both indicator and look, the other way, backing,
  the bend, and the hazard case's signal. They are no evidence of the change, and are said to be so.
- **Review risk, the tour's path.** Splitting `Builder::along` would move the path's sample points, so the tour's
  path is not touched.
  - The lane change's two actions are placed with `act(back, ...)` (record_district.rs:305-315), which walks back
    over the points already made. They go 30 m and 5 m back from the move's start (the end of
    `b.along(room - 40.0, 0.0)`, record_district.rs:680-681).
  - `back` is at most that `along`'s length less one metre, so both stay within it. The actions then stay in path
    order, which the recorder's cursor needs: it stops at the first action not yet reached
    (record_district.rs:1081-1093).
  - The cancel goes at the end of `change_lane` with `act(0.0, ...)`. The turn's press only changes from `Press` to
    `Indicate`, at the same point.
  - The baseline compare must then show both route drives with the same path and faults, the traffic drive on the
    same seed. A changed path or seed is investigated and fixed, never accepted because the drive is clean.
- **Review risk, the cost's wording.** The update loop adds no traversal of the network per tick. Creating a straddle
  adds one `locate_along`, once per crossing. A fault's push may allocate, as every fault's does today. The existing
  `covers` calls are what they are, and the plan no longer says the whole path is free of allocation or bounded to a
  few straddles.
- **Review risk, presses in one decision.**
  - All the `Indicate` actions due in one call of `decide` fold into the last one.
  - The recorder refuses, with a panic naming the drive's point, a decision that has both a raw indicator press
    (`Press` holding `INDICATE_LEFT` or `INDICATE_RIGHT`) and an `Indicate`. The tour uses `Indicate` only, and the
    other drives use `Press` only.
  - The fold and the resolution are a small pure function from the side shown and the side wanted to the press. A
    press of a side shows it, or switches it off when that side is shown (controls.rs:84-98). So off is the shown
    side's press, a side is that side's press, and the side already shown is no press. The recordings exercise it:
    the tour, and the three new drives with `Indicate(Off)`.
  - The example has no test target that `cargo test` runs. A unit test there would not run, so none is written, and
    the handoff says so.
- **Review risk, the shared files.** snapshot.rs's version, the preset's version and texts.csv's rows are read again
  right before the first edit and before the final checks.

## What exists (as in plan 1, with the corrections of plan 2)

- **Straddles** (street.rs:55-57, 69-74): one per line between lanes, or between a lane and a median, that the outline
  is across. Each holds the lane the crossing began from and the side.
  - A straddle is created at the touch margin of 0.02 m (street.rs:379-391) and released once every corner is
    0.10 m clear (street.rs:374-378).
  - Every tick, the began-from lane is updated to the lane of its run nearest the middle, with
    `map.locate_along(straddle.lane, middle, RUN_REACH_M)` (street.rs:366-373). Today that location's `on` is used and
    the rest dropped. Its `offset` is negative to the left (street.rs:331-335).
- **The turn's `Entry`** stores `signalled: [bool; 2]` and `observed: [bool; 2]` when the middle leaves its lane
  (street.rs:95-103, 448-466).
- **The checks:** `observed` (judge.rs:65) and `signalled` (judge.rs:75). Faults pushed to `raised` get the current
  tick and the centre (judge.rs:598-601).
- **Kinds, preset, texts and protocol:** as in plan 1 (rules.rs:14-40, 43, 72-100, 158-163, 166-194, 243-255;
  default.toml:20, 36-40, 53, 55; texts.csv:55-60; texts.rs:79-84; convert.rs:309, 345).
- **The recorder** applies presses once per decision (record_district.rs:884-900), and actions are folded in `decide`
  (record_district.rs:1081-1093). `Indicator` is public (lib.rs:31).
- **The snapshot:** format 7 (snapshot.rs:9-16).

## What is built

1. **Two kinds:** `ObservationLaneChange` after `ObservationTurning`, and `SignalLaneChange` after `SignalTurning`.
   Their keys are `observation_lane_change` and `signal_lane_change`. `ALL` grows to 27, with a `Scores` field and a
   `score` arm for each. Round 1 rightly noted that reversing has no pair. The pair follows moving off and turning,
   the manoeuvres that need both.
2. **The preset, version 6.**
   - `[observation]` gets `changing_lane_left = [["left_mirror"]]` and `changing_lane_right = [["right_mirror"]]`.
   - `[faults]` gets two rows, yellow and one point each.
   - The provenance and the version history get their lines.
   - `Observation` gets the two fields, and `check` gets the two groups.
3. **The straddle's memory.** `Straddle` gets three new fields.
   - `signalled: [bool; 2]` and `observed: [bool; 2]`: the indicator and a lane change's looks for each side of the
     car, the driver's left first. They are set as the straddle is created, with `signalled(moment, side, rules)` and
     `observed(moment, changing_lane_<side>, rules)`.
   - `middle: Middle`, an enum of three states: `Unseen`, `Near` and `Crossed`.
     - When the straddle is created with the middle on a lane, one `locate_along` places the middle against its
       line.
       - On the near side, which is every case I know, the straddle starts `Near`.
       - Across, it starts `Crossed` and is never judged, as a guard.
       - With the middle on a junction path or off any path, or not found along the run, it starts `Unseen`.
     - In the update loop at street.rs:366-373, the middle's location along the crossing's lanes gives `across`:
       the offset is past half that lane's width and the touch margin on the straddle's side.
     - The state moves only while the road's location of the middle (`centre`) is on a lane and that location along
       the run is found. Otherwise a state other than `Crossed` goes back to `Unseen`.
     - `Unseen` and not across becomes `Near`. `Unseen` and across becomes `Crossed`, without a judgement: the
       middle was not seen on the near side on the street, as on coming out of a junction astride.
     - `Near` and across becomes `Crossed`, and that crossing is judged. `Crossed` stays `Crossed` until the straddle
       is released.
4. **The judgement**, at `Near` to `Crossed`, inside that loop. It is a lane change when all three hold:
   - the line has `Beyond::Lane { same_direction: true }` on the straddle's side of its lane;
   - `moment.speed > 0`;
   - the car's rear-to-front has a positive dot product with the location's direction.

   Then the side's index is 0 if `straddle.left`, else 1. The judgement pushes `ObservationLaneChange` if
   `!observed[i]`, then `SignalLaneChange` if `!signalled[i]`, both to `raised`. So the faults carry the tick of the
   crossing and the car's centre then.
   - Not a lane change: a lane going the other way, a median, backing over the line, driving against the lanes, and
     a crossing whose middle was not seen on the near side and then across, both on the street, as one made in a
     junction.
   - One judgement per crossing. A middle that goes back and forth over the line while the outline stays across it is
     judged once. A new crossing begins after the release.
5. **Snapshot format 8**, for the straddle's new fields, with its line in snapshot.rs's comment.
   `StreetJudge::check` needs nothing for bools and an enum.
6. **The texts:** four rows after texts.csv:60, as in plan 1.
7. **The recorder.**
   - **A new action, `Action::Indicate(Indicator)`.** The last one due in a decision is compared with
     `sim.controls().indicator`, and at most one press is made. To turn the indicator off, it presses the side shown;
     to show a side, it presses that side.
   - **The tour's lane change.** The path is unchanged: the `along` before the move stays one call.
     - The indicator toward the lane beside goes 30 m back from the move's start with `act(back, ...)`, and never
       further back than that `along`'s length less one metre.
     - The mirror on that side goes 5 m back.
     - After the move, `act(0.0, Indicate(Off))` turns the indicator off, unless the next turn is to that side.
     - The turn's own press becomes `Indicate`, at the same point.
     - `route-clean` and `route-traffic-clean` are recorded again. They must keep their path, and the traffic drive
       its seed.
   - **Three new drives,** made by one loop: `lane-change-clean`, `lane-change-no-indicator` and
     `lane-change-no-mirror`.
     - Each starts from `starts/main-road-215-outer.toml` at 40 km/h.
     - The driver indicates left at z -230 and looks in the left mirror at -255.
     - From -260 it moves into the inner lane over 30 m, across the broken line.
     - Then the indicator goes off, and the car drives on to -320 and stops.
     - The expected faults are none, `signal_lane_change` and `observation_lane_change`.
   - The doc comments of `route_plan` and of the two route drives' `about` say the tour signals and looks before its
     lane change too.
8. **The module comment.** street.rs's comment gets the lane change's bullet. The straddle's doc says what the new
   fields mean.

## Tests and evidence

- **Red first.** Each new street test that expects a new fault fails before the judgement exists: the kinds and the
  preset are in place and street.rs is unchanged. The clean and excluded cases pass before and after, and are not
  counted as evidence. The red output is kept under
  `.git/claude-handover-2026-12-06/sim-extra/T-2183/`.
- **New tests in `street_tests.rs`:**
  1. The side and the pair, to the left (outer into inner) and to the right (inner into outer), on the main road
     between z -230 and -300, in six versions each:
     - both, which raises nothing;
     - no indicator;
     - no look;
     - neither;
     - the other side's indicator;
     - the other side's mirror.

     Each fault is dated at the first tick the middle is more than the touch margin past the line: its x within one
     tick's sideways move of 3.23 (to the left) or 3.27 (to the right).
  2. The first observation: a middle on the near side when the straddle is created, crossing on the next tick (to the
     left and to the right), and a start already astride with the middle just short of the line, crossing on the
     second tick. Each is judged once.
  3. The boundaries, measured at the tick the straddle is created, which the test controls by the tick that brings a
     corner within the margin:
     - an indicator shown 60 ticks is enough, and 59 is not;
     - a look 180 ticks back counts, and 181 does not;
     - the hazard lights on with the indicator count as no signal.
  4. The moment of the check: a look and the indicator taken after the outline has reached the line, before the
     middle crosses, do not count. An indicator switched off between the start and the crossing does not undo a
     signal that was in place at the start.
  5. Weaving: the middle goes back and forth three times with the outline across the line throughout, which is one
     judgement. Clear by 10 cm, then over again, is a second.
  6. Orientation: the car driving forwards facing south in the northbound lanes, from one into the other, raises no
     lane-change fault (`wrong_way` may come). Backing over the line into the lane beside raises none either.
  7. Into the lane going the other way (South street, as in `district-wrong-way`): none.
  8. Junctions: `round_a_bend_into_the_lane_beside_is_no_turn` also asserts no lane-change fault. A car whose outline
     reaches a line just before a junction, and whose middle comes out of the junction across it, raises none. One
     whose middle comes out on the near side and crosses on the street after is judged.
  9. Along the line: `astride_a_line_through_several_stretches_the_solid_one_is_seen` keeps its exact faults, and a
     middle held 1 cm either side of the line for 2 s raises nothing.
  10. Where the road is cut: on the three-stretch map, the middle crossing as it passes a stretch's end is one
     judgement.
  11. A snapshot of the judge's memory round-trips at three points: on the creation tick, with a straddle `Near`, and
     with one `Crossed`. The first two are judged once after restoring, and the third never again.
- **Existing tests that move into the lane beside without signalling:**
  - `reaching_the_solid_centre_line_...` (street_tests.rs:276) and `a_stop_counts_for_the_whole_stop_line_...`
    (street_tests.rs:907) get the indicator and the mirror;
  - `moving_into_the_lane_beside_under_the_same_amber_...` (street_tests.rs:891) lists its lane change's faults;
  - any other test is named in the handoff.
- **rules.rs:** a preset without `changing_lane_left` is refused. texts.rs covers the texts.
- **scenarios.rs:**
  - the isolated list (scenarios.rs:107) gets `signal_lane_change` and `observation_lane_change`;
  - all 34 drives run through sim-headless;
  - the replay test reaches each new fault from 3 s before it.
- **The baseline:** capture and compare before and after, as above.
- **The recorded drives' indicator.** The CSV of `lane-change-clean` shows the steering's peak and the indicator at
  the straddle's tick. The drive being clean shows the signal was in place.
- **The suites:**
  - the sim-core and sim-server test suites, clippy `-D warnings` and fmt;
  - the game's district check, once, headless;
  - `track check` and the docs lint.

## Documentation

- **`docs/driving-simulator/sim-rules/faults.md`:**
  - 27 kinds and `default v6`;
  - two rows in "On the streets";
  - the clean drives' paragraph, now ten, of which two do not finish;
  - T-2183 in `tasks`.
- **`docs/driving-simulator/sim-rules/README.md`:**
  - a behaviour rule under "On the streets", marked T-2183;
  - a paragraph in "How it works", "On the streets";
  - the preset's groups;
  - What exists: 27 kinds, version 6, and 34 drives, 24 with faults and 10 clean;
  - the known gap at line 282 removed, its limits moved into "Limits":
    - a look or an indicator after the outline reaches the line does not count;
    - a move into a lane going the other way, as when overtaking, is not judged for the indicator or the look;
    - neither is a lane change inside a junction;
    - a middle that stays within the touch margin past the line is no crossing.
- **`docs/driving-simulator/sim-core/README.md`:** at :89, 34 drives; at :136, format 8; at :200-204, 19 of the 34
  drives scripted, with `record_district.rs` writing 16 of the 17 district drives.
- `track docs touch T-2183 tech` for the three pages, then the docs lint.

## Performance, authorization, boundaries

- **Performance.** The street engine already walks, every tick and for every straddle, one `locate_along` over the
  straddle's run (street.rs:366-373). It also walks one `run_around` per corner per straddle, in `covers`.
  - T-2183 adds, per straddle per tick, one float comparison and a match on a three-state enum, reading the location
    that walk already returns. No traversal of the network is added to any tick.
  - On the tick a straddle is created, once per crossing, it adds one `locate_along` over the new straddle's run when
    the middle is on a lane. It also adds two `signalled` calls, each a comparison, and two `observed` calls, each a
    scan of the side's groups of looks, one look in the preset.
  - On the tick of a crossing, it adds one match on the line's side, a dot product, and at most two fault pushes,
    which may allocate as every fault's push does.
  - The snapshot grows by five bytes per straddle in postcard: four bools and the enum's tag.
- **Authorization.** None is needed. This is a local, single-player simulation, and the faults stay in the attempt,
  the snapshot and the replay.
- **Boundaries.**
  - `street.rs` owns the judgement, and consumes what it already consumes: the location along a run and the lanes'
    sides from the road network, and `observed` and `signalled` from judge.rs (street.rs:29).
  - `rules.rs` owns the kinds and the preset's shape, texts.csv the words, and `record_district.rs` the drives.
  - No module gains a dependency, and nothing points up.

## Order, coordination and risks

- **Order:**
  1. the T-2100 game checks, done at 02:06Z;
  2. `cargo build`, then the baseline capture and compare, before any edit;
  3. the kinds, the preset and the texts;
  4. the red tests;
  5. the judgement;
  6. the existing tests;
  7. the recorder, then the recording;
  8. the scenario test and the baseline compare;
  9. the documentation;
  10. the checks;
  11. the external review;
  12. the handoff.
- **Coordination.** texts.csv and snapshot.rs are rechecked right before the edit. T-2203 is told that the format
  becomes 8. The recorder, scenarios.rs and `data/scenarios/` are mine, as the coordinator's list says.
- **Risks.**
  - **The tour may have less than about 45 m of stretch before its move** (`room`, record_district.rs:680).
    - At 40 km/h the outline reaches the line some 5 to 7 m into the 30 m move, so the indicator needs about 6 m of
      the `along` before it to show for 1 s by then.
    - If that `along` is too short, the indicator goes back over the points before it, but never behind an action
      already on the path, so the order holds.
    - The path itself never moves. If the signal still cannot show for 1 s, the build stops and I report it, rather
      than shift the manoeuvre.
  - **The tour in traffic.** `route-traffic-clean` must stay clean on its recorded seed. A different seed is not
    accepted because a recording is clean; a new fault there is investigated as a finding.
  - **The judgement is placed inside the straddles' update loop**, which runs before the straddles are created in
    the same tick. The creation's own placing of the middle covers the gap: a straddle created `Near` is judged at
    the first update after, whatever the middle's distance from the line.
