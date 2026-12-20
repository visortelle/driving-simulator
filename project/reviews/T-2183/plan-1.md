# Plan: T-2183, a lane change needs the indicator and the mirror look (plan 1)

Author: claude, 2026-12-08. Every fact below with a file and line comes from a read in this session.

## The task as it stands

Still needed. `street.rs` judges no lane change: its module comment lists the street checks (street.rs:1-16), and none
of them is a lane change. The rules page lists the gap (docs/driving-simulator/sim-rules/README.md:282).

The plan refines the acceptance in two ways, and amends the task with the reason in its work log:

- **Two kinds, not one.** Every other manoeuvre has a pair: `observation_moving_off` and `signal_moving_off`,
  `observation_turning` and `signal_turning` (rules.rs:23-27). A pair tells the player which of the two was missing,
  and lets a country score them apart. "A fault of its own kind" is read as the lane change's own kinds, distinct from
  the turn's.
- **Three recorded drives, not two:** one clean, one without the indicator, one without the look. The faults page
  says each fault of the streets has a district drive that raises it alone (faults.md, "What the recorded drives
  cover"). The turn's pair has the same shape (`district-no-indicator`, `district-no-mirror`).

## What exists

- **The engine's memory** (street.rs:41-67) holds `straddles` (street.rs:55-57, 69-74). Each straddle is one line
  between lanes, or between a lane and a median, that the outline is across. It holds the lane the crossing began
  from, the side, and whether it has had its solid-line fault.
  - A straddle is created when a corner comes within the touch margin of 0.02 m (street.rs:379-391). It is released
    once every corner is clear by the release margin of 0.10 m (street.rs:374-378).
  - The began-from lane follows the car along the lanes joined end to end (street.rs:366-373).
  - A corner over the same line, seen from the lane beyond, counts for the same crossing (`covers`,
    street.rs:344-363).
- **The middle's lane** is `RoadState.centre`, matched every tick by `locate_lane`, then `locate_connector`
  (road.rs:29-33). `locate_lane` picks the nearest centre line, then the lower id (locate.rs:200-204).
  `StreetJudge.last_on` is the link of the tick before (street.rs:47, 490-492).
- **The turn's faults.**
  - When the middle leaves its lane into a junction, an `Entry` records the indicator and the looks of both sides
    (street.rs:448-466).
  - The turn is judged when the middle comes out (street.rs:436-446; `judge_passage`, street.rs:500-598), and its
    faults are dated where the middle left its lane.
- **The checks a fault uses.**
  - `observed(moment, groups, rules)` (judge.rs:65): every group needs one of its looks within the observation window
    of 3 s.
  - `signalled(moment, side, rules)` (judge.rs:75): the indicator has shown that side for at least the signal minimum
    of 1 s, and not under the hazard lights (controls.rs:180-183).
  - A fault pushed to `raised` takes the current tick and the car's centre (judge.rs:598-601).
- **The kinds.**
  - `FaultKind` has 25 variants (rules.rs:14-40), with `ALL` at rules.rs:43 and the keys at rules.rs:72-100.
  - `Scores` is a struct with one field per kind and `deny_unknown_fields` (rules.rs:166-194). `Observation` has
    `moving_off`, `reversing`, `turning_left` and `turning_right` (rules.rs:158-163). `check` refuses an empty group
    (rules.rs:243-255).
  - In the preset, `version = 5` is at default.toml:20, `[observation]` at default.toml:36-40, and the turn's scores
    at default.toml:53 and 55.
  - The texts are texts.csv:55-60. tests/texts.rs:79-84 asks for both texts of every kind.
  - The protocol carries a fault's key (convert.rs:309, 345), so the protocol does not change.
- **The indicator stalk** toggles: pressing the side already shown turns it off (controls.rs:84-98). The steering
  column cancels it after a turn: arming past 5 degrees of road wheel, cancelling back under 2 (controls.rs:130-145).
- **The recorded drives.**
  - scenarios.rs:54 runs every file under `data/scenarios/` through sim-headless and holds it to its faults.
    scenarios.rs:93 asks for a recorded drive of every kind.
  - The district's drives are written by `record_district.rs`. Its turn pair is a loop (record_district.rs:539-598).
  - The route "tour" moves over where the turn's lane lies beside it (record_district.rs:670-682), without an
    indicator or a look. It presses the turn's indicator later (record_district.rs:693-701).
  - `Press(INDICATE_*)` is a toggle (`decide`, record_district.rs:1085-1091). `sim.controls()` gives the side shown
    (lib.rs:501; `ControlsView.indicator`, controls.rs:55).
- **The snapshot.** `FORMAT_VERSION` is 7 and is raised whenever the saved state's layout changes (snapshot.rs:9-16).

## What is built

1. **Two kinds:** `ObservationLaneChange` after `ObservationTurning`, and `SignalLaneChange` after `SignalTurning`.
   Their keys are `observation_lane_change` and `signal_lane_change`. `ALL` grows to 27, with a `Scores` field and a
   `score` arm for each.
2. **The preset.**
   - `[observation]` gets `changing_lane_left = [["left_mirror"]]` and `changing_lane_right = [["right_mirror"]]`.
     These are the turn's placeholders. A lane change gets groups of its own because countries ask different looks of
     it, such as a shoulder look.
   - `[faults]` gets two rows, yellow and one point each.
   - The version goes to 6.
   - `Observation` gets the two fields, and `check` gets the two groups.
3. **The judgement** sits in `StreetJudge::update`, after the straddles are updated (after street.rs:414). On a tick
   when `last_on` is `Lane(from)`, the middle's link is now `Lane(to)` and `from != to`, each straddle not yet judged
   for a lane change is examined. Its line must have a lane going the same way beyond it: `Beyond::Lane {
   same_direction: true }` on the straddle's side of its lane. `from` must be among the lanes joined end to end around
   the straddle's lane, and `to` among those around the lane beyond.
   - **Judging.** If those hold, the crossing is a lane change toward the straddle's side, and `Straddle` gets a new
     field, `changed: bool`, which marks it.
     - The judgement runs only while the car moves forwards (`moment.speed > 0`). It reads the looks of
       `changing_lane_<side>` and the indicator on that side, as they are at that tick.
     - It pushes `ObservationLaneChange`, then `SignalLaneChange`, to `raised`. So the faults carry the tick of the
       crossing and the car's centre then, which is "dated where the car's middle crossed into the lane beside".
   - **One judgement per crossing.** A middle that goes back and forth over the line while the outline stays across
     it is judged once. A new crossing begins once every corner is clear of the line, when the straddle is released.
     This also absorbs a middle that sits exactly on the line, where `locate_lane`'s tie goes to the lower id.
   - **Not a lane change:**
     - moving into a lane going the other way, which `wrong_way` judges;
     - crossing a median;
     - going through a junction, since `last_on` is then a junction path;
     - backing over the line, which marks the straddle but raises no fault.
   - **However the road is cut.** Both sets of lanes come from `run_around` within `RUN_REACH_M`, as the solid-line
     check's do (rule 1 of slice 3, round 5).
4. **The snapshot.** `FORMAT_VERSION` goes to 8 for the straddle's new field, with its line in the comment.
   `StreetJudge::check` needs nothing for a bool.
5. **The texts:** four rows after texts.csv:60.
   - "Changed lanes without checking the mirror", with the sentence "Before moving into another lane, check the
     mirror on that side, in case someone is coming up beside you."
   - "Changed lanes without indicating", with the sentence "Before moving into another lane, show your direction with
     the indicator for at least a moment, so others know what you will do."
6. **The recorder.**
   - **A new action, `Action::Indicate(Indicator)`.** It shows a side, or turns the indicator off. It presses only
     when the indicator does not already show that, as `sim.controls()` reports. Then a lane change's indicator, the
     column's cancel and a turn's press cannot switch each other off.
   - **The tour's lane change.** Before the tour moves over, it indicates toward the lane beside 30 m before the
     move, or where the stretch begins if that is closer. It looks in the mirror on that side 5 m before the move.
     After the move it turns the indicator off, unless the next turn is to that side. The turn's own press becomes
     `Indicate(side)`. `route-clean` and `route-traffic-clean` are recorded again.
   - **Three new drives,** made by one loop like the turn pair: `lane-change-clean`, `lane-change-no-indicator` and
     `lane-change-no-mirror`.
     - Each starts from `starts/main-road-215-outer.toml` at 40 km/h.
     - The driver indicates left at z -230 and looks in the left mirror at -255.
     - From -260 it moves into the inner lane over 30 m, across the broken line, which `change_lane` asserts.
     - Then the indicator goes off, and the car drives on to -320 and stops.
     - The expected faults are none, `signal_lane_change` and `observation_lane_change`.
7. **The module comment.** street.rs's comment gets the lane change's bullet.

## Tests and evidence

- **New tests in `street_tests.rs`, each first run red before the judgement exists, with the red output kept:**
  1. A lane change to the left and one to the right on the main road between z -230 and -300, each in six versions:
     - with the indicator and the mirror, which raises nothing;
     - without the indicator;
     - without the look;
     - without both;
     - with the indicator of the other side;
     - with the mirror of the other side.

     Each fault's tick is the first tick the middle is matched to the lane beside, and its place is the centre then.
  2. Weaving: the middle goes back and forth over the broken line between the northbound lanes three times, with the
     outline across the line throughout. That is one fault of each kind. After the outline is clear by 10 cm, the
     next crossing raises a second.
  3. Into the lane going the other way, as in `district-wrong-way`: no lane-change fault.
  4. Backing over the line into the lane beside: no lane-change fault.
  5. Where the lanes are cut, on the three-stretch map with the middle crossing at a stretch's end: one judgement.
  6. The memory round trip (street_tests.rs:394), with a snapshot taken during a lane change: no second judgement
     after restoring.
- **Existing tests that move into the lane beside without indicating.**
  - `reaching_the_solid_centre_line_...` (street_tests.rs:276) and `a_stop_counts_for_the_whole_stop_line_...`
    (street_tests.rs:907) get the indicator and the mirror, since their subject is the line and the stop.
  - `moving_into_the_lane_beside_under_the_same_amber_...` (street_tests.rs:891) lists its lane change's faults,
    since the move is part of its subject.
  - Any other test the suite turns up gets the same treatment, and each is named in the handoff.
- **rules.rs:** a preset without `changing_lane_left` is refused. tests/texts.rs covers the texts.
- **scenarios.rs:** all 34 recorded drives run through sim-headless, with each kind raised.
- **The suites:** the whole sim-core and sim-server test suites, clippy and fmt. The game's district check, which
  drives in the outer lane only, runs once headless.

## Documentation

- **`docs/driving-simulator/sim-rules/faults.md`:**
  - 27 kinds and `default v6`;
  - two rows in "On the streets";
  - the clean drives' paragraph, now ten;
  - T-2183 in `tasks`.
- **`docs/driving-simulator/sim-rules/README.md`:**
  - a behaviour rule under "On the streets", marked T-2183;
  - a paragraph in "How it works";
  - the preset's two groups;
  - What exists: 27 kinds, version 6, and 34 drives, 24 with faults and 10 clean;
  - the known gap at line 282 replaced by the limits:
    - a move into a lane going the other way, as when overtaking, is not judged for the indicator;
    - a lane change inside a junction is not judged;
    - a look taken in the first half of the move counts.
- `track docs touch T-2183 tech` for both pages.

## Performance, authorization, boundaries

- **Performance.** One comparison per tick. The rest runs only on a tick when the middle's lane changes: a walk over
  the straddles, of which there are a few, and two `run_around` walks within 12 m. That is constant work per tick,
  with nothing allocated on other ticks. The snapshot grows by one byte per straddle.
- **Authorization.** None is needed. This is a local, single-player simulation, and the faults stay in the attempt,
  the snapshot and the replay.
- **Boundaries.**
  - `street.rs` owns the judgement. It keeps consuming the road network's queries (`run_around`, the lanes' sides)
    and judge.rs's `observed` and `signalled`, which it already imports (street.rs:29).
  - `rules.rs` owns the kinds, the keys and the preset's shape, and texts.csv the words. `record_district.rs` owns
    the drives.
  - No module gains a dependency, and nothing points up.

