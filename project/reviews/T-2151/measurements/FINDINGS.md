# Findings of the hitch measurement, as they came (working notes; the results go into README.md under the marks)

## Run 1, 2026-12-06 19:28Z (`hitch-1.out`; program as run: `hitch_spike.as-run-1.rs`, sha256 be6569a78481292e)

55 marks passed, 11 failed: H1 speed at rest (heavy 35.6 mm/s, light 7.67; mark 5), H2 and H2b heavy "comes to rest"
(55 mm/s; mark 10), H2b heavy's window (4.36 degrees at the braking point; the run counts from 0.3 to 3), H3 angle
against plain geometry (heavy 1.60, light 2.13 degrees; mark 1.5), W1 both marks for 6 and 8 wheels (the other way
6.65 % against 5 %; 0.83 s against 0.5 s). The joint itself held everywhere: the hitch gap never passed 0.25 mm.

## Run 2, 19:36Z (`hitch-2.out`): the same marks, to the digit, plus diagnostics (`hitch_diag.rs`, no marks)

1. THE REAL FAILURE: a coupled pair creeps when it should stand. The towing vehicle alone stands still to
   0.001 mm/s. The pair moves forward at a steady 35.4 mm/s (heavy) or 7.6 mm/s (light) for ever, and at 54.5 or
   7.7 mm/s with the brake held. The joint's warm start changes nothing, the wheels' shares change nothing.
   Cause, read in `ray_cast_vehicle_controller.rs` and checked by arithmetic: the controller applies its springs'
   impulses to its body and then, in the same call, works out its wheels' friction from the body's velocity at each
   contact point (`update_vehicle`: suspension, then `update_friction`). The solver's joint acts later, in the
   step. A unit that carries a hitch load is out of balance at that moment (its springs already carry the load the
   joint has not given yet), so for the wheels it turns about its cross axis, the contact points seem to move along
   the road, and the wheels push against that. Arithmetic for the semi-trailer: its axles carry 21.65 t at a mean
   2.57 m behind its centre of mass, the turn that gives in one tick is 546 kNm / 60 / 523,700 kgm2 = 0.0174 rad/s,
   times 2.0 m to the ground = 34.7 mm/s; measured 35.4.
   The fix must tell the wheels about the hitch's force BEFORE they act. README's list: warm start (tried: no
   change), more solver iterations (cannot help: the cause is before the solver), a hitch held by the simulation's
   own impulses: this one, in its smallest form: the simulation applies the hitch's standing load to both bodies
   before the controllers run and leaves the joint to hold the rest.
2. H3: the trailer follows geometry; the difference is the tyres. The sedan ALONE turns on a circle 3 % wider than
   wheels that do not slip (7.646 m against 7.418 m): the library's tyre takes out a share of the sideways speed a
   tick, so it needs some sideways speed to make a force. From the towing vehicle's real turning centre and the
   point the trailer really turns about, geometry gives the measured hitch angle to 0.12 degrees (heavy 47.46
   against 47.35; light 37.39 against 37.30). Shares counted over the whole combination make it worse (heavy 55.3
   degrees): shares stay by unit.
3. W1 failed for where the speed was taken: at the height of the centre of mass (1.5 m), where the body's roll on
   its springs shows. A body on FOUR wheels gives the same two numbers there (0.0660 the other way, 0.850 s). At
   the ground under the rear axles: share 1: six wheels swing back once (6 % of a 0.5 m/s push, 48 % of a 0.1 m/s
   push), eight change direction every tick for 0.35 to 0.53 s, ten and twelve never settle (0.6 to 0.9 of the
   push, alternating, for the whole second measured); share 4/n: six, eight and ten at most 1 % the other way and
   settled within 0.07 s; twelve one swing of 1.6 % (13 % for the small push), settled within 0.07 s.
   Note: the first three ticks of a 0.5 m/s push are the tyres sliding at their limit (0.13 m/s a tick = 0.8 g).
