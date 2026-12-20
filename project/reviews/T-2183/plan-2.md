# Plan: T-2183, a lane change needs the indicator and the mirror look (plan 2)

Author: claude, 2026-12-08. Every fact below with a file and line comes from a read in this session. Plan 1 is
`T-2183-plan-1.md` beside this file. Round 1 of the review (project/reviews/T-2183/plan-1.answer.json) asked for a
revision.

## What changed since plan 1, point by point

- **Disagreement 1, the side in the car's frame.** A lane change is now judged only while the car moves forwards
  (`moment.speed > 0`, along its own axis, judge.rs:47) **and faces along the lanes**: the dot product of its
  rear-to-front with the lane's direction at the middle is positive. On the network, left and right are relative to
  the lane's travel direction (road-network lib.rs:11). With the car facing along the lane, the line's side is the
  driver's side.
  - A car driving forwards while facing against the lanes is driving the wrong way, which `wrong_way` judges. It gets
    no lane-change judgement, so the wrong side can never be checked.
  - The indicator and the looks are stored for both sides of the car, the driver's left first, as the turn's `Entry`
    does (street.rs:95-103). So the stored values never depend on the lanes' frame.
  - Tests cover both orientations.
- **Disagreement 2, the baseline.** Before the first edit, `baseline.py capture` runs on the tree as it stands, and
  `added-T-2202/added.py compare` runs on that capture. That shows the tree matches the two tables now, so a later
  difference is T-2183's. After the build, a second capture and compare follow.
  - The 31 drives must keep their path and faults, the two route drives recorded again among them. The indicator's
    presses add entries that hold the same controls, so the path cannot change.
  - The three new drives appear as "in neither table (a new drive)", which is expected and named in the handoff.
  - Any other difference is investigated, never replaced.
- **Disagreement 3, the cost.** The crossing is now read from the location that the straddle's lane update already
  computes every tick (street.rs:366-373). So no `run_around` walk, allocation or membership scan is added; the cost
  section below is rewritten.
- **A second change, which my own reading found and the review's risk 1 points at: the moment of the check.** Plan 1
  read the indicator and the looks at the tick the middle crosses. The column's cancel arms past 5 degrees of road
  wheel and cancels below 2 (controls.rs:130-145). A sharp lane change, as keyboard steering makes, can arm it on the
  way out and cancel it on the way back, before the middle crosses. The driver would then be faulted for an indicator
  that was given.
  - Plan 2 reads both **when the outline first comes within the touch margin of the line**, that is, when the
    straddle is created (street.rs:379-391). That is the moment the lane change begins, as moving off and turning are
    judged "as things were when the movement began" (rules page, rules 10, 11 and 19).
  - The faults are still raised, and dated, where the middle crosses, as the acceptance asks.
  - A look taken after the outline has reached the line does not count. That is a stated limit.
- **The tie at the shared edge.** It is no longer an issue: the crossing is a strict comparison of the middle's offset
  with half the lane's width, latched once per crossing. Round 1 corrected my lower-id claim: the real rule is
  geometric (locate.rs:384-386), and the comment at locate.rs:200-201 is stale. That comment is road-network's and
  not mine to change, so I report it in the handoff.
- **Coming out of a junction astride.** The case is the existing review F4 of slice 3, round 3: "round a bend into
  the lane beside is no turn" (street_tests.rs:837).
  - A straddle can begin while the middle is in a junction. The lanes under the corners are then the junction path's
    lanes (street.rs:300-307).
  - The middle is first located along those lanes as it comes out, possibly already across the line.
  - So a crossing counts only if the middle was first seen on the line's near side. The `Middle` state below holds
    that.
- **The rest of the review's "missing" list:**
  - the isolated-fault list at scenarios.rs:107 gets both new keys;
  - the preset's provenance (default.toml:9-13) and its version history (default.toml:15-19) get version 6;
  - docs/driving-simulator/sim-core/README.md:89, :136 and :200-204 get the drive count, the format version and the
    count of scripted drives;
  - the tests at the boundaries: 59 or 60 ticks of indicator, a look 180 or 181 ticks back, the hazard lights, and a
    snapshot before and after the latch;
  - `links.code` and `links.tests` on the task;
  - `track check` and the docs lint in the finishing steps.
- **Review risk 2, `Indicate` actions in one decision.** All the `Indicate` actions due in one call of `decide` are
  folded into one target, the last one. That target is compared with the side `sim.controls()` reports, and at most
  one press results. Presses are a set of bits applied once per decision, so two opposite presses in one decision
  could not be expressed anyway.
- **Review risk 3, the shared checkout.** I check snapshot.rs's version and texts.csv's rows again right before the
  edit and before the final checks.

