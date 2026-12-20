# Two measurements for the vehicles' design (T-2151)

The task asks for two questions to be measured "on a copy outside the game's folder", and for the design to be
corrected by what they show. This file states each question, how it is measured and the pass marks. The pass marks
were written on 2026-12-06 at 15:33Z and amended at 15:38Z on a second reader's three objections (H2 could pass
whatever the joint did, H4 compared two paths that part for reasons of their own, D0 assumed what nobody had shown),
both times before either program had been compiled or run. The results are added below them, and no pass mark was
changed afterwards (a mark that turned out to be badly chosen is said so beside its result, with the reason).

The copy: `crates/`, `data/`, `Cargo.toml` and `Cargo.lock` of `driving-simulator/` as they are at the baseline's
identity (`38659b7a06ee2856`, see `../baseline/README.md`), copied to a scratch folder; the two programs are added to
the copy as the files `hitch_spike.rs` and `swept_path.rs` kept here, by the steps of `run.sh`. Nothing under
`driving-simulator/` is changed by either.

## 1. Does a hitch hold at one solver sub-step per tick?

The simulation steps the physics once per tick with one solver iteration (`crates/sim-core/src/world.rs`: with the
library's default of four, the wheels' impulses, applied once per step, leave a car at rest with a false vertical
velocity). A trailer is a second body with its own ray-cast wheels, joined to the towing vehicle by one of the
library's impulse joints. The question is whether that joint holds at these settings, with nothing else changed.

Two combinations, numbers as targets of their class (grade C: chosen for the measurement, not yet any vehicle's file):

| | towing vehicle | trailer | hitch |
|---|---|---|---|
| heavy | tractor unit, two axles, 7,500 kg | semi-trailer, three axles, 32,500 kg laden, 11,000 kg of it on the hitch | fifth wheel: turns and nods, does not roll |
| light | the sedan of `data/vehicles/sedan.toml`, 1,450 kg | caravan, one axle, 1,300 kg, 65 kg on the hitch | ball: turns, nods and rolls |

What is measured, every tick: the distance between the two hitch points (one fixed in each body), each body's
position, heading, pitch and roll, the angle between the two bodies, speeds, and wall-clock time per tick.

| # | Manoeuvre | Pass marks |
|---|---|---|
| H1 | standing, no input, 10 s | hitch gap never above 5 mm; after the first second no body moves faster than 5 mm/s or turns the hitch angle by more than 0.05 degrees; each body's height stays within 10 mm of where it was placed |
| H2 | full throttle to 80 km/h (heavy) or 100 km/h (light), then full braking to rest, straight | hitch gap never above 20 mm; hitch angle never above 0.5 degrees; neither body more than 0.05 m off the straight line; the combination comes to rest and stays (below 0.01 m/s within 2 s of the first tick under 0.3 m/s) |
| H2b | the same speed, then the road wheels turned 1.5 degrees for one second and straightened, and full braking from the tick the wheels are straight (the hitch angle is then not zero: it must be between 0.3 and 3 degrees for the run to count) | hitch gap never above 20 mm; from the first tick of braking the hitch angle never exceeds its value at that tick by more than a quarter; the combination comes to rest and stays, as in H2 |
| H3 | forwards at 10 km/h with the road wheels held at 20 degrees, 60 s | hitch gap never above 20 mm; the hitch angle settles (changes by less than 0.1 degree over the last 10 s) within 1.5 degrees of the angle plain geometry gives for wheels that do not slip sideways |
| H4 | backwards at walking pace with the road wheels held at 10 degrees, until the hitch angle reaches 60 degrees or 30 s pass | hitch gap never above 20 mm; no body turns faster than 2 rad/s; while the hitch angle is below 45 degrees, the rate at which it changes (over a tenth of a second) is compared with the rate the same geometry gives from that tick's measured speed, steering and hitch angle: the difference, as a root mean square over the run, stays below 1 degree per second and below 15 % of the root mean square of the geometric rate. (Rates at each tick's own state, since backwards any small difference in the angle grows by itself.) |
| H5 | 60 km/h (heavy) or 80 km/h (light): one swing of the road wheels to 2 degrees each way over 4 s, then straight for 10 s | hitch gap never above 20 mm; 5 s after the swing the hitch angle is below 0.5 degrees and still falling |
| H6 | 50 km/h on a curve of 100 m radius, then full braking | no pass mark on the path: what happens is recorded. Hitch gap never above 30 mm; every number finite |
| H7 | H5 twice from the same start; H5 once more with the state saved to bytes at its middle tick, restored from them and continued | all three end with the same bytes |
| H8 | cost: 60,000 ticks of H3 in a release build, the towing vehicle alone and with its trailer | the trailer adds less than the towing vehicle's own cost per tick; the pair stays below 50 microseconds a tick on this machine |

A second thing, found by reading the library before the run: every wheel takes out a fifth of its contact point's
sideways speed per tick, each as if it were alone
(`rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs`, `resolve_single_unilateral`, `contact_damping = 0.2`),
so four wheels take out four fifths and six take out more than all of it. Measured with the same program:

| # | What | Pass marks |
|---|---|---|
| W1 | a body on six wheels (three axles) and one on eight, standing, pushed sideways to 0.5 m/s: the sideways speed at the rear axles tick by tick, with the library's stiffness of 1 per wheel and with 4 divided by the number of wheels | with 4 over the number of wheels: the speed never changes sign by more than a twentieth of the push and is below 1 % of the push within 0.5 s. With 1: recorded, to say what the design avoids |

If H1 to H5 or H7 fail with the plain joint, the next things tried, in this order, and each only as far as needed:
the library's warm start for joints (it touches joints only, so a drive without a trailer is unchanged); more of the
solver's inner iterations for a world that holds a trailer; a hitch held by the simulation's own impulses in place of
the library's joint. The design then names the one that passed and its cost.

### Added after the first run, written here before it was run (2026-12-06, 19:50Z)

| # | Manoeuvre | Pass marks |
|---|---|---|
| H2c | heavy only: H2b with the road wheels turned 0.75 degrees in place of 1.5. Reason: 1.5 degrees left 4.36 degrees at the hitch when braking began, outside the 0.3 to 3 degrees H2b asks for a run to count, so H2b says nothing for the heavy pair as written. The steering is the only thing changed | H2b's own, unchanged: the hitch angle is between 0.3 and 3 degrees when braking begins; hitch gap never above 20 mm; from the first tick of braking the hitch angle never exceeds its value at that tick by more than a quarter; the combination comes to rest and stays |

The fallbacks of the list above, as switches of the program. All are off in the first run, and none changes a
manoeuvre or a mark. The first three were run (runs 3 to 8) before this paragraph was written; the last two and the
diagnostic of the solver's counts are written here at 20:05Z, before runs 9 to 11.

| switch | what it does |
|---|---|
| HITCH_PRELOAD | the hitch's standing load (from the units' statics) is given to both bodies as an impulse before their wheels act; the library's joint holds the rest |
| HITCH_CARRIED | the hitch's whole force of the tick before is given the same way; what the joint added in a step is read from the trailer's change of momentum and added to it |
| HITCH_DAMPERS | the dampers of a unit are worked out by the program from the velocities the last step left, before anything is given, and the library's are set to nothing |
| HITCH_CARRIED=vertical | of the force of the tick before only the part straight up and down is given first |
| HITCH_DAMPERS, from run 9 | only while the unit is coupled: uncoupling gives a unit the library's dampers back, coupling takes them again, as a design that keeps a vehicle alone unchanged would do it |
| the solver's counts (diagnostic, no mark) | the pair standing, with the joint alone, at 1 step a tick with inner counts 4 and 16, and at 4 steps a tick with inner counts 1 and 4 |