4. The library's sum for a wheel's sideways impulse (`resolve_single_unilateral`, 808 to 822) uses
   `im1 + iaj.gdot(iaj)`, the square of inertia-inverse times arm, not arm times inertia-inverse times arm; for a
   heavy body that is next to nothing, so each wheel's impulse is about 0.2 x the WHOLE mass x the sideways speed
   at its contact. That is why N wheels take out N fifths.
5. H2b heavy: the 1.5 degree steer for a second gives 4.36 degrees at the hitch, outside the window written for
   the run to count (0.3 to 3). The growth mark passed at that larger angle (0.965 against 1.25), but the run does
   not count as written. An added run with a smaller steer is declared in README.md before it is run.

## Runs 3 to 8 (19:41Z to 19:50Z), the fallbacks

| run | the hitch | dampers of coupled units | marks | what it shows |
|---|---|---|---|---|
| 1, 2 | the library's joint alone | the library's | 55 of 66 | as above (2 adds the diagnostics) |
| 3 | + the standing load given to both bodies before the wheels act (HITCH_PRELOAD) | the library's | 57 of 66 | the creep falls from 35.4 to 0.54 mm/s but does not end; the towing vehicle rides 14.4 mm off with a pitch of -0.30 degrees |
| 4 | the same | this file's own (HITCH_DAMPERS) | 59 of 66 | the pair stands as the vehicle alone does: 0.003 mm/s, heights within 0.002 mm, no pitch |
| 5 | + the hitch's force of the tick before (HITCH_CARRIED) | this file's own | 60 of 66 | stands too (0.014 mm/s after 1 s, 0.002 after 3 s; 0.41 mm/s after 1 s with the brake held); turns differently, see below |
| 6 | the library's joint alone | this file's own | 55 of 66 | the same as run 1: the dampers alone change nothing, so the own dampers are not what cures it |
| 7 | as run 1, with H2c added | the library's | 59 of 71 | H2c: 2.32 degrees when braking begins, growth 0.977; fails only on the creep, as H2 does |
| 8 | as run 4, with H2c added | this file's own | 64 of 71 | H2c passes whole. The seven left: H2b heavy's window, H3 heavy and light, W1's four |

Why run 3 was not enough: an impulse given to a body before `update_vehicle` is read by the library's dampers as a
movement of the body (they take the body's velocity at each wheel in the ray-cast stage, the first thing the call
does). The standing load of 106 kN gives the tractor about -0.24 m/s in one tick, so its dampers answer a fall that
is not happening, every tick. With the dampers worked out before the load is given, from the velocities the last
step left (run 4), nothing false is left for either stage.

What the three ways of telling the wheels do to a turn (steady circle, road wheels at 20 degrees, 10 km/h, heavy):

| | hitch angle | plain geometry | the towing vehicle turns about | geometry from the real turning points |
|---|---|---|---|---|
| joint alone (runs 1, 2) | 47.35 | 45.75 | 10.326 m to the side, 0.301 m ahead of its rear axles | 47.46 |
| standing load, own dampers (4, 8) | 50.36 | 45.75 | 9.853 m to the side, 0.282 m ahead | 50.50 |
| force of the tick before, own dampers (5) | 40.95 | 45.75 | 10.939 m to the side, 0.130 m behind | 41.04 |
| the tractor alone | | | 10.523 m to the side, 0.002 m behind (wheels that do not slip: 10.166 m) | |

