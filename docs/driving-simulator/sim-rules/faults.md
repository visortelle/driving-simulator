---
id: 01a25172-46ba-751c-b64f-a82477759077
title: Every fault the engine raises
type: reference
visibility: internal
status: current
updated: 2026-12-14T03:36Z
rev: cb055619033addefab855db66998382a687cf82f
tasks:
  - T-2093
  - T-2101
  - T-2184
  - T-2183
  - T-2087
  - T-2205
  - T-2222
spec: []
code:
  - driving-simulator/crates/sim-core/src/judge.rs
  - driving-simulator/crates/sim-core/src/street.rs
  - driving-simulator/data/rules/presets/default.toml
  - driving-simulator/data/text/texts.csv
  - driving-simulator/data/scenarios
---
# Every fault the engine raises

## What it covers

The 27 kinds of fault the fault engine can raise, one row each. A row gives what it reads, when it raises the fault,
the tier the rules preset `default v7` gives it, and the recorded drives that raise it. Every kind scores one point in that preset.
The kinds and their keys are `FaultKind::ALL` in `driving-simulator/crates/sim-core/src/rules.rs`. The words the
player reads are the rows `fault.<key>.what` and `fault.<key>.why` of `driving-simulator/data/text/texts.csv`, quoted
here in short. The recorded drives are the files of the same name in `driving-simulator/data/scenarios/`, each run
through the server and held to its list. How the engine works is on [its page](README.md).

A fault is placed at the car's centre at its tick. Some are dated earlier, with the place of that tick. These are a
movement begun without its looks or indicator, with the turns begun in its first 0.3 m, and a turn through a junction.
A red line passed by a car that may turn on red is dated at the line. A contact is placed where the traffic says the
two touched.

## Reference

### Required looks

The default preset gives each class a country-neutral placeholder table.
Each group requires one available look in the last three seconds, including the current tick.
In the table, **and** separates groups. Either shoulder counts where a shoulder is required. <!-- T-2222 -->

| Manoeuvre | Car | Van, truck or tractor unit |
|---|---|---|
| Moving off | Any mirror **and** a shoulder | Either side mirror **and** a shoulder |
| Reversing | Centre mirror **and** a shoulder | Either side mirror **and** a shoulder |
| Turning left | Left mirror | Left mirror |
| Turning right | Right mirror | Right mirror |
| Changing lanes left | Left mirror | Left mirror |
| Changing lanes right | Right mirror | Right mirror |

The six fields of `[observation]` form the car table. A preset can give each of `van`, `truck` and `tractor_unit`
a complete table under it. Only a missing class table falls back to the whole car table. Even unused tables must be complete.
A manoeuvre with no groups needs no check. An empty group is invalid. <!-- T-2222 -->

At setup and on restore the simulation checks every group of all six manoeuvres for the driven class.
Each must allow at least one fitted mirror or shoulder. A refusal names the preset, driven class, manoeuvre and group,
numbered from one. Both judges use the same ordered alternatives as `Sim::observation_groups`.
They filter the requested groups as needed without saving a second list. <!-- T-2222 -->

One tick counts. Holding a check refreshes its time each tick. Looking ahead preserves all five times.
A check replaced before a tick earns nothing. A look at tick 100 counts at 280 and expires at 281.
Only a declared, available look can satisfy a group. Camera movement and image quality have no effect. <!-- T-2222 -->

Moving off and reversing use the looks at first roll. A later check comes too late, even within the first 0.3 m.
Only subsequent forward starts in traffic are exempt. A start from a bay still needs the checks.
A lane change needs all its groups together at first contact or together when the middle crosses. <!-- T-2222 -->

`a_side_mirror_and_a_shoulder_start_and_reverse_each_class` drives a van, truck and tractor unit with two mirrors.
`an_impossible_observation_group_is_refused_at_setup_and_restore` checks the reason for refusing a van.
`the_default_has_four_complete_observation_tables` pins the car's six requirements. <!-- T-2222 -->

`exercise_turns_use_the_driven_class` and `junction_entry_uses_the_driven_class` distinguish class rules on both turns.
`lane_checks_must_be_complete_at_one_instant` separates the two chances to check.
`an_absent_mirror_earns_no_credit` tests a client naming a missing mirror. <!-- T-2222 -->

### On the training ground