## What exists (as in plan 1, with the corrections above)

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
     - A straddle starts `Unseen`.
     - In the update loop at street.rs:366-373, the middle's location along the crossing's lanes gives `across`:
       the offset is past half that lane's width on the straddle's side.
     - `Unseen` and not across becomes `Near`. `Unseen` and across becomes `Crossed`, without a judgement: the
       crossing began where the middle could not be placed, as on coming out of a junction astride.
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
     a crossing begun out of a junction.
   - One judgement per crossing. A middle that goes back and forth over the line while the outline stays across it is
     judged once. A new crossing begins after the release.
5. **Snapshot format 8**, for the straddle's new fields, with its line in snapshot.rs's comment.
   `StreetJudge::check` needs nothing for bools and an enum.
6. **The texts:** four rows after texts.csv:60, as in plan 1.
7. **The recorder.**
   - **A new action, `Action::Indicate(Indicator)`.** The last one due in a decision is compared with
     `sim.controls().indicator`, and at most one press is made. To turn the indicator off, it presses the side shown;
     to show a side, it presses that side.
   - **The tour's lane change.** It indicates toward the lane beside 30 m before the move, or where the stretch
     begins if that is closer. It looks in the mirror on that side 5 m before the move. After the move it turns the
     indicator off, unless the next turn is to that side. The turn's own press becomes `Indicate`. `route-clean` and
     `route-traffic-clean` are recorded again.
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

- **Red first.** Each new street test fails before the judgement exists: the kinds and the preset are in place and
  street.rs is unchanged. The red output is kept under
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

     Each fault is dated at the first tick the middle's offset passes the line: its x within one tick's sideways move
     of 3.25.
  2. The boundaries, measured at the tick the straddle is created, which the test controls by the tick that brings a
     corner within the margin:
     - an indicator shown 60 ticks is enough, and 59 is not;
     - a look 180 ticks back counts, and 181 does not;
     - the hazard lights on with the indicator count as no signal.
  3. The moment of the check: a look and the indicator taken after the outline has reached the line, before the
     middle crosses, do not count. An indicator switched off between the start and the crossing does not undo a
     signal that was in place at the start.
  4. Weaving: the middle goes back and forth three times with the outline across the line throughout, which is one
     judgement. Clear by 10 cm, then over again, is a second.
  5. Orientation: the car driving forwards facing south in the northbound lanes, from one into the other, raises no
     lane-change fault (`wrong_way` may come). Backing over the line into the lane beside raises none either.
  6. Into the lane going the other way (South street, as in `district-wrong-way`): none.
  7. Out of a bend astride into the lane beside: `round_a_bend_into_the_lane_beside_is_no_turn` also asserts no
     lane-change fault.
  8. Where the road is cut: on the three-stretch map, the middle crossing as it passes a stretch's end is one
     judgement.
  9. A snapshot of the judge's memory round-trips with a straddle `Near` and with one `Crossed`. The first is judged
     once after restoring, and the second never again.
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
    - neither is a lane change inside a junction.
- **`docs/driving-simulator/sim-core/README.md`:** at :89, 34 drives; at :136, format 8; at :200-204, 19 of the 34
  drives scripted, with `record_district.rs` writing 16 of the 17 district drives.
- `track docs touch T-2183 tech` for the three pages, then the docs lint.

## Performance, authorization, boundaries

- **Performance.** The street engine already walks, every tick and for every straddle, one `locate_along` over the
  straddle's run (street.rs:366-373). It also walks one `run_around` per corner per straddle, in `covers`.
  - T-2183 adds, per straddle per tick, one float comparison and a match on a three-state enum, reading the location
    that walk already returns.
  - On the tick a straddle is created, it adds two `signalled` calls, each a comparison, and two `observed` calls,
    each a scan of the side's groups of looks, one look in the preset.
  - On the tick of a crossing, it adds one match on the line's side, a dot product and two pushes.
  - No walk, allocation or scan of lanes is added. The snapshot grows by five bytes per straddle in postcard (four
    bools and the enum's tag), with at most a few straddles at once.
- **Authorization.** None is needed. This is a local, single-player simulation, and the faults stay in the attempt,
  the snapshot and the replay.
- **Boundaries.**
  - `street.rs` owns the judgement, and consumes what it already consumes: the location along a run and the lanes'
    sides from the road network, and `observed` and `signalled` from judge.rs (street.rs:29).
  - `rules.rs` owns the kinds and the preset's shape, texts.csv the words, and `record_district.rs` the drives.
  - No module gains a dependency, and nothing points up.

## Order, coordination and risks

- **Order:**
  1. the T-2100 game checks I owe, which are headless and finish before any cargo command;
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
  - **The tour may have less than about 45 m of stretch before its move.** Its indicator would then show under 1 s
    when the outline reaches the line, and the recorder refuses the drive. In that case the move starts later, or the
    indicator earlier on the stretch before.
  - **The tour in traffic.** It may find another clean seed. If so, the seed is named.
  - **The judgement is placed inside the straddles' update loop.** That loop runs before the straddles are created in
    the same tick, so a crossing is seen from the tick after its straddle is created. The middle crosses at least
    0.7 m of sideways movement after the first corner reaches the line, so no crossing can be missed this way.