## Order, coordination and risks

- **Order:**
  1. the kinds, the preset and the texts;
  2. the red tests;
  3. the judgement;
  4. the existing tests;
  5. the recorder, then the recording;
  6. the scenario test;
  7. the documentation;
  8. the checks;
  9. the external review;
  10. the handoff.
- **Coordination.**
  - texts.csv is T-2150's too, so the rows go in with one exact edit after line 60.
  - snapshot.rs is free since T-2202's review. T-2203 may raise its version again, which I tell its coordinator.
  - The recorder and scenarios.rs are mine, as the coordinator's list says. `data/scenarios/` gets three new files,
    and two files are recorded again.
- **Risks.**
  - **The column's cancel during a lane change.** Moving 3.25 m sideways over 30 m at 40 km/h takes about
    3 degrees of road wheel, under the 5-degree arm angle, so the indicator stays on. `Indicate(Off)` cannot toggle
    it back on either way.
  - **The tour in traffic.** It searches for a traffic seed that gives a clean drive (`record_in_traffic`). The
    presses do not change the car's motion, so the same seed is expected. If another seed is found, it is recorded
    and named.
  - **A drive or game check the suites do not cover** that crosses lanes. I grepped the game's checks: `district.gd`
    keeps to the outer lane, and `exercise.gd` is on the training ground.