| Kind | What the engine reads | When it raises it | Tier | Recorded drives |
|---|---|---|---|---|
| `line_touched`, "Touched a line" | The body's outline and the exercise's painted lines. | The outline comes within 2 cm of a line. It counts once until the outline is 10 cm clear. | yellow | `bay_forwards-faults` |
| `cone_touched`, "Touched a cone" | The outline and each cone's centre and radius. | The outline comes within the radius plus 2 cm of the centre, once until 10 cm clear. | yellow | `slalom-cone` |
| `obstacle_touched`, "Touched a parked car" | The outline and the exercise's parked cars. | The outline comes within 2 cm of one, once until 10 cm clear. | red | `parallel-faults` |
| `kerb_touched`, "Touched the kerb" | The outline and the kerb of a parking goal. | The outline comes within 2 cm of it, once until 10 cm clear. | yellow | `parallel-faults` |
| `outside_bay`, "Finished outside the space" | The outline's four corners and the bay, when the selector goes into P after the car has moved. | A corner lies outside the bay at that moment. | yellow | `bay_forwards-faults`, `parallel-faults` |
| `far_from_kerb`, "Too far from the kerb" | The outline's corners and the kerb, at that moment. | The corner nearest the kerb is further from it than the exercise allows, 0.4 m in `parallel`. | yellow | `parallel-far` |
| `facing_wrong_way`, "Finished facing the wrong way" | The direction from the outline's rear edge to its front edge, at that moment. | It is turned further from the asked heading than the tolerance: 20 degrees in the bays, 10 in `parallel`. | yellow | `bay_reverse-nose-in` |
| `cone_missed`, "Passed a cone on the wrong side" | The car's centre as it reaches each slalom cone's line across the lane. | The centre is on the other side of the cone than the exercise names for it. | yellow | `slalom-wrong-side`, twice |
| `not_stopped_at_line`, "Did not stop at the line" | The outline and the stop line of a stop-line goal. | The outline first comes onto the line, once per attempt. | red | `stop_line-ran` |
| `slow_reaction`, "Slow reaction" | The brake pedal after the emergency stop's signal. | No brake at 0.1 of the pedal or more came within the exercise's limit, 1 s in `emergency_stop`. | yellow | `emergency_stop-late` |
| `long_stopping_distance`, "Long stopping distance" | The path the car's centre travels from the signal, summed tick by tick. | The path passes the exercise's limit, 20 m in `emergency_stop`, once. | red | `emergency_stop-late` |

### Moving off, reversing, turning and speed

These are judged on the training ground and on the streets alike, except where a row says otherwise.

