# What the runs found

Read after `README.md`, whose parts and marks the numbers here name. Every figure comes from an output in this folder,
named beside it. `results-table.md` holds every mark.

## 1. In short

- **No option passes every mark, and K0-7 failed, so nothing is chosen** (README.md, section 5).
- **Two causes explain every failure of W3.** Neither is a fault of W3's rule.
  - The library's sweep is not exact against a large box (section 2).
  - EN reads a spring's energy before the push that pays for it (section 3).
- With an exact sweep, and EN read otherwise, W3 alone passes every mark. This comes from the diagnostic. It is not a
  result, and it chooses nothing.
- **One thing no mark looks at**: W3 still lifts a wheel that lies along a kerb's face (section 4). It does so with an
  exact sweep too.
- **What holds under every option**: where nothing is raised every tick is today's, bit for bit (FL1 to FL4). Two equal
  runs give equal states, and a restored run goes on the same (SA1, SA2). The costs are far under their marks.

## 2. The library's sweep is not exact

**What was seen.** P5 asks the sweep about one surface, given once as one box and once as several. The two answers were
up to 0.086 m apart. K0-7 asks for a normal on the line from the contact to the wheel's axle. It was 1.9° to 4.4° off.

**How far off it is.** The reference of README.md (the addition of 20:30Z) is worked out in double precision. It agrees
with plain points to 0.008 mm at an edge and 0.024 mm at a face. Against it, on P5's poses (`cast-1`):

| One box, along the kerb by its depth | Off by more than 0.5 mm | Off by more than EPS | The most | The normal, the most | Contacts that are not there |
|---|---|---|---|---|---|
| an edge, 120 x 4 m | 275 of 1,000 | 90 | 12.8 mm | 17.4° | 0 |
| an edge, 40 x 40 m | 181 of 1,000 | 0 | 4.0 mm | 7.4° | 0 |
| an edge, 1.2 x 1.2 m | 0 of 1,000 | 0 | 0.1 mm | 1.5° | 0 |
| a face, 120 x 4 m | 537 of 812 | 349 | 232 mm | 87.6° | 57 |
| a face, 40 x 40 m | 377 of 812 | 161 | 84 mm | 85.0° | 8 |
| a face, 1.2 x 1.2 m | 110 of 812 | 0 | 4.7 mm | 9.8° | 0 |

**Why, from the library's own lines.** The cast moves a lower bound of the distance forward (parry3d 0.31.1,
`src/query/gjk/gjk.rs:701-854`). When its upper bound no longer shrinks, it accepts the lower one, improved once
(`:751-775`). Its comment names a cause: "large support coordinates stop the upper bound from decreasing" (`:761-763`).
The corners of a box tens of metres long are such coordinates, and the table shows the error growing with the box. **The
caller is not told**: every answer with a time above zero has the status `Converged`
(`src/query/shape_cast/shape_cast_support_map_support_map.rs:66-84`).

**What it did to the marks.** It fails K0-7 under every option, P3, P4 and P5. It also fails W3's F1. There, in ticks
133, 134, 137 and 138, the sweep gave an upward part of 1.00, 1.00, 0.81 and 0.74 in place of about 0.04. So W3 took a
face for an edge and lifted the right front wheel to 0.087 m (`cast-1`, its last part). With the reference the face holds
that wheel for 187 wheel-ticks, gives way in none, and lifts it by nothing (`exact-2`).

**What is not enough.** The library's cast against boxes cut to within 0.6 m of the wheel (`near-1`): K0-7 and W3's F1
pass, but W3 fails P3 (0.011 m), P4 (1.50 m and 0.41°) and EN, and P5 fails.

**What would be.** A wheel against a box can be worked out exactly, with one angle to look for at each face. Found by a
golden section of 40 steps, it gives the reference's answer to within 0.004 mm. It takes 0.91 and 0.81 microseconds a
sweep, against the cast's 1.85 and 1.62 (`pace-1`; a whole tick was not timed). What it leaves open:

- it knows boxes only;
- it leaves out a box's upright corners, which are a kerb's ends;
- the program's form takes its sine from the standard library, which the game may not: it has to come from `fmath`, or
  the search has to do without angles;
- it needs its own list of the boxes near a wheel.

## 3. EN is badly read