In every row geometry from the real turning points gives the measured angle to 0.15 degrees: the hitch does what
geometry says; what differs is where the towing vehicle's tyres let it turn. With the standing load only, the
sideways force at the hitch (the trailer's three axles cannot turn without scrubbing) reaches the tractor's wheels a
tick late, as any outside force on a vehicle alone does, and its rear axle is pushed out by 0.28 m. With the whole
force of the tick before given first, the wheels answer the sideways force in the same tick and hold against it.
The light pair is the same in all three (37.30, 37.38, 37.42 against 39.43): one axle, nothing scrubs.

Reversing (H4 heavy, the rate of the hitch angle against geometry, over the geometric rate): 0.098 joint alone,
0.146 standing load (mark 0.15: passed by a hair), 0.039 force of the tick before. Light: 0.017, 0.018, 0.013.

Time a tick (H8, eight runs, other sessions' builders running beside, load average 5 to 6): the tractor alone 1.41
to 1.46 microseconds, with its trailer 2.53 to 2.84; the sedan alone 1.28 to 1.35, with its caravan 1.96 to 2.24.
The mark is 50. The own dampers and the standing load cost about 0.2 microseconds a tick for the heavy pair.

Not yet tried and owed by README's order: more of the solver's inner iterations (expected: no change, since the
cause is before the solver).

## The district (run 1, 19:51Z, 6 threads, 6 s)

DC holds: on all twelve recorded drives in the district the program's two tests raise exactly the outline faults
the simulation recorded, at the same tick (276 off the carriageway, 359 across a solid line), and no other. D0
holds: the search finds a clean way on every path a recorded drive took clean (13 paths), and on all 62.

| | vehicle | clean in its own lanes | clean across a line that is not solid | no clean way | the route's 10 paths |
|---|---|---|---|---|---|
| D0 | sedan | 62 | 0 | 0 | 10 / 0 / 0 |
| D1 | small hatchback | 62 | 0 | 0 | 10 / 0 / 0 |
| D2 | delivery van | 62 | 0 | 0 | 10 / 0 / 0 |
| D3 | rigid truck | 28 | 33 | 1 | 5 / 5 / 0 |
| D4 | tractor unit alone | 60 | 2 | 0 | 10 / 0 / 0 |
| D5 | tractor unit with a semi-trailer | 22 | 34 | 6 | 4 / 6 / 0 |
| D6 | sedan with a caravan | 60 | 2 | 0 | 10 / 0 / 0 |

By README's rule (the route: every path of the route clean, a broken line crossed allowed; free driving: every
path): all seven can drive the route; the rigid truck (path 19, Main road to Mill lane, right: 0.56 m over) and the
semi-trailer (six paths, 0.29 to 1.92 m over) cannot be offered for free driving in the district as it is.

Two limits of this result. The search is geometry with wheels that do not slip; the hitch measurement shows the
simulated semi-trailer cuts in more than that (50.4 degrees at the hitch where plain geometry gives 45.7), so "clean"
for D5 is a first filter and not proof: a combination is offered on the route only with a recorded drive of the
route in the simulation that raises no outline fault. And 8 of the 30 straight paths need a broken line crossed for
D3 and D5: not yet looked into (which paths, and why a straight path is not clean in its own lane).

## Closed after runs 9 to 11 and district run 2 (20:10Z)

- The solver's counts (README's second fallback): no change at inner counts 4 and 16; four steps a tick is worse
  (70.8 mm/s heavy) and moves even the towing vehicle alone at 61.3 mm/s, the reason `world.rs` gives for one step.
- HITCH_CARRIED=vertical (run 11) is run 10 to the third figure in every manoeuvre, needs no statics kept current,
  and is the form the design takes. HITCH_DAMPERS now follows the coupling (the library's dampers while uncoupled).
- The 8 straight paths that need a broken line crossed are the ring road's four corners, each way: the network calls
  a bend where the road goes on straight.
- New and important for the rules: the judge's wrong-way fault (the vehicle's middle more than 10 m against the
  lane it is on) and wrong lane for the turn are not judged by the search, and the ways found for the long vehicles
  put the tractor up to 3.5 m to the side of its lane. The district result is a sieve; admission needs a recorded
  drive of the vehicle in the simulation with no fault.
- The results are written under the unchanged marks in README.md; `results-table.md` is the table as the script made
  it from hitch-9, hitch-10 and hitch-11.
- Correction to point 3 above: the tyres' sliding takes about 0.15 m/s a tick off a 0.5 m/s push (0.696, 0.398,
  0.107 of the push after ticks one to three), not 0.13.