| Kind | What the engine reads | When it raises it | Tier | Recorded drives |
|---|---|---|---|---|
| `observation_moving_off`, "Moved off without looking" | The [moving-off groups](#required-looks) at first roll. | After more than 0.3 m, dated where it began to roll. On the streets, moving off again from a stop in a lane or a junction needs none. | yellow | `pull-away-brake-turn`, `stop_line-ran` |
| `observation_reversing`, "Reversed without looking" | The [reversing groups](#required-looks) at first roll. | After more than 0.3 m, dated where it began to roll. | red | `bay_reverse-no-look` |
| `signal_moving_off`, "Moved off without indicating" | The indicator on the exercise's side as the attempt's first move-off began, shown for at least 1 s. | Only where the exercise names a side, after more than 0.3 m, dated where it began. | yellow | `stop_line-ran` |
| `observation_turning`, "Turned without checking the mirror" | The [turning groups](#required-looks) for that side. | On the training ground, as a turn begins where the exercise asks for it. On the streets, for a left or right turn through a junction, dated where the car left its lane. | yellow | `bay_forwards-faults`, `district-no-mirror` |
| `signal_turning`, "Turned without indicating" | The indicator on the turn's side, shown for at least 1 s and not under the hazard lights. | As for `observation_turning`, where the exercise asks for the indicator or at a junction. | yellow | `bay_forwards-faults`, `district-no-indicator` |
| `speeding`, "Over the speed limit" | The speed and the limit: the exercise's, or on the streets the lane's plus 3 km/h. | The speed stays over the limit for longer than 2 s, once per stretch, as the 2 s run out. | yellow | `free-speeding`, `district-speeding` |

### On the streets

| Kind | What the engine reads | When it raises it | Tier | Recorded drives |
|---|---|---|---|---|
| `red_light`, "Drove through a red light" | The car's front and the signal's line, the light its group shows, and the place and speed when the amber came. | The front passes the line on red, on red and amber, or on an amber the car could still stop for. A turn on red the profile does not excuse is dated at the line. | red | `district-red-light` |
| `stop_sign_not_stopped`, "Did not stop at the stop sign" | The front and a stop sign's line, and the car's last stop. | The front passes the line without the car having stopped with its front at most 3 m before it. | red | `district-stop-sign` |
| `solid_line_crossed`, "Crossed a solid line" | The outline's corners and the sides of the lanes within 12 m of the car. | A corner comes within 2 cm of a line between lanes, or between a lane and a median, that is solid on the side the crossing began from. Each crossing counts once until 10 cm clear. | yellow | `district-solid-line` |
| `observation_lane_change`, "Changed lanes without checking the mirror" | The [lane-change groups](#required-looks) for that side at contact or crossing. | The car's middle, driving forwards along the lanes, comes more than 2 cm past a line into the lane beside going the same way. It came from the near side on a street, not through a junction; once per crossing, at that tick. | yellow | `district-lane-change-no-mirror` |
| `signal_lane_change`, "Changed lanes without indicating" | The indicator on that side, shown for at least 1 s and not under the hazard lights, when the outline reached the line or when the middle came across it. | As for `observation_lane_change`. | yellow | `district-lane-change-no-indicator` |
| `wrong_way`, "Drove against the direction of the lane" | The movement of the car's middle along its lane. | Driving forwards against the lane for more than 10 m in one stretch, once per stretch; never on a stretch begun past a no-entry sign, which raised `no_entry`. | red | `district-wrong-way` |
| `no_entry`, "Drove in past a no-entry sign" | The lane the car comes out into from a junction, its direction and its sign. | The car comes into it against its direction past its no-entry sign, driving or backing. | red | `district-no-entry` |
| `left_carriageway`, "Left the carriageway" | The outline's corners and the carriageway. | A corner moved 2 cm further out from the car's middle is off the carriageway. It counts once until every corner is back on by 10 cm. | red | `district-kerb` |
| `wrong_lane_for_turn`, "Turned from the wrong lane" | The paths that leave the lane the car left, and the turn it made. | No path from that lane makes the turn, straight on included; dated where the car left its lane. | yellow | `district-wrong-lane` |
| `vehicle_contact`, "Touched another vehicle" | The contacts the traffic reports in the tick, each with its place and both speeds. | A contact with another vehicle, moving or parked, once until the two part. The preset ends the drive on it. | red | `district-contact`, a drive in traffic; [the traffic's page](../sim-traffic/README.md) says how a contact is found. |

### Lane changes

A crossing of a line between lanes, as `solid_line_crossed` reads it, is also a lane change when it is into the lane
beside going the same way. The engine judges it at the tick the car's middle comes more than 2 cm past the line, once
per crossing. It judges only a car driving forwards along the lanes, whose middle was last seen on the near side on a
street.

The indicator and the required looks can each qualify at first line contact or at crossing. The looks must all qualify together.
So a signal switched off during the move still counts, and one given on the line counts if it has shown for 1 s when
the middle comes across.

Moving over into the lane going the other way, as when overtaking, needs no indicator and no look. A crossing made
inside a junction is not judged either, and a middle that stays within 2 cm past the line has not crossed it.

### The clean drives

Eighteen recorded drives raise no fault. Ten are `bay_forwards-clean`, `bay_reverse-clean`, `district-lane-change-clean`,
`district-main-road-clean`, `district-route-clean`, `district-route-traffic-clean`, `emergency_stop-clean`,
`parallel-clean`, `slalom-clean` and `stop_line-clean`. All but `district-lane-change-clean` and
`district-main-road-clean` finish their exercise; `district-route-traffic-clean` drives the route among the other
drivers. Four more, `manual-brake-to-stand`, `manual-gears`, `manual-move-off` and `manual-stall`, drive the
tests' vehicle with a manual gearbox; [the drivetrain's tests](../sim-vehicles/drivetrain.md#the-tests) say what each
shows.

The last four are `engine-start`, `engine-refused-in-gear`, `engine-wait-lamp` and `engine-stall-and-start`.
A refusal to start is an event. It adds no fault to the attempt.

### What the recorded drives cover

Every kind of fault has a recorded drive that raises it, which the test
`every_kind_of_fault_has_a_recorded_drive_that_raises_it` in `crates/sim-server/tests/scenarios.rs` keeps true.
Each exercise of the training ground that has a goal has a clean drive that finishes. Each fault of the streets has a
district drive that raises it alone, and the route a clean drive that finishes, alone and among the other drivers. A
contact with another vehicle has a drive in traffic, which the contact ends; with the preset's end of the drive turned
off, the same contact comes first and the drive goes on. Every fault of the district's drives opens in the replay played from 3 s before it, at the same
tick and place.