EN asks that the car's energy never rises by more than 100 J. W3 fails it in 5 of its 9 runs. The worst rise is 621 J, in
E2 at 12 cm.

**In all five the most comes in the tick of the first touch** (`cast-1`, "EN by the tick"). In E2 at 12 cm the cars of
W1 and W3 enter that tick in the same state, bit for bit (`ticks1-1`: one state hash after tick 5). Their energy at it
differs by the springs alone: 21,847 J against 21,213 J. The spring has been pushed in by the tick's travel. The push
that answers it has not acted yet.

**Why.** The plan does not say at which instant a tick's energy is read. This build took the place and the speed that
the tick starts with (README.md, "When and where a quantity is read", 1). The engine moves the body with the speed
that the push leaves. So a tick's place and its speed do not belong to one instant. The plan's arithmetic allows 21 J a
wheel for EPS and about as much for one tick at walking pace. At 15 km/h a tick is 69 mm of travel.

**Read in three ways**, the largest rise in joules over the nine runs (`energy-1`):

| | W1 | W2 | W2n | W3 |
|---|---|---|---|---|
| As EN reads it, the plan's sweep | 1,344 | 1,309 | 621 | 621 |
| From the tick after first touch, the plan's sweep | 1,344 | 1,309 | 92 | 92 |
| The speed halfway through each tick, the plan's sweep | 1,348 | 1,312 | 42 | 42 |
| As EN reads it, the exact sweep | 1,344 | 1,309 | 630 | 630 |
| From the tick after first touch, the exact sweep | 1,344 | 1,309 | 74 | 74 |
| The speed halfway through each tick, the exact sweep | 1,348 | 1,312 | 77 | 77 |

So the two other readings still tell the options apart: W1 and W2 go far over 100 J in each.

## 4. What no mark looks at: a wheel along a face

With the exact sweep W3 passes F1, where the car meets a 12 cm face at 5°. But a wheel that lies along the face, or
nearly, is lifted (`exact-2`, recorded only):

| Run, W3 | The exact sweep | The plan's sweep |
|---|---|---|
| F1 at 2° and 15 km/h | 0.119 m | 0.120 m, and one wheel ends on the kerb |
| pushed straight sideways at 0.5 m/s | 0.118 m | 0.094 m |
| at rest, steered to full lock toward the face | 0.059 m | 0.054 m |

The likely reason, by geometry and not measured: such a wheel reaches past the face with its whole side at once. Swept
down, it then meets the kerb's top first, so the contact is an edge and not a face. The plan foresees it (6.4, "the
face") and asks the spec to state the limit. A tyre scraped along a kerb is an ordinary event of a test, so it may be
worth a mark.

## 5. Expectations that the runs refuted

| What was expected (README.md) | What the runs gave |
|---|---|
| K0-7: the library's normal is right to 1° | 1.9° to 4.4° off, section 2 |
| P3, P4, P5: nothing fails | all three fail, section 2. P4's standing fact fails under W1 and W2 on its own account: their wheels climb the face (310 and 18 wheel-ticks) |
| EN: W1 and W2 fail | W2n and W3 fail too, section 3 |
| F1: W1 and W2 fail, W2n may | W3 fails too, section 2 |
| E5 at 2 km/h: W1 and W2 fail | W2 passes. It lifts the wheel to 0.1199 m, but the wheel's centre never comes past the face |
| F5: W2n fails | W2 fails too: its overlap grows by 0.0036 m. With the exact sweep it passes |
| E2: the kerb costs about 0.5 m/s | 0.284 m/s at 8 cm and 0.324 m/s at 12 cm, under W2n and W3. Both are within the mark |
| From rest the drive cannot mount 8 or 12 cm | W2n and W3 mount both: at tick 30 and at tick 40 |
| K0-5: the Row's ray is about 0.007 m longer than its sweep | 0.0091 m: the body leans 4.94° and not about 4° |
| A face held leaves under 6 mm of overlap (not promised) | 1.6 mm in F1 with the exact sweep, but 6.1 mm at 15° and 3 km/h, and 12.1 mm at 10° and 8 km/h |
| Under full braking the body's front edge is about 0.07 m up (the research note) | 0.038 m at the lowest |
| Under braking the front crosses the kerb's face at about 12 km/h | it never crosses: the body meets the 12 cm block at tick 32 |