### Results (2026-12-06, runs 1 to 11)

Every run's whole output is kept beside this file (`hitch-1.out` to `hitch-11.out`), and the program as each
decisive run ran it: `hitch_spike.as-run-1.rs` (run 1), `hitch_spike.as-run-8.rs` and `hitch_diag.as-run-8.rs`
(runs 7 and 8), `hitch_spike.rs` and `hitch_diag.rs` (runs 9 to 11). The working notes are `FINDINGS.md`. No pass
mark above was changed; the times are the output files' own.

| run | time | switches | marks passed |
|---|---|---|---|
| 1 | 19:28Z | none: the library's joint alone | 55 of 66 |
| 2 | 19:36Z | none, with the diagnostics | 55 of 66 |
| 3 | 19:41Z | HITCH_PRELOAD | 57 of 66 |
| 4 | 19:46Z | HITCH_PRELOAD, HITCH_DAMPERS | 59 of 66 |
| 5 | 19:47Z | HITCH_CARRIED, HITCH_DAMPERS | 60 of 66 |
| 6 | 19:47Z | HITCH_DAMPERS | 55 of 66 |
| 7 | 19:50Z | none, with H2c | 59 of 71 |
| 8 | 19:50Z | HITCH_PRELOAD, HITCH_DAMPERS, with H2c | 64 of 71 |
| 9 | 20:05Z | none, with the solver's counts | 59 of 71 |
| 10 | 20:06Z | HITCH_PRELOAD, HITCH_DAMPERS following the coupling | 64 of 71 |
| 11 | 20:06Z | HITCH_CARRIED=vertical, HITCH_DAMPERS following the coupling | 64 of 71 |

**The answer to the question as asked: no.** The library's joint holds the two hitch points together at one solver
step a tick (the gap never passed 0.25 mm in any manoeuvre of any run; the marks are 5 to 30 mm), but with nothing
else changed a coupled pair does not stand still: it creeps forward at 35.4 mm/s (heavy) or 7.6 mm/s (light) for as
long as it stands, and at 54.5 mm/s (heavy) with the brake held. H1, H2 and H2b fail on that.

**Why.** The library's vehicle controller does two things in one call for each unit: it reads the springs and pushes
the body up, then it works out the wheels' friction from the body's velocity as it is at that moment. The joint acts
later, in the world's step. A unit that carries a load on its hitch is therefore out of balance when its wheels'
friction is worked out: its springs already carry a load the hitch has not yet given. For the wheels the body seems
to nod, the contact points seem to move along the road, and the wheels push against that. The arithmetic for the
semi-trailer: its axles carry 21.65 t at a mean 2.57 m behind its centre of mass; that turns it by 546 kNm / 60 /
523,700 kgm2 = 0.0174 rad/s in one tick, which is 34.7 mm/s at the ground 2.0 m below; measured 35.4.

**The fallbacks, in the order written above.**

1. The library's warm start for joints: no change (the pair standing: 35.442 mm/s heavy, 7.637 mm/s light, as
   without it).
2. More of the solver's work: no change with the inner counts at 4 or at 16 (35.442 and 7.637 mm/s). With four
   steps a tick the pair moves at 70.8 mm/s (heavy) and 61.8 mm/s (light), and the towing vehicle ALONE at
   61.3 mm/s: that is the false vertical velocity `world.rs` names as its reason to step once. More steps are not a
   way.
3. The simulation's own impulses, in the smallest form that passed. Two things together, with the library's joint
   still holding the hitch:
   - before a coupled unit's wheels are worked out, the simulation gives both units the up-and-down force of the
     hitch (down on the towing vehicle, up on the trailer, each at its hitch point), so that each unit's wheels meet
     a body in balance. Its size is either the standing load worked out from the units' statics (run 10) or the
     force the hitch carried in the tick before (run 11), kept up after each step by what the joint added;
   - the dampers of a coupled unit are worked out by the simulation from the velocities the last step left, before
     that force is given, and the library's are set to nothing while the unit is coupled. Without this (run 3) the
     library's dampers read the force just given as a fall of the body: the tractor then rides 14.4 mm off with a
     nod of 0.30 degrees and the pair still creeps at 0.54 mm/s. The own dampers alone (run 6) change nothing.
   With both, the pair stands as a vehicle alone does (0.003 mm/s; the towing vehicle alone 0.001 mm/s), with the
   brake held too, and comes to rest from 80 km/h (after slowing below 0.3 m/s the largest speed in each second:
   246, 34, 4.2, 0.41, 0.04, 0.01 mm/s, then nothing).

Runs 10 and 11 agree in every manoeuvre to the third figure. Run 5 (the hitch's WHOLE force of the tick before,
along and across the road too) stands as well but turns differently, see H3 below; it is not taken.

**Every mark, for the joint alone and for the two forms that passed** (copied from the outputs by script):

