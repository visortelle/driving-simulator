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