The research note's other claims hold (`marks-1`, "the research note's claims"). Today's ray meets the kerb only when the
axle is over its face: 3 mm past it at 3 km/h, 23 mm at 15 km/h. The wheel's force then steps from 4,284 N to 6,666 N. A
tyre is 0.126 m into a face before its ray jumps up (the note: 0.105). A rear wheel that drops off 12 cm is without
contact for 5 ticks.

## 6. Recorded without a mark

### Which kerbs stop the car (`marks-1`: the plan's sweep; coasting unless said)

| | 2.5 cm | 5 cm | 8 cm | 12 cm | 15 cm |
|---|---|---|---|---|---|
| 3 km/h, W1 and W2 | mounts | mounts | mounts | mounts | mounts |
| 3 km/h, W2n and W3 | mounts | stops | stops | stops | stops |
| 5 km/h, W1 and W2 | mounts | mounts | mounts | mounts | stopped by the body |
| 5 km/h, W2n and W3 | mounts | mounts | mounts | stops | stopped by the body |
| from rest, the accelerator fully pressed, all four | not run | not run | mounts | mounts | not run |

At 15 cm the underside of the body is at the kerb's height. At 3 km/h the body touches at tick 38 and a wheel at tick 102.
At 5 km/h the body holds the car and no wheel touches.

At 15 km/h (E2 and E5), 1.5 m past the face, W2n and W3 have lost 1,116 to 1,990 J against the tick before first touch. W1
and W2 have gained 202 to 781 J.

### Leaving out step 7 (`marks-1`, W3 at 12 cm)

| Run | With step 7 | Without |
|---|---|---|
| E1 | stops; pitch −0.18° to 0.50°; the body touches at tick 57 | stops; −0.43° to 0.07°; at tick 46 |
| E2 | costs 0.324 m/s; −0.37° to 2.99° | 0.324 m/s; −0.49° to 2.99° |
| E5, 30°, 15 km/h | costs 0.296 m/s; −0.38° to 1.62°; roll −2.59° to 0.79° | 0.297 m/s; −0.42° to 1.59°; −2.64° to 0.79° |

It changes the pitch and not the speed. In E1 the nose goes down by 0.43° without it and by 0.18° with it: 2.4 times, as
calculated (README.md, 2.3).

### The face under W3

Wheel-ticks the face held, wheel-ticks it gave way, the highest g of a right wheel in metres, and the wheels on the kerb
at the end. `marks-1` has the plan's sweep, `exact-2` the exact one.

| Heading, speed | The plan's sweep | The exact sweep |
|---|---|---|
| 2°, 3 km/h | 130; 0; 0.081; 0 | 231; 0; 0; 0 |
| 2°, 8 km/h | 94; 0; 0.091; 0 | 308; 0; 0; 0 |
| 2°, 15 km/h | 172; 0; 0.120; 1 | 298; 0; 0.119; 0 |
| 5°, 8 km/h (F1) | 121; 0; 0.087; 0 | 187; 0; 0; 0 |
| 5°, 60 km/h | 1; 1; 0.120; 2 | 2; 3; 0.128; 0 |
| 10°, 3 km/h | 161; 0; 0.039; 0 | 165; 0; 0; 0 |
| 10°, 8 km/h | 181; 2; 0.094; 0 | 190; 2; 0.094; 0 |
| 10°, 15 km/h | 78; 4; 0.120; 2 | 23; 2; 0.128; 2 |
| 15°, 3 km/h | 51; 0; 0.030; 0 | 189; 0; 0; 0 |
| 15°, 8 km/h | 0; 0; 0.120; 1 | 89; 1; 0.120; 1 |
| 15°, 15 km/h | 0; 3; 0.120; 4 | 0; 3; 0.129; 4 |
| 20°, 3 km/h | 1; 0; 0.030; 0 | 58; 1; 0.025; 0 |
| 20°, 8 km/h | 0; 0; 0.120; 1 | 0; 1; 0.120; 1 |
| 20°, 15 km/h | 0; 1; 0.120; 4 | 0; 0; 0.128; 4 |