| mark | what is measured | unit | pass mark | the joint alone (run 9) | + standing load, own dampers (run 10) | + force of the tick before, up and down, own dampers (run 11) |
|---|---|---|---|---|---|---|
| H1 heavy | hitch gap, largest | mm | <= 5 | 0.0610 | 0.0002 | 0.0002 |
| H1 heavy | speed of either body after the first second | mm/s | <= 5 | 35.5949 **fails** | 0.0029 | 0.0120 |
| H1 heavy | hitch angle after the first second | deg | <= 0.05 | 0.0000 | 0.0000 | 0.0000 |
| H1 heavy | height of body 0 against where it was placed | mm | <= 10 | 0.6168 | 0.0018 | 0.0199 |
| H1 heavy | height of body 1 against where it was placed | mm | <= 10 | 0.1253 | 0.0000 | 0.0048 |
| H1 heavy | pitch of the towing vehicle at the end | deg | recorded | 0.0145 | -0.0000 | -0.0000 |
| H1 heavy | pitch of the trailer at the end | deg | recorded | -0.0023 | 0.0000 | 0.0000 |
| H2 heavy | seconds to reach the speed | s | recorded | 39.2167 | 39.2167 | 39.2167 |
| H2 heavy | braking distance | m | recorded | 41.2076 | 41.2059 | 41.2083 |
| H2 heavy | mean deceleration | m/s2 | recorded | 6.0340 | 6.0339 | 6.0341 |
| H2 heavy | hitch gap, largest | mm | <= 20 | 0.1221 | 0.0610 | 0.1221 |
| H2 heavy | hitch angle, largest | deg | <= 0.5 | 0.0000 | 0.0000 | 0.0000 |
| H2 heavy | either body off the straight line | m | <= 0.05 | 0.0000 | 0.0000 | 0.0000 |
| H2 heavy | speed from 2 s after slowing below 0.3 m/s, to the end | m/s | <= 0.01 | 0.0554 **fails** | 0.0032 | 0.0042 |
| H2b heavy | seconds to reach the speed | s | recorded | 39.2167 | 39.2167 | 39.2167 |
| H2b heavy | braking distance | m | recorded | 42.4551 | 42.3602 | 42.3625 |
| H2b heavy | mean deceleration | m/s2 | recorded | 5.9014 | 5.9280 | 5.9282 |
| H2b heavy | hitch gap, largest | mm | <= 20 | 0.1221 | 0.0919 | 0.1221 |
| H2b heavy | hitch angle when braking begins (the run counts from 0.3) | deg | >= 0.3 | 4.3602 | 4.3509 | 4.3514 |
| H2b heavy | hitch angle when braking begins (the run counts to 3) | deg | <= 3 | 4.3602 **fails** | 4.3509 **fails** | 4.3514 **fails** |
| H2b heavy | largest hitch angle while braking, over the angle it began with | ratio | <= 1.25 | 0.9654 | 0.9656 | 0.9656 |
| H2b heavy | hitch angle at rest | deg | recorded | 0.0546 | 0.0723 | 0.0731 |
| H2b heavy | speed from 2 s after slowing below 0.3 m/s, to the end | m/s | <= 0.01 | 0.0554 **fails** | 0.0032 | 0.0042 |
| H2c heavy | seconds to reach the speed | s | recorded | 39.2167 | 39.2167 | 39.2167 |
| H2c heavy | braking distance | m | recorded | 42.3389 | 42.2583 | 42.2606 |
| H2c heavy | mean deceleration | m/s2 | recorded | 5.9918 | 5.9917 | 5.9918 |
| H2c heavy | hitch gap, largest | mm | <= 20 | 0.1221 | 0.0611 | 0.1221 |
| H2c heavy | hitch angle when braking begins (the run counts from 0.3) | deg | >= 0.3 | 2.3178 | 2.3223 | 2.3223 |
| H2c heavy | hitch angle when braking begins (the run counts to 3) | deg | <= 3 | 2.3178 | 2.3223 | 2.3223 |
| H2c heavy | largest hitch angle while braking, over the angle it began with | ratio | <= 1.25 | 0.9771 | 0.9769 | 0.9769 |
| H2c heavy | hitch angle at rest | deg | recorded | 0.0445 | 0.0583 | 0.0580 |
| H2c heavy | speed from 2 s after slowing below 0.3 m/s, to the end | m/s | <= 0.01 | 0.0554 **fails** | 0.0032 | 0.0042 |
| H3 heavy | hitch gap, largest | mm | <= 20 | 0.1879 | 0.1934 | 0.1897 |
| H3 heavy | change of the hitch angle over the last 10 s | deg | <= 0.1 | 0.0090 | 0.0087 | 0.0125 |
| H3 heavy | hitch angle at the end | deg | recorded | 47.3468 | 50.3630 | 50.3753 |
| H3 heavy | hitch angle plain geometry gives | deg | recorded | 45.7469 | 45.7469 | 45.7469 |
| H3 heavy | difference between the two | deg | <= 1.5 | 1.5999 **fails** | 4.6161 **fails** | 4.6284 **fails** |
| H3 heavy | speed held | km/h | recorded | 9.6280 | 9.6159 | 9.6159 |
| H4 heavy | hitch gap, largest | mm | <= 20 | 0.1221 | 0.1221 | 0.1221 |
| H4 heavy | turning speed of either body, largest | rad/s | <= 2 | 0.1234 | 0.1230 | 0.1230 |
| H4 heavy | rate of the hitch angle against geometry, root mean square | deg/s | <= 1 | 0.5303 | 0.7879 | 0.7865 |
| H4 heavy | the same over the geometric rate's root mean square | ratio | <= 0.15 | 0.0976 | 0.1457 | 0.1455 |
| H4 heavy | geometric rate, root mean square | deg/s | recorded | 5.4358 | 5.4073 | 5.4062 |
| H4 heavy | seconds driven | s | recorded | 11.3333 | 12.1667 | 12.1667 |
| H4 heavy | hitch angle at the end | deg | recorded | -60.0683 | -60.0314 | -60.0290 |
| H5 heavy | hitch gap, largest | mm | <= 20 | 0.1222 | 0.1222 | 0.1221 |
| H5 heavy | hitch angle, largest | deg | recorded | 4.6645 | 4.6873 | 4.6874 |
| H5 heavy | sideways move of the towing vehicle | m | recorded | 8.1050 | 8.1496 | 8.1517 |
| H5 heavy | hitch angle 5 s after the swing | deg | <= 0.5 | 0.0026 | 0.0025 | 0.0026 |
| H5 heavy | the same less the angle a second earlier (falling: not above 0) | deg | <= 0 | -0.0080 | -0.0079 | -0.0079 |
| H6 heavy | hitch gap, largest | mm | <= 30 | 0.1258 | 0.1250 | 0.1250 |
| H6 heavy | every number finite (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H6 heavy | hitch angle when braking begins | deg | recorded | 5.7006 | 5.7318 | 5.7323 |
| H6 heavy | hitch angle, largest while braking | deg | recorded | 5.8852 | 5.9952 | 6.0347 |
| H6 heavy | hitch angle at rest | deg | recorded | 4.4705 | 5.9877 | 6.0276 |
| H6 heavy | seconds from braking to below 0.3 m/s | s | recorded | 2.4833 | 2.4833 | 2.4833 |
| H6 heavy | roll of the trailer, largest | deg | recorded | 0.9874 | 0.9967 | 0.9967 |
| H7 heavy | two runs end with the same bytes (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H7 heavy | a run saved and restored at its middle too (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H7 heavy | bytes of the state | bytes | recorded | 4669.0000 | 4669.0000 | 4681.0000 |
| H8 heavy | microseconds a tick, the towing vehicle alone | us | recorded | 1.3957 | 1.4437 | 1.4220 |
| H8 heavy | microseconds a tick, with its trailer | us | <= 50 | 2.5336 | 2.7078 | 2.7181 |
| H8 heavy | what the trailer adds, over the towing vehicle alone | ratio | <= 1 | 0.8153 | 0.8756 | 0.9114 |
| H8 heavy | bytes of the state, the towing vehicle alone | bytes | recorded | 2095.0000 | 2095.0000 | 2095.0000 |
| H8 heavy | bytes of the state, with its trailer | bytes | recorded | 4275.0000 | 4275.0000 | 4287.0000 |
| H9 heavy | hitch gap after coupling again, largest | mm | recorded | 0.1221 | 0.0610 | 0.0610 |
| H9 heavy | hitch gap 2 s after coupling again | mm | recorded | 0.0000 | 0.0002 | 0.0000 |
| H9 heavy | speed of either body, largest | mm/s | recorded | 45.2268 | 25.6036 | 25.6038 |
| H9 heavy | the same bytes with a save and restore while uncoupled (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H1 light | hitch gap, largest | mm | <= 5 | 0.0610 | 0.0001 | 0.0001 |
| H1 light | speed of either body after the first second | mm/s | <= 5 | 7.6665 **fails** | 0.0010 | 0.0038 |
| H1 light | hitch angle after the first second | deg | <= 0.05 | 0.0000 | 0.0000 | 0.0000 |
| H1 light | height of body 0 against where it was placed | mm | <= 10 | 0.0856 | 0.0000 | 0.0075 |
| H1 light | height of body 1 against where it was placed | mm | <= 10 | 0.1182 | 0.0002 | 0.0089 |
| H1 light | pitch of the towing vehicle at the end | deg | recorded | -0.0277 | 0.0001 | 0.0001 |
| H1 light | pitch of the trailer at the end | deg | recorded | 0.0207 | -0.0000 | -0.0000 |
| H2 light | seconds to reach the speed | s | recorded | 22.1167 | 22.1167 | 22.1167 |
| H2 light | braking distance | m | recorded | 47.4175 | 47.4164 | 47.4179 |
| H2 light | mean deceleration | m/s2 | recorded | 8.0919 | 8.0917 | 8.0919 |
| H2 light | hitch gap, largest | mm | <= 20 | 0.1221 | 0.1221 | 0.1221 |
| H2 light | hitch angle, largest | deg | <= 0.5 | 0.0000 | 0.0000 | 0.0000 |
| H2 light | either body off the straight line | m | <= 0.05 | 0.0000 | 0.0000 | 0.0000 |
| H2 light | speed from 2 s after slowing below 0.3 m/s, to the end | m/s | <= 0.01 | 0.0077 | 0.0002 | 0.0002 |
| H2b light | seconds to reach the speed | s | recorded | 22.1167 | 22.1167 | 22.1167 |
| H2b light | braking distance | m | recorded | 47.2929 | 47.2837 | 47.2854 |
| H2b light | mean deceleration | m/s2 | recorded | 8.0992 | 8.0989 | 8.0990 |
| H2b light | hitch gap, largest | mm | <= 20 | 0.1225 | 0.1227 | 0.1225 |
| H2b light | hitch angle when braking begins (the run counts from 0.3) | deg | >= 0.3 | 2.0702 | 2.0708 | 2.0706 |
| H2b light | hitch angle when braking begins (the run counts to 3) | deg | <= 3 | 2.0702 | 2.0708 | 2.0706 |
| H2b light | largest hitch angle while braking, over the angle it began with | ratio | <= 1.25 | 0.8920 | 0.8921 | 0.8921 |
| H2b light | hitch angle at rest | deg | recorded | -0.0000 | -0.0000 | -0.0000 |
| H2b light | speed from 2 s after slowing below 0.3 m/s, to the end | m/s | <= 0.01 | 0.0077 | 0.0002 | 0.0002 |
| H3 light | hitch gap, largest | mm | <= 20 | 0.2517 | 0.2025 | 0.2445 |
| H3 light | change of the hitch angle over the last 10 s | deg | <= 0.1 | 0.0129 | 0.0097 | 0.0079 |
| H3 light | hitch angle at the end | deg | recorded | 37.2985 | 37.3787 | 37.3835 |
| H3 light | hitch angle plain geometry gives | deg | recorded | 39.4252 | 39.4252 | 39.4252 |
| H3 light | difference between the two | deg | <= 1.5 | 2.1267 **fails** | 2.0465 **fails** | 2.0418 **fails** |
| H3 light | speed held | km/h | recorded | 9.8805 | 9.8807 | 9.8807 |
| H4 light | hitch gap, largest | mm | <= 20 | 0.1235 | 0.1237 | 0.1231 |
| H4 light | turning speed of either body, largest | rad/s | <= 2 | 0.2534 | 0.2534 | 0.2533 |
| H4 light | rate of the hitch angle against geometry, root mean square | deg/s | <= 1 | 0.1762 | 0.1848 | 0.1821 |
| H4 light | the same over the geometric rate's root mean square | ratio | <= 0.15 | 0.0174 | 0.0182 | 0.0180 |
| H4 light | geometric rate, root mean square | deg/s | recorded | 10.1260 | 10.1283 | 10.1247 |
| H4 light | seconds driven | s | recorded | 5.7333 | 5.7500 | 5.7500 |
| H4 light | hitch angle at the end | deg | recorded | -60.1309 | -60.1508 | -60.1409 |
| H5 light | hitch gap, largest | mm | <= 20 | 0.1834 | 0.1228 | 0.1831 |
| H5 light | hitch angle, largest | deg | recorded | 3.1710 | 3.1717 | 3.1716 |
| H5 light | sideways move of the towing vehicle | m | recorded | 15.1877 | 15.1878 | 15.1896 |
| H5 light | hitch angle 5 s after the swing | deg | <= 0.5 | 0.0000 | 0.0000 | 0.0000 |
| H5 light | the same less the angle a second earlier (falling: not above 0) | deg | <= 0 | 0.0000 | 0.0000 | 0.0000 |
| H6 light | hitch gap, largest | mm | <= 30 | 0.1236 | 0.1258 | 0.1242 |
| H6 light | every number finite (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H6 light | hitch angle when braking begins | deg | recorded | 2.6088 | 2.6099 | 2.6100 |
| H6 light | hitch angle, largest while braking | deg | recorded | 2.8499 | 2.8049 | 2.8157 |
| H6 light | hitch angle at rest | deg | recorded | 2.8499 | 2.8041 | 2.8153 |
| H6 light | seconds from braking to below 0.3 m/s | s | recorded | 1.7167 | 1.7167 | 1.7167 |
| H6 light | roll of the trailer, largest | deg | recorded | 0.1199 | 0.1200 | 0.1200 |
| H7 light | two runs end with the same bytes (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H7 light | a run saved and restored at its middle too (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| H7 light | bytes of the state | bytes | recorded | 3443.0000 | 3443.0000 | 3455.0000 |
| H8 light | microseconds a tick, the towing vehicle alone | us | recorded | 1.2977 | 1.2858 | 1.2859 |
| H8 light | microseconds a tick, with its trailer | us | <= 50 | 1.9781 | 2.0652 | 2.0540 |
| H8 light | what the trailer adds, over the towing vehicle alone | ratio | <= 1 | 0.5243 | 0.6062 | 0.5973 |
| H8 light | bytes of the state, the towing vehicle alone | bytes | recorded | 1903.0000 | 1903.0000 | 1903.0000 |
| H8 light | bytes of the state, with its trailer | bytes | recorded | 3291.0000 | 3291.0000 | 3303.0000 |
| H9 light | hitch gap after coupling again, largest | mm | recorded | 0.0610 | 0.0610 | 0.0610 |
| H9 light | hitch gap 2 s after coupling again | mm | recorded | 0.0000 | 0.0001 | 0.0001 |
| H9 light | speed of either body, largest | mm/s | recorded | 10.0710 | 4.0037 | 4.3397 |
| H9 light | the same bytes with a save and restore while uncoupled (1: yes) |  | >= 1 | 1.0000 | 1.0000 | 1.0000 |
| W1 6 1 | largest speed the other way, over the push | ratio | recorded | 0.0677 | 0.0677 | 0.0677 |
| W1 6 1 | seconds until below 1 % of the push for good | s | recorded | 0.8333 | 0.8333 | 0.8333 |
| W1 6 4/n | largest speed the other way, over the push | ratio | <= 0.05 | 0.0665 **fails** | 0.0665 **fails** | 0.0665 **fails** |
| W1 6 4/n | seconds until below 1 % of the push for good | s | <= 0.5 | 0.8333 **fails** | 0.8333 **fails** | 0.8333 **fails** |
| W1 8 1 | largest speed the other way, over the push | ratio | recorded | 0.0782 | 0.0782 | 0.0782 |
| W1 8 1 | seconds until below 1 % of the push for good | s | recorded | 0.8333 | 0.8333 | 0.8333 |
| W1 8 4/n | largest speed the other way, over the push | ratio | <= 0.05 | 0.0664 **fails** | 0.0664 **fails** | 0.0664 **fails** |
| W1 8 4/n | seconds until below 1 % of the push for good | s | <= 0.5 | 0.8500 **fails** | 0.8500 **fails** | 0.8500 **fails** |

**The seven marks that fail in runs 10 and 11.** None is changed; each is said here with its reason.

- **H2b heavy, the window (4.35 degrees; the run counts from 0.3 to 3).** The mark was badly chosen for the heavy
  pair: 1.5 degrees at the road wheels for one second turns the semi-trailer further than the window allows, so the
  run does not count as written. Its other marks passed at that larger angle (the hitch angle never grew while
  braking: 0.966 of its value when braking began; the mark is 1.25). H2c, declared before it was run, halves the
  steering: 2.32 degrees when braking begins, 0.977, and the pair comes to rest: it passes whole in runs 10 and 11.
- **H3 heavy (4.6 degrees from plain geometry; the mark is 1.5) and H3 light (2.0).** The mark was badly chosen: it
  compares with wheels that do not slip sideways, and the library's tyres do. The sedan ALONE turns on a circle 3 %
  wider than its steering angle gives (7.646 m against 7.418 m), and the tractor alone 3.5 % wider (10.523 m against
  10.166 m). Measured where each unit really turns, the hitch does what geometry says, to 0.15 degrees in every
  run:

  | heavy, road wheels at 20 degrees, 10 km/h | hitch angle | plain geometry | the towing vehicle turns about | geometry from the real turning points |
  |---|---|---|---|---|
  | the joint alone (run 9) | 47.35 | 45.75 | 10.326 m to the side, 0.301 m ahead of its rear axles | 47.46 |
  | standing load (runs 8, 10) | 50.36 | 45.75 | 9.853 m to the side, 0.282 m ahead | 50.50 |
  | force of the tick before, up and down (run 11) | 50.38 | 45.75 | 9.852 m to the side, 0.282 m ahead | 50.52 |
  | whole force of the tick before (run 5) | 40.95 | 45.75 | 10.939 m to the side, 0.130 m behind | 41.04 |

  What moves the towing vehicle's turning point is the trailer: its three axles cannot turn without scrubbing, that
  presses sideways on the hitch, and the tractor's rear axle gives way by about 0.3 m. A real tractor's rear is
  pushed out the same way, though by how much the library's tyre says is not a measurement of any real tyre. So in
  the simulation the semi-trailer cuts a corner about a tenth more than plain geometry: this is recorded as a
  property of the tyres the game has (a slip tyre is out of the design's scope), and the district's result below is
  read with it. In run 5 the wheels answer the sideways force in the same tick and the trailer cuts in LESS than
  plain geometry, which no trailer does: one reason that form is not taken. The light pair is the same in all
  forms (37.30 to 37.42 against 39.43): one axle, nothing scrubs, and the difference is the sedan's own wider
  circle.
- **W1, four marks (the other way 0.0665 and 0.0664 of the push against 0.05; 0.83 and 0.85 s against 0.5).** The
  mark was badly chosen in where the speed is taken: at the height of the centre of mass (1.5 m), where the body's
  roll on its springs shows. A body on FOUR wheels gives the same two numbers there (0.0660 and 0.850 s). At the
  ground under the rear axles, which is what the question was about (the diagnostics, a push to 0.5 m/s and to
  0.1 m/s):

  | wheels | share 1: the other way at most, settled after | share 4 over the wheels: the other way at most, settled after |
  |---|---|---|
  | 4 | 0.2 %, 0.08 s | the same |
  | 6 | 6 % (48 % for the small push), 0.10 to 0.12 s | 0.1 % (1 %), 0.05 s |
  | 8 | 9 % (52 %), 0.35 to 0.53 s, changing direction every tick | 0.1 %, 0.07 s |
  | 10 | 18 % (80 %), never within the second measured | 0.1 % (0.8 %), 0.05 s |
  | 12 | 19 % (73 %), never within the second measured | 1.6 % (12.7 %), 0.07 s |

  So the reading of the library was right in kind and wrong in size (four wheels do not take out four fifths: the
  first three ticks of a 0.5 m/s push are the tyres sliding at their limit, about 0.15 m/s a tick), and the remedy holds:
  with a share of 4 over the unit's wheels a body on six, eight or ten wheels settles as one on four does. Twelve
  wheels on one unit swing once; no unit of the design has more than ten.

**Other things recorded.**

- Reversing (H4): the rate of the hitch angle against geometry, over the geometric rate: heavy 0.098 with the joint
  alone, 0.146 and 0.146 in runs 10 and 11 (the mark is 0.15: passed, by little), light 0.017 to 0.018. The heavy
  pair's difference is the same pushing of the tractor's rear axle as in H3.
- Emergency braking in a curve (H6, no mark on the path): the hitch angle goes from 5.7 to 6.0 degrees and stays
  there; the trailer rolls by 1.0 degree at most; the pair stops in 2.5 s from 50 km/h.
- The same bytes (H7, H9): two runs end with the same bytes, and a run saved and restored at its middle or while
  uncoupled does too, in every form. The state of a tractor alone is 2,095 bytes and with its trailer 4,275; the
  sedan alone 1,903 and with its caravan 3,291. Run 11's form adds the carried force to the state (12 bytes as the
  program keeps it, three numbers; one is needed).
- Coupling again after one tick uncoupled (H9): the hitch gap is 0.06 mm at most and nothing two seconds later; the
  largest speed of a body is 25.6 mm/s (heavy) and 4.0 and 4.3 mm/s (light, runs 10 and 11).
- Cost (H8), eleven runs with other sessions' builders at work beside (the load average was 5 to 6 on 12
  processors the once it was looked at): the tractor alone 1.40 to 1.48 microseconds a tick and with its trailer 2.53 to 2.84; the sedan alone 1.28 to 1.35
  and with its caravan 1.96 to 2.24. The mark is 50. The trailer adds 0.77 to 0.95 of the towing vehicle's own cost
  (heavy) and 0.51 to 0.66 (light); the own dampers and the force given first cost about 0.2 microseconds a tick.
  Not repeated on a quiet machine: the slowest run is 17 times under the mark.

**What the measurement does not show.**

- A slope: the world is flat. Run 11's form follows the hitch's force wherever it comes from; run 10's standing
  load is worked out for flat ground.
- A change of the load on the hitch while coupled (a lift axle raised, a tipping body raised, supports lowered):
  not run. Run 11's form follows it by construction; run 10's would need its statics worked out again at each
  change, and an error of 1 % of the heavy trailer's standing load is a creep of about 0.35 mm/s.
- Anything touching the trailer other than its hitch and the road. Run 11 reads what the hitch did from the
  trailer's whole change of momentum in the step, less gravity; a collision would be read as the hitch's force.
  Today's world holds only the ground.
- The friction limit of a coupled unit's wheel follows its spring alone in runs 4 to 11, not spring and damper as
  in the library. In the braking distances it does not show (heavy from 80 km/h: 41.208 m with the joint alone,
  41.206 m in run 10).
- The own dampers take each wheel's contact as the point of the flat ground under its hard point. A world with
  slopes needs the contact the ray found the tick before.

**What the design takes from it.** A trailer is a second body on the library's joint, with the two additions of
point 3, in run 11's form: the up-and-down force the hitch carried in the tick before is given to both units before
their wheels are worked out, and a coupled unit's dampers are the simulation's own. A vehicle alone is not touched
by either, so the recorded drives of the sedan stay as they are. Each wheel's sideways share is 4 over the wheels of
its unit, for a unit with more than four. The other way out, not measured: the simulation's own copy of the
library's vehicle controller (823 lines, Apache-2.0) with its two stages apart, so that the hitch's force can be
given between them and the dampers stay the library's; it is kept as the way to go if the two forms of dampers ever
show in a drive.

### Added after the review's round 1, written here before it was run (2026-12-07, 19:00Z)

The design's first review (`../round-1.findings.json`) asks two things of this measurement. Its F1: the form the
design took (run 11's) reads what the hitch added in a step from the trailer's change of momentum, so anything else
that touches the trailer in that step is read as the hitch, and today's world holds more than the ground (the
exercises' cones and parked cars, `crates/sim-core/src/exercise.rs:251` to `275`; the other drivers' cars,
`crates/sim-core/src/traffic.rs:880` to `889` and `:1621` to `1637`). The way the design named for that case, the
joint's own impulse, was never run. Its F6: H8 changes the body, the joint and the axles at once, so what one more
axle costs was never measured apart. From here on `hitch_spike.rs` is the program of the runs from 12 on; the program
that ran runs 9 to 11 is kept as `hitch_spike.as-run-11.rs`. `hitch_diag.rs` is not changed.

**What the library keeps of a joint's impulse**, read in `rapier3d-0.36.1/src/dynamics/` (the paths below are under
it):

- `ImpulseJoint::impulses` (`joint/impulse_joint/impulse_joint.rs:23`) holds a number for each direction and each
  turn the joint locks: 0 to 2 the directions, 3 to 5 the turns. The solver writes it once a step, at the end, from
  its rows (`solver/joint_constraint/joint_velocity_constraint.rs:380` to `383`, called at
  `solver/staged_island_solver/worker.rs:872`). The program's one joint is solved by those rows, the scalar ones: a
  joint goes to the wide rows only in a colour of 64 joints or more (`solver/staged_island_solver/joints.rs:348` to
  `363`).
- A row starts every step at nothing (`solver/joint_constraint/joint_constraint_helper.rs:444`) and is not seeded
  from the step before while the warm start for joints is off, which is the library's default and this program's
  (`integration_parameters.rs:429`; `solver/joint_constraint/joint_constraint_builder.rs:139` to `156`). It sums what
  the step's pass with the correction of position and its pass without give it, one of each
  (`solver/staged_island_solver/worker.rs:616` to `637` and `713` to `728`; `integration_parameters.rs:414` and
  `415`). After a step the field is therefore that step's own impulse of each row, in newton seconds.
- A direction's row lies along an axis of the joint's frame on its first body (`joint_constraint_helper.rs:103` and
  `422`): here the towing unit's own axes, since the program gives the joint its two anchors and nothing else
  (`joint/generic_joint.rs:632` to `644` moves a frame only to its body's centre of mass). The solver gives the first
  body the impulse along the row and the second body the opposite (`joint_velocity_constraint.rs:113` to `120`). So
  `impulses[1]` is the impulse of the row along the towing unit's up axis, and the trailer receives minus it.
- Before they are solved, the rows are made orthogonal to each other in the solver's measure of mass, the turns first
  and then the three directions in order (`joint_velocity_constraint.rs:254` to `284` and `355`;
  `joint_constraint_helper.rs:676` to `720`). The row along the road thereby takes on a part c of the row up and
  down, so the joint's whole up-and-down impulse is `impulses[1]` less c times `impulses[2]`, and c exists only inside
  the step. Worked out from this program's lever arms and inertias with the two units in line, c is -0.057 for the
  light pair and -0.033 for the heavy one: `impulses[1]` alone misreads the hitch's up-and-down force by 3 to 6 % of
  its force along the road, which is nothing at a stand.

**The new form**, a value of the switch; nothing else is changed by it:

| switch | what it does |
|---|---|
| HITCH_CARRIED=joint | as HITCH_CARRIED=vertical, except how the force given first is brought up to date after each step: by the joint's own impulse of that step along its up-and-down row, that is minus `impulses[1]` times the upward part of the towing unit's up axis as the step began. The trailer's change of momentum is not read |

Run 12 runs every manoeuvre and mark above, unchanged, with HITCH_CARRIED=joint and HITCH_DAMPERS (and HITCH_DIAG, as
run 11 did), and its marks are set beside run 11's one by one. Run 13 runs the same program with run 11's own
switches, to show that the additions below change none of run 11's numbers (the times apart).

**Two additions**, run in every run whatever the switches:

| # | Manoeuvre | Pass marks |
|---|---|---|
| H10 | each pair standing for 10 s with no input, as H1, with a fixed box under the rear of the trailer's body: 1 m long and 1 m wide, its rear face 0.3 m ahead of the body's rear, its top 20 mm above the body's floor as placed, friction 0.5 as the exercises' obstacles. Run twice, both with HITCH_DAMPERS: with the force given first brought up to date by the trailer's change of momentum (run 11's form), and by the joint's own impulse (HITCH_CARRIED=joint). The box's up-and-down impulse on the trailer in a step is taken as the trailer's change of momentum less gravity, less the joint's own up-and-down impulse. Recorded with each: the speed of either body after the first second; over the last second, the force given first, the box's up-and-down force and the joint's force along the road. The speeds are recorded and not marked: a body that something touches in the step is out of balance when its wheels' friction is worked out, whatever the hitch does (the cause of the creep above). To read them by, recorded once for each pair: the towing vehicle alone, standing 10 s with a box of the same kind under the rear of its own body (0.3 m long, its rear face 0.05 m ahead of the body's rear) | hitch gap never above 5 mm; the run counts only if the box carries, over the last second, at least a tenth of the hitch's standing load; over the last second, the joint's own up-and-down impulse (what the force given first did not cover) is at most 0.05 of the box's. F1 says the momentum form fails the last mark: it gives the box's force first as if it were the hitch's, and the joint takes it back in the step |
| H11 | what axles cost: one unit, the rigid truck of W1 at 24,000 kg, on one steered axle 3.20 m ahead of its centre of mass and one, two, three or four axles 1.30 m apart whose middle is 2.00 m behind it, every one of them driven (these four words added at 19:12Z, before the program was compiled: W1's truck drives no axle, and H3's driving needs one). So two to five axles, with the same load on each group of axles, and nothing else different. Each is timed as H8 times a unit (the release build, 60,000 ticks of H3's driving), five times round in the order two, three, four, five axles; its state is counted as H8 counts it | the unit on five axles stays below 50 microseconds a tick on this machine (H8's mark, on the median of its five times). Recorded: every time, the median for each number of axles, what one more axle adds to a tick (the slope of the four medians by least squares, and the smallest and the largest step between two of them) and to the state |

### Results of the additions after the review's round 1 (runs 12 and 13, 2026-12-07)

Both runs used the copy of identity 38659b7a06ee2856 and the program above, and ended with exit code 0. Run 12 had
HITCH_CARRIED=joint, HITCH_DAMPERS and HITCH_DIAG (`hitch-12.out`); run 13 had run 11's switches, HITCH_CARRIED=vertical,
HITCH_DAMPERS and HITCH_DIAG (`hitch-13.out`). Each took 6 to 9 s to build and under 3 s to run.

**Run 13 against run 11.** The two outputs are the same line for line, the diagnostics included, apart from H8's six
times and the lines the additions print. The additions change none of run 11's numbers.

**Run 12 against run 11, mark by mark.** Both pass 64 marks and fail 7, the same seven: H2b heavy's angle at the onset
above 3 degrees (the run that does not count; H2c counts), H3's difference from plain geometry on both pairs (the
tyres, above) and W1's four (the mark badly chosen, above). Forty-three marks have the same value to the last digit
printed. The twenty-eight that moved:

| mark | run 11 | run 12 | pass mark | verdict, both runs |
|---|---|---|---|---|
| H1 heavy: speed of either body after the first second, mm/s | 0.0120 | 0.0124 | at most 5 | passed |
| H1 heavy: height of body 0 against where it was placed, mm | 0.0199 | 0.0197 | at most 10 | passed |
| H1 heavy: height of body 1 against where it was placed, mm | 0.0048 | 0.0046 | at most 10 | passed |
| H2 heavy: speed from 2 s after slowing below 0.3 m/s, m/s | 0.0042 | 0.0041 | at most 0.01 | passed |
| H2b heavy: hitch angle when braking begins, deg (counts from 0.3) | 4.3514 | 4.3508 | at least 0.3 | passed |
| H2b heavy: the same (counts to 3) | 4.3514 | 4.3508 | at most 3 | failed |
| H3 heavy: hitch gap, largest, mm | 0.1897 | 0.1871 | at most 20 | passed |
| H3 heavy: change of the hitch angle over the last 10 s, deg | 0.0125 | 0.0074 | at most 0.1 | passed |
| H3 heavy: difference from plain geometry, deg | 4.6284 | 4.6379 | at most 1.5 | failed |
| H4 heavy: rate against geometry, root mean square, deg/s | 0.7865 | 0.7857 | at most 1 | passed |
| H4 heavy: the same over the geometric rate's | 0.1455 | 0.1453 | at most 0.15 | passed |
| H5 heavy: hitch gap, largest, mm | 0.1221 | 0.1222 | at most 20 | passed |
| H6 heavy: hitch gap, largest, mm | 0.1250 | 0.1258 | at most 30 | passed |
| H8 heavy: microseconds a tick with its trailer | 2.7181 | 2.7707 | at most 50 | passed |
| H8 heavy: what the trailer adds, over the towing vehicle alone | 0.9114 | 0.9224 | at most 1 | passed |
| H1 light: speed of either body after the first second, mm/s | 0.0038 | 0.0030 | at most 5 | passed |
| H2b light: hitch angle when braking begins, deg (counts from 0.3) | 2.0706 | 2.0707 | at least 0.3 | passed |
| H2b light: the same (counts to 3) | 2.0706 | 2.0707 | at most 3 | passed |
| H3 light: hitch gap, largest, mm | 0.2445 | 0.2460 | at most 20 | passed |
| H3 light: change of the hitch angle over the last 10 s, deg | 0.0079 | 0.0073 | at most 0.1 | passed |
| H3 light: difference from plain geometry, deg | 2.0418 | 2.0427 | at most 1.5 | failed |
| H4 light: hitch gap, largest, mm | 0.1231 | 0.1235 | at most 20 | passed |
| H4 light: turning speed of either body, largest, rad/s | 0.2533 | 0.2534 | at most 2 | passed |
| H4 light: rate against geometry, root mean square, deg/s | 0.1821 | 0.1832 | at most 1 | passed |
| H4 light: the same over the geometric rate's | 0.0180 | 0.0181 | at most 0.15 | passed |
| H5 light: hitch gap, largest, mm | 0.1831 | 0.1228 | at most 20 | passed |
| H8 light: microseconds a tick with its trailer | 2.0540 | 2.1007 | at most 50 | passed |
| H8 light: what the trailer adds, over the towing vehicle alone | 0.5973 | 0.6083 | at most 1 | passed |

Of the numbers only recorded, the braking distances move by 2 mm at most, the hitch angles at the end of H2b to H6
by 0.03 degrees at most, and the bytes of H7 and H8 not at all. The diagnostics move as little at one step a tick.
At four steps a tick, which is not the game's setting (`crates/sim-core/src/world.rs:21` sets one), the heavy pair
standing creeps at 70.8 mm/s against run 11's 61.3, and the towing vehicle alone at 61.3 in every form. There the
joint's field holds the impulse of the last of the four steps only: the rows are built again at each step, from
nothing while the warm start is off, and written back once after all of them
(`solver/joint_constraint/joint_constraint_builder.rs:115` to `156`; the loop of steps at
`solver/staged_island_solver/worker.rs:269` to `729`, the writeback at `872`). The joint's own impulse serves at one
step a tick only.

**H10.** The hitch's standing load is 106,413 N for the heavy pair and 654 N for the light one. Runs 12 and 13 give
the same numbers, since H10 sets its own forms.

| | heavy, run 11's form | heavy, the joint's own impulse | light, run 11's form | light, the joint's own impulse |
|---|---|---|---|---|
| hitch gap, largest, mm (at most 5) | 1.49 | 1.49 | 3.25 | 3.25 |
| the box's force over the hitch's standing load (the run counts from 0.1) | 0.204 | 0.203 | 2.001 | 1.957 |
| the joint's own up-and-down impulse over the box's (at most 0.05) | 1.0003, failed | 0.0001, passed | 1.0000, failed | 0.0000, passed |
| speed of either body after the first second, mm/s (recorded) | 5.39 | 5.36 | 0.99 | 0.57 |
| force given first, upward, N | 136,066 | 114,383 | 2,419 | 1,115 |
| the box's up-and-down force, N | 21,696 | 21,602 | 1,308 | 1,280 |
| the joint's force along the road, N | 1,096 | -1.8 | 185 | 0.005 |

The towing vehicle alone on its box moves at 1.73 mm/s (the tractor) and 0.25 mm/s (the sedan) after the first
second. F1 holds. Run 11's form gives first the hitch's force and the box's together (heavy: 136,066 N, where the
hitch carries 114,383 N and the box 21,696 N): before its wheels act the towing vehicle is pressed down by the box's
force as well as the hitch's, and the joint takes the box's part back in every step. The joint's own impulse gives first what the hitch
carries, and nothing along the road; lifting the trailer's rear onto the box puts more on the hitch (114,383 N against
106,413 N standing), and the form follows it. In both forms the bodies creep while the box touches (5.4 mm/s heavy,
above H1's mark of 5), and so does the towing vehicle alone on a box: a contact that acts in the step leaves a body
out of balance whatever the hitch does. That is a limit of a body on the library's wheels touching something, not of
the hitch.

**H11.** Microseconds a tick:

| axles | run 12, round by round | run 12, median | run 13, median | bytes of the state |
|---|---|---|---|---|
| 2 | 1.312 1.310 1.311 1.305 1.316 | 1.311 | 1.295 | 1,903 |
| 3 | 1.466 1.474 1.472 1.470 1.475 | 1.472 | 1.445 | 2,299 |
| 4 | 1.621 1.626 1.622 1.625 1.617 | 1.622 | 1.603 | 2,695 |
| 5 | 1.757 1.749 1.773 1.781 1.750 | 1.757 | 1.747 | 3,091 |

One more axle adds 0.149 microseconds a tick by least squares in run 12 (0.136 to 0.161 between two medians) and
0.152 in run 13 (0.144 to 0.158), and 396 bytes to the state, exactly. The unit on five axles takes 1.76
microseconds against the mark of 50: passed. The machine is the one of runs 1 to 11 (12 processors), with other
sessions at work; the load average was 2.3 to 3.4 just after the runs.

**What the design takes from it.** The force given first is brought up to date by the joint's own impulse of each
step along its up-and-down row, as in run 12, and not by the trailer's change of momentum. It holds at one step a
tick, and reads the hitch's up-and-down force short by the part c of the row along the road (above).

## 2. Can a long vehicle drive the present district without faults of its outline?

The district (`data/worlds/district.toml`: lanes of 3.25 m, junctions as square boxes, 62 paths through 11
junctions) was laid out for the sedan. Two faults are raised from the outline alone
(`crates/sim-core/src/street.rs`): a corner off the carriageway, and a corner across a solid line between lanes. The
question is which vehicles can take which of the 62 paths with neither.

Method: plain geometry at walking pace, no physics. The middle of the rear axle (of a group of axles, its middle)
follows a straight line, one arc and a straight line; the front follows from the wheelbase; a trailer's axles follow
its hitch as a towed point does. For every path the program searches the arcs a driver could choose (where in the
lane to arrive and to leave, how wide to swing, any radius the steering lock allows) and tests every corner of every
unit, every 5 cm of the way, with the fault engine's own two tests and its own margins (`RoadMap::on_carriageway`,
`RoadMap::locate_along`, the preset's `touch_margin_m`).

Each path gets one of three results per vehicle: clean inside its own lanes; clean, but a corner crosses a broken
line into another lane on the way; no clean way found among those searched (with the smallest overshoot found). The
last is a statement about the search, not a proof that no driver could do it.

| # | Vehicle (targets of the class, grade C) | Pass marks |
|---|---|---|
| DC | calibration of the two tests, before any search: the outline of the sedan is rebuilt from every row of the recorded drives that are driven in the district (position of the centre of mass, heading; the box's middle lies 0.27 m behind the centre of mass) and judged by the program's two tests | on every such drive the program raises the outline faults the simulation recorded for it (off the carriageway, across a solid line), each within 3 ticks of the recorded tick, and no other. If not, the tests are not the engine's and no other row counts |
| D0 | the sedan, as the control of the search: 4.70 by 1.80 m, wheelbase 2.70 m, lock 35 degrees | for every path that a recorded drive takes without an outline fault, the search finds a clean way too (a broken line crossed counts as clean, as it does for the fault engine). If not, the family of ways searched is too narrow and the rows below say less than they seem to. The count of the 62 paths the sedan takes clean is recorded, not assumed |
| D1 | small hatchback: 3.90 by 1.70 m, wheelbase 2.50 m, lock 38 degrees | recorded |
| D2 | delivery van: 5.95 by 2.05 m, wheelbase 3.65 m, lock 40 degrees | recorded |
| D3 | rigid truck: 9.00 by 2.55 m, wheelbase 5.00 m, lock 42 degrees | recorded |
| D4 | tractor unit alone: 6.00 by 2.55 m, wheelbase 3.70 m, lock 45 degrees | recorded |
| D5 | tractor unit with a semi-trailer of 13.60 m (hitch to the middle of its axles 7.70 m) | recorded |
| D6 | the sedan with a caravan (hitch to axle 3.90 m, body 5.20 by 2.30 m) | recorded |

What the result decides: a vehicle is admitted to the district's modes only if every path of the district's route is
clean for it (crossing a broken line allowed), and to free driving in the district only if every path is. A vehicle
that fails is admitted to the training ground only, until the district has corners it can take; that is a change to
the district, not to the vehicle, and it is filed as a task of its own.

### Added after the first run, written here before it was run (2026-12-06, 20:07Z)

A record with no mark (the switch SWEPT_DETAIL): for every path a vehicle takes clean only across a line that is not
solid, the path, how the lane it joins lies to the lane it leaves (metres on, metres to the right) and the way
found. Reason: 8 of the 30 straight paths came out so for the rigid truck and the semi-trailer, and the result
should say why.

### Results (2026-12-06, runs 1 and 2)

`district-1.out` (19:51Z, the program as `swept_path.as-run-1.rs`) and `district-2.out` (20:08Z, with the detail of
the paragraph above; every count the same). Six threads, 6 s.

**DC holds.** On all twelve recorded drives in the district (31,190 rows) the program's two tests raise exactly the
outline faults the simulation recorded, at the same tick (tick 276 off the carriageway in `district-kerb`, tick 359
across a solid line in `district-solid-line`), and no other.

**D0 holds.** The recorded drives take 13 of the 62 paths with no outline fault; the search finds a clean way on
each of them, and on all 62.

| | vehicle | clean in its own lanes | clean across a line that is not solid | no clean way found | the route's 10 paths, in the same three |
|---|---|---|---|---|---|
| D0 | sedan | 62 | 0 | 0 | 10 / 0 / 0 |
| D1 | small hatchback | 62 | 0 | 0 | 10 / 0 / 0 |
| D2 | delivery van | 62 | 0 | 0 | 10 / 0 / 0 |
| D3 | rigid truck | 28 | 33 | 1 | 5 / 5 / 0 |
| D4 | tractor unit alone | 60 | 2 | 0 | 10 / 0 / 0 |
| D5 | tractor unit with a semi-trailer | 22 | 34 | 6 | 4 / 6 / 0 |
| D6 | sedan with a caravan | 60 | 2 | 0 | 10 / 0 / 0 |

No clean way found: the rigid truck on path 19 (Main road to Mill lane, right: 0.56 m over); the semi-trailer on
paths 10 and 11 (Mill lane to West street, left and right: 0.29 and 0.36 m), 16 and 19 (Main road to Mill lane, left
and right: 0.76 and 1.92 m), 33 and 35 (Main road to Cross street, right: 0.36 m each). None is on the route. The
largest angle at the hitch on a clean way is 62 degrees (semi-trailer) and 58 degrees (caravan).

The 8 straight paths that the rigid truck and the semi-trailer take only across a broken line are the four corners
of the ring road, each way (paths 0, 1, 8, 9, 44, 45, 60, 61): the network calls them straight because the road goes
on, and each is a bend of 90 degrees.

**By the rule written above:** all seven can be admitted to the district's route by their outlines; the rigid truck
and the semi-trailer cannot be admitted to free driving in the district as it is laid out.

**Three limits, which the design must carry.**

1. The two tests are the outline's. The judge has other faults that the search does not see: driving more than
   10 m against the direction of the lane the vehicle's middle is on (`crates/sim-core/src/street.rs`, the preset's
   `wrong_way_m`), and entering a junction from a lane that has no path for the turn taken. The clean ways found
   for the long vehicles put the towing vehicle's rear axles up to 3.5 m to the side of the lane's middle on the
   way in or out (the semi-trailer on 34 paths, six of them on the route). Whether such a way is driven without
   one of those faults was not measured.
2. The search is geometry with wheels that do not slip. The hitch measurement shows the simulated semi-trailer cuts
   in about a tenth more (50.4 degrees at the hitch where plain geometry gives 45.7). A path that is clean for D5
   by a small margin may not be clean in the simulation.
3. No clean way found is a statement about the ways searched (one arc between two straight lines), as written
   above.

So the result is a first sieve and not an admission: a vehicle is offered in a mode of the district only with a
recorded drive of that mode's route, by that vehicle in the simulation, that raises no fault. For the hatchback,
the van, the tractor alone and the sedan with a caravan the sieve expects that drive to exist; for the rigid truck
and the semi-trailer it says only that their outlines can pass the route's ten paths.