- **The cap.** A face's impulse was at its cap in one wheel-tick of the plan's sweep, 10° and 15 km/h, and left 0.032 m/s
  into the face. With the exact sweep it was so in two, in the same run, and left 0.129 m/s.
- **The overlap.** In F1 at most 0.0021 m, and 0.0016 m with the exact sweep. F4 and F5 keep the 0.0050 m they start with.
- **The inverse mass w** at F1's contact: 0.00152 per kg (calc. 0.0015).
- **Against a face 0.20 m high** the body's side meets it first, at tick 18, and no wheel touches, under every option.

### Strips, the body, dropping off

- N3's strip at 56 km/h is met in all 32 phases under W2, W2n and W3. At 62 km/h they miss it in 2 of 32. Under W1 a front
  wheel is not shortened by 5 mm in 26 of 32, at either speed.
- A 20 cm block: the body meets it at tick 22, no wheel touches, and the front goes 0.7 mm past the face (B1).
- Over a 12 cm kerb at 5 km/h the body's front edge stays 0.029 m clear under W1 and W2. Under W2n and W3 it touches.
- Off a 12 cm top with one side's wheels, g falls 0.081 m in a tick at most under W2, W2n and W3, and 0.120 m under W1.

## 7. Twenty wheels: a calculation, not a measurement

From C6's parts: 20 × (0.918 + 0.138) + 1.92 = **about 23 microseconds a tick** above what the vehicles cost today. It
supposes one raised box under every wheel and plates in every tick. The same sum for C2, two wheels on the Row and two
off it, gives 2.36. The measured difference there is 2.59. **No vehicle but the sedan was measured**, and the figure is
for the library's sweep.

## 8. The harness: what the plan left open, or what a reader should know

1. **A correction taken from the plan's third review.** MG1's and MG2's second control compares the car's recorded pose
   and velocity tick by tick, and not the whole state's hash. The hash holds the slab's own body, so it differs even if the
   car does not. README.md had it so before its frozen copy was made. The first control keeps the hash.
2. `run.sh` starts nothing while the file `HOLD-RUNS` stands beside the copy (exit code 75), or with under 4 GiB of disk
   free (76). No call ended so. This changes no manoeuvre, no recorded quantity and no mark.
3. The sixty ticks in full have tests of their own, `ticks1` to `ticks3`, so that no output grows past what the folder may
   hold. The diagnostic's modes are `cast`, `exact`, `near`, `pace` and `energy`. No mark is read from them.
4. A *recorded* run calls the game's own lines from inside the program in a tick given back to them, to read the turning
   rate right after. SA1's second run of each pair is made the plain way, and the two are equal.
5. The slab's friction of 0 is combined by the smaller of the two, so that the dynamic one slides as the plan's arithmetic
   takes it. Each cost line first drives 2,000 ticks that are not timed.
6. A count of "ticks that differ" counts the last snapshot as one more: 31 of 30 ticks, 181 of 180. SA2 prints its ticks
   counted from 0.
7. First touch is read from the sweep. So W1's EN differs a little between the plan's sweep and the exact one.
8. **The overlap says little once a wheel has climbed.** Its instrument reads the rim at the kerb's height. A wheel that
   stands on the kerb, its lowest point a little below that height, then reads as far past the face as it stands in over
   the kerb. The metres in the recorded face drives are of that kind, and so is W1's 0.136 m in F2 (`ticks2-1`). In the
   tick before that wheel jumps the overlap is true, at 0.126 m, so F2 fails for W1 either way.
9. A tick with plates leaves a plate's handle in the state that a snapshot keeps. SA2 restores such ticks through the
   game's own way and nothing differs. The facts name the real kerb, never a plate (T1, T2, P3, P4).
10. `build-2` built nothing new, since the edit it was to build had been refused.

## 9. What the runs do not say

- Anything of a vehicle other than the sedan, of a raised solid that is not a box, or of a kerb's end or corner.
- What the exact sweep would cost in a whole tick.
- Anything of the live code. The copy is the sedan of 2026-12-09T15:28Z, with four wheels (`ABOUT-THIS-COPY.md`).
- What the friction would do at the true contact. Its impulses stay where the library puts them, as the plan says. By
  calculation, at the first touch of a 12 cm kerb, a braking force then acts 0.12 m from its true line, and a side force
  0.451 m from the true contact (README.md, 2.3).
