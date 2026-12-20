# Plan: T-2107, other drivers change lane where their route needs it (plan 2)

**Task:** [T-2107](http://127.0.0.1:4400/t/T-2107), "Other drivers change lane where their route needs it". Parent [T-2097](http://127.0.0.1:4400/t/T-2097), area sim-traffic, sized m. Round 1 judged size l reasonable, and step 0 records it (section 13).

**Level: key.** By D-0160 (`project/decisions/D-0160.md:114-138`), an area without a level mark is key, and sim-traffic has none (`project/areas.yaml:738`).

**Who plans, reviews and builds.**
- Fable 5.2 at max would write this plan. The brief says it is at its usage limit until 2026-12-14 08:00Z.
- Claude Opus 5.5 at max effort wrote plans 1 and 2 in Fable's place.
- Codex (gpt-6-astra) at max reviewed plan 1 from 14:52Z to 15:30Z: revise, confidence high (`project/reviews/T-2107/plan-1.answer.json`). Codex at max reviews this plan, and then each round of the build.
- Claude Opus 5.5 at max builds.

**The owner's words, 2026-12-12, in the sim-extra session's chat.**
- The question was: "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?" The answer: "For this and nested sessions yes, opus 5.5 max may do it".
- On approvals, the same day: "For now, Implement everything is clear, I'll ask you to run cross-review later. The simulator game is not mission-critical, so we can fix it later."
- So the build ends with the task in review, after its Codex rounds.
- On 2026-12-11 the owner said: if Codex runs out, go on and mark the task not reviewed.

**Base.** Two builds change the same files first, and this plan is written against both, as plan 1 was:
- T-2249, plan `.git/claude-handover-2026-12-06/sim-extra/T-2249/plan-2.md`. It rewrites `room_after` and adds a long-run check of a stand on a junction path. It changes rule 17, Limits and Known gaps on the README.
- T-2250, plan `.git/claude-handover-2026-12-06/sim-extra/T-2250/plan-3.md`. It adds `AtJunction::others_only`, and changes rule 16 and the standoff section of `driving.md`.

**What moved since plan 1.** Every place cited below was read again on 2026-12-12 between 16:40Z and 18:20Z.
- T-2249's build is at its F1. Its F1 tests are in `traffic_tests.rs`, which grew from 4,811 to 5,858 lines. Its evidence folder last wrote `grid-check-F1-e019c6435eb6b019.txt` at 18:03Z.
- T-2250's build has not begun: its folder holds plans and briefs, and no build folder.
- `traffic.rs`, `traffic_map.rs`, `traffic_data.rs`, `lib.rs`, `traffic_replay.rs`, `default.toml` and every page still have plan 1's sums. So every `traffic.rs` line below is the line plan 1 read.
- T-2249's F1 tests add two helpers this plan uses: `Run::driver` (traffic_tests.rs:175-185), which hands out one vehicle's driver values to change, and `Run::place_kind` (:152).
- They also add the check of a stand on a junction path (:277-297, :424-441, about :588-610). No lane change is made on a path, so the two never meet.
- The `traffic_tests.rs` lines plan 1 cited have moved. Plan 1's, then today's:
  - `Checks` 267 → 280, with `after` at 316, the overlap check at 323-347, the band check at 349 and the own walk at 419-445;
  - the large grid 656 → 777; `grid_data` 647 → 761; `explained` 680 → 794;
  - several seeds 697 → 814 (in full 824); the two hours 714 → 833; the cut test 732-776 → 847-892;
  - the arrivals test 1610 → 1725 (its helper 1738); storage order 1706 → 1821; `route_problem` 1741 → 1855;
  - the entries' shares 1806 → 1921; `with_one_lane_cut` 1888 → 2002; the routes' shares 2034 → 2148; the two-lane grid's routes 2126 → 2240; the waiting-line snapshot 2163 → 2277;
  - the driver model 4335 → 4584; `measured_grid` 4534 → 5581; `measured_grid_with` 4578 → 5625; `route_to` 197 → 232.
- Once both builds are handed off, the builder re-reads every cited place by its function's name and records the new lines in its evidence. Where either build changed a function this plan changes, it adapts and says so in the handoff.

**Tree fingerprint.** The command is at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`.
- It read `e019c6435eb6b019` over 170 files at 16:47Z, 17:34Z and 18:03Z. That is the name of T-2249's `manifest-F1-e019c6435eb6b019.txt`: the tree is T-2249's F1.
- Plan 1 read `77c2e6e77aedb995`. Of the files in plan 1's table, only `traffic_tests.rs` has changed.
- The builder's F0 is its own, taken after T-2249 and T-2250.

**sha256 of the files read**, at 18:16Z. Code, data, game and brief paths are under `driving-simulator/`; `docs/`, `project/`, `tools/`, `project-tracker/`, `PROJECT_MANAGEMENT.md` and `.git/` are from the repository's root.

| file | sha256 |
|---|---|
| crates/sim-core/src/traffic.rs (2,209 lines) | c6c15f7e53a5ed2c38ef096c04b32e0423f39e2b253a9ae7964d298752b61c20 |
| crates/sim-core/src/traffic_map.rs (507 lines) | 0cd281d787479010bedbabac30e2a808cba17a89db7d33daf25815fc1ea9a81a |
| crates/sim-core/src/traffic_data.rs | 66950c8f4713e658f856b9b93bdf378355430c2600a138d2a29c34b1ee697331 |
| crates/sim-core/src/traffic_tests.rs (5,858 lines; changed since plan 1) | 322ec6dcc70cd830097bdd7f637a6e0b0805e298b2f25dedbcc4640965dabb17 |
| data/traffic/default.toml | 5539b3b43595395d22433e45922853cb382ec34f48fc25579b8f11dd0d7c604b |
| crates/road-network/src/lib.rs | 3bae1ff4f967fce75fb2b1840c33922073f268246ad42c6a76357fd9934541b9 |
| crates/road-network/src/locate.rs | 5aa3056ae6bdd025e8ad9b78a61a9b703df538c6d1fa085974156cb399902bbf |
| crates/road-network/src/transform.rs | b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248 |
| crates/district-gen/src/lanes.rs | 3d57a63ee21dd9b27c9dcf30be132d303cf4cabca9d956bcf8965023edbd2454 |
| crates/district-gen/src/junctions.rs | ad986e32166f69d199b002257d37d8b93149d1cdba6831c9da985dbbb496578b |
| crates/district-gen/src/extras.rs | d08c38cf4c5020dbd4225afda019be368e560867dd21c7d5f38fc545e28ce568 |
| crates/sim-core/src/street.rs | cbc848b89079f94229c83d0e29b0bbb54ef516a333ca9b7cefcc66a8b0ed9b95 |
| crates/sim-core/src/street_tests.rs | 7a18f45c2e6abc0a66a7f745fe09cc51d1baad6725e783a43df8e6ea553425b6 |
| crates/sim-core/src/lib.rs | 9acdea7c0f9824ffb6427c3ef5a5a7dae520db83542e33ed9a8cbb3ceaede98f |
| crates/sim-core/src/snapshot.rs (new) | b230bcb72349bcbf1e6a7e04f26e97426c7b07f8ef31b9fac230a2c40c4ddb0b |
| crates/sim-core/src/replay.rs (new) | 8803f3c8afe3674deabe32dd5b6eeb33fc858f8a993dc989ad77798cbfae7791 |
| crates/sim-core/src/exercise.rs (new) | e8bb1b3fbe13a5f5305ba695039a47f970111c9e2e6050e81f4e6ea81990f1f1 |
| crates/sim-core/tests/exercise.rs | efc45399019113729257eb8a38cb3eac9e43fbc1bb0be1290ac0541d446064e8 |
| crates/sim-core/tests/traffic_replay.rs | 3d97ae4be66fd7490919d631cd9bec7f68c757158bc3a6406ed5e5344c328f11 |
| crates/sim-core/tests/traffic_map_alone.rs (new) | 920b73d3be74123b5f65cd08809bf45fb5a9653139971a13f3acdb4c6b1751c5 |
| crates/sim-core/tests/traffic_modules.rs (new) | 8219596ab3cc73111877a7d4c6a124adb8524e55fd0d050d357633512c41bb5f |
| crates/sim-core/tests/common/mod.rs (new) | 3842ab3c36ea13ff3da018b9da514e6ed1262701cbbfca793bb71ce7af923be6 |
| data/worlds/district.toml | b2143cf3cb958361c6eeb69a8f4080e93781ac2e04f23a395bf1ff36ef8497ce |
| data/exercises/district.toml (new) | 486c4856edf12312f6a80a43ccd12a55d3b38c56760333cc92459a1542c344ae |
| data/rules/presets/default.toml | b54f5f484d4decaa0d4f14d53ae024e431c82ccbaa21237fa3120dbfc9a56b62 |
| data/rules/countries/generic-right.toml (new) | 4bdd29d6a9a50caaa3ee630f356fcd4a02e63f7eca50ae26c134a76a74b396e8 |
| data/scenarios/district-contact.toml | 8f4cb072d3c2b7c859decbe0becfd38159c0ae2969e0d403653e75c902b75cb7 |
| data/scenarios/district-route-traffic-clean.toml | fb7aef47d464f11c5ac173e30065b0b2f6cf06582187d211ac372e38f7da68c4 |
| game/tests/traffic.gd | f80ab749ab80964e913c27412747d32785dbfe739a5b62deca53ccce06d08340 |
| game/tests/traffic_frames_data.toml | df7cd3ffe164645576e52a590153c3810d167592b3d2d436d64a52aab719b683 |
| game/tests/district.gd | a30bc2c84e9bfe14f0d2d19c3f1b2e6cca1bf985ba5ace25999258fd1f8b464d |
| game/traffic_view.gd | 2554aa7df931d8d1363aa536911d2efaf0bf4d539b35a8df0c8de1e4ef9e3ebf |
| game/vehicle_box.gd | 699da5eef11ff638355c26f7286637c752ae454d5297042811fe5f2b4058930f |
| docs/briefs/slice-4.md (under driving-simulator/) | 5f0969d1b2b5d8e48266e18ff6d81db2a421306697061ea7404dff211bfb3f8d |
| docs/driving-simulator/sim-traffic/README.md | 6371f6929272341bc53f6fd644bbe735ea88d187623d5507801f763e848edbd6 |
| docs/driving-simulator/sim-traffic/driving.md | fc93afeff23b0e2886c6fbe44b0f516ad15c0afce0bafaf533eeca74a61a153c |
| docs/driving-simulator/sim-traffic/routes.md | 1fb7d03e9afd63e8a117021cd96ba27dd246e5a8266dc64101df47aaf15f622f |
| docs/driving-simulator/sim-traffic/checks.md | ae7dd6b21b1377605e803e827aa07436d0253167f985660f7b9474b224480067 |
| docs/driving-simulator/sim-traffic/step-cost.md | 5b4b3e2f4425c50e39a4886b710e923c20e85bc6b319b25faa1a9c5a8420ccf3 |
| docs/driving-simulator/sim-traffic/messages.md | 704ef2a7acc5c8994a64e01568c27ef68619ac72397612a494b1a7f6a02dcd0c |
| docs/driving-simulator/system-model.md | e72f5d7373e0dd4aa5c37036dbb59a93e5623d31e766f017cefd6bfcb57f1915 |
| docs/driving-simulator/modules.md | 8d340d15bfc1dc7ede8c7883035b9ffff3f614635dc85478650afa985da10896 |
| docs/tooling/documentation-rules.md | 993573035a6ab2aec124074bfa82387af5b111bcea8158c8ecda61a285687180 |
| project/tasks/T-2107.md | dc62bb71c92031f875ab7dd8c200c86cbf973de860132f116881d79bf7cd94ac |
| project/work/T-2107.md (changed: entries of 14:51Z and 15:31Z) | 32ce4ab62bdbf3bf76cab39499d30a92d5ebafd31568a460da6638141ac31345 |
| project/decisions/D-0160.md | 0b7f75271ac8ab4cc29a6678a4ddf668ede021ffb32ff0adc16ff2540462edea |
| project/areas.yaml (new) | 53b3d5727a9680475fcfb46e114e4f6f5edb51481909fe96eeaeba999bf89e3e |
| project/module-sizes.yaml | 242ab00a56b22326f686e999f17b003823910ab7c9e17cea4dcf62275e6756b0 |
| project/reviews/T-2151/baseline/README.md | 173fa9ca2b591be2a45ab63489cd3feacec4ce6c1fdc4eb99dad286ab4c08899 |
| project/reviews/T-2151/baseline/added-T-2202/README.md | 081f29ea4c357859212cd8f8282a805faac8a6988eb68d71ae61ee91e6a6bb66 |
| project/reviews/T-2107/plan-1.md (new) | dca09a8d218c27842ed0fb28bf6f2193ec2f62c8d63bc252b82895a102bd267e |
| project/reviews/T-2107/plan-1.answer.json (new) | 0ee4d296215066b5cd48ecd635f0e13530f7560bbc8e299e5246829de6854fa8 |
| PROJECT_MANAGEMENT.md (new) | bf392a0dfb16c3483bc8d7d1732a843cc2a6bf24b481c6e95da526aca92715f5 |
| tools/module-graph.py | 1a9f4b6fe9253b63829d967fb081cd9a85f6dc88fabf599a21bd91fb10dd3dc8 |
| project-tracker/packages/core/src/docshape.ts | 45d360bf3a92faf191fb9a5219d36646d002e4b616061f4b72f0031b93d02a1f |
| .git/…/sim-extra/T-2249/plan-2.md | e836e842bbe149e5f82e0dbe3d4eb4ce6c72da0db77890e30007c283f0e3cd21 |
| .git/…/sim-extra/T-2250/plan-3.md | 3c8c1143e74b46a1308d546ce27cd0b0724c4b62708db9996d2f886f74110fd2 |
| .git/…/sim-extra/T-2107/opus-brief-1.md | f9e8f4ccd89ed59edb1a213ec4e97b2a6d1e71fbc60a04bbbcf1c0025b0629cb |

## Changes since round 1

Round 1's answer has six disagreements, seven missing items and five risks, and 12 of its 38 verified claims did not hold. Each is answered here, with the section that carries the change.

### The six disagreements

**1. High: restore validation was incomplete.** Plan 2 stores less, and checks all of it.
- A change record holds one lane id, `source`, and no cursor (section 6). Places on both runs come from the route and the front's distance to its run's end (section 2).
- `Traffic::check` gains `now`. In this order, it checks (section 6):
  - every driver's five values, finite and positive;
  - `side` is −1 or 1, and `since` is not after the state's tick;
  - no record while the front is on a path;
  - for a begun change, `source < lanes.len()` before any lookup, then a ChangeRun for `(source, side)`, then the front's piece on that ChangeRun's target run;
  - D finite, positive and equal to its formula within 1e-9 m, and `travelled` finite, with 0 ≤ travelled < D + L;
  - the begin place on the stretch both runs share, and the body's length behind the front on target pieces;
  - for a signalling record, a loose step to its side at the end of the front's run;
  - every route a chain, with loose steps only where the table allows them. Today's check bounds indices only (round 1's verified item 23).
- The corruption cases go through the production restore API: `Sim::from_snapshot_on` with 23 named damages, each `SnapshotError::Corrupt` and none a panic (test RC, section 8). Mutant M-check drops the bounds check, and RC then panics.

**2. High: the width had the wrong sign for a left change.** w is now the positive distance between the centre lines.
- w = (|l0| + |l1|)/2. Here l0 and l1 are the target's first and last points' offsets from the source's chord, with `Location::offset`'s sign: positive to the right (locate.rs:23-24, 479, 492).
- The side is their common sign. It must be the side the source pieces name the target on, or the runs get no ChangeRun.
- D = v0·√(6w/a_lat) is then real and positive in both directions.
- T1 changes left (S3, lane 1 to 0, for the left into Mill lane), and T1r changes right (S4, lane 0 to 1, for the right at J(-600)). D1 checks D and the side for both. Mutant M-sign, the signed offset taken as w, turns T1 and D1 red.

**3. Medium: the junction-state precondition was false.** Plan 2 assumes nothing is unset at a redraw. A pass at the step's start, before `Snapshot::of`, handles every missed change (section 4).
- **The effective route is chosen before any decision.** The pass redraws a car that has passed its last start place before the snapshot is taken. So `amber_now`, `junction` and `plan` all read the redrawn route in that step (traffic.rs:322, 1483, 1526).
- **Cached state.** The amber is cleared. The new path's amber is then decided like any amber first seen: the driver goes on only if the amber begins in that very step (:1488-1494). The grant is cleared.
- `stood` and `waiting_since` are kept, and are 0 and None there in any case. `plan` writes them only from a junction decision (:1710-1722), and both need the front within the 3 m stop zone (:1530-1569). A redraw falls at least D + L before the line.
- **Indices.** The route up to the run's last piece keeps its indices, `step` and `s` stay, and the next path keeps its index. Everything after it is new. At a begin, `step` and `s` are mapped through the front's distance to the run's end, and the next path and its signal group are unchanged.
- **Tests.** J1 falls back from signal group B to group A at J(-400), with B's amber cached. J2 puts the car on its last start place to the ulp, and on a tick that crosses it, with the gap open and closed. Mutant M-amber keeps the cached amber and turns J1 red.
- Plan 1's bound x0 ≤ R − decide_m is dropped: it existed only for that precondition.

**4. Medium: cut invariance cannot rest on 1e-12 m.** The claim is withdrawn. The f32 sums round by millimetres on a kilometre, as `ROUNDING_M`'s own comment says (traffic_map.rs:406-410) and the reviewer's 5.249 mm shows.
- The table reads no length sum (section 3). Its eligibility and every value come from the two runs' end points and chords, the crossings' corners, and the end points of pieces with lines.
- A cut keeps all of these, so the table is the same bit for bit however the lanes are cut. The straightness test reads every point, but a cut or densify adds points on the original segments.
- A vehicle's window is worked out from the table and its own numbers, so it is the same bit for bit too.
- Only the vehicle's own place is a sum of link lengths, like every distance the step reads. A 10 cm edge at each end of the window covers it, with the runs' ends up to 5 cm apart. Test D3 holds a run's length along its pieces within 1 cm of its chord.
- New test T3L: a test-written two-lane world with a run of about 1 km, and the same world turned to a diagonal. Each is cut on the source run only, the target only and both at different places, all densified to 1 m.
  - The table and the windows are the same bit for bit across cuts, and a placed car signals, begins and ends on the same ticks.
  - Mutant M-sum, eligibility by length sums within 1 mm as plan 1 had it, must turn T3L red.
- What stays exposed is named (R11): an event triggered where the place crosses a window's edge can move by a tick after a cut.

**5. Medium: the braking bound lacked its preconditions.** The check is now the bound itself, with nothing assumed (section 2).
- Each road user that would follow the changer gets the driver model's acceleration with the changer as its new leader, by its own driver values and its own desired speed. It must be at least minus its own comfortable deceleration.
- The changer behind its new leader is held to the same, by its own values.
- This is MOBIL's safety criterion (Kesting, Treiber and Helbing 2007), with each road user's own b as b_safe. MOBIL's incentive part is not used, since the route decides.
- The changer also begins only at or below its desired speed, which the sideways bound needs.
- T2 gives each car its own T, s0, a and b through `Run::driver`, with a > b among them. It has followers at 1.2 v0, two lane limits and a follower on a path. Mutants M-behind and M-v0 turn T2 and G2 red.

**6. Medium: a distance did not prove one second of signal.** The rule is now a count of ticks kept in the state.
- The car's record holds `since`, the tick its signal began. A change may begin only when now − since ≥ N = ⌈change_signal_s × TICKS_PER_SECOND⌉ = 60.
- The pass sets `since` once the car needs a change, its front is on the source run within `change_within_m` of the line, and it has no record.
- `since` is cleared at a change's end and at a redraw, checked on restore and carried by snapshots.
- The route walk keeps a distance estimate only to decide whether to offer a change at all (section 5). The tick rule decides when it begins.
- Tests: G1 enters the run, G2 drives above v0, and G3 restores during the signal. T1 asserts at least 60 ticks from its signal's start. Mutant M-signal turns them red.

### The seven missing items

- **0. T1's geometry.** T1 asserts the centre crossing w/2 at u = 0.5 + L/(2D) within one tick, u being the front's share of D. It asserts the front across at travelled = D, about 3.1 s at v0. The record ends at travelled ≥ D + L: 3.44 s for a car at speed factor 1.0, up to 3.58 s for a van at 0.85.
- **1. T2's drivers.** Each car's T, s0, a and b are drawn independently through `Run::driver` (traffic_tests.rs:175-185, from T-2249's F1). If T-2249's final code drops that helper, T2 adds it back.
- **2. The real snapshot, replay and take-over.** Test SR, in `traffic_replay.rs`, splits at a tick with one change under way and one signalling, both asserted. Its stretch holds a missed change and an ended change. The restore, new and in place, and the replay's take-over continue tick for tick. Test RC, in `lib.rs`, damages the state through the production restore API (section 8).
- **3. The seeded safety cases.** S1 has two drivers swapping lanes on S4, level and staggered. S2 has two following changes, with the old lane's leader braking after the begin. S3 has a follower on the left path from Cross street into S3. S4 has the player's car coming to that path (section 8).
- **4. The occupancy walk's coordinates.** `body_on` gives each covered link with the rear and front in that link's own metres, unclipped: the route's links first, then the source pieces. `Snapshot::of` registers them as they are, and `covered` clips them, as today (traffic.rs:1217-1236 against 1085-1101). The Checks keep their own walk, extended by the test's own arithmetic. O1 compares the production walk with an expected list across source and target cuts (sections 2, 7 and 8).
- **5. The module contract and the data's date.** The traffic_map contract in `modules.md` names the new table, its functions and `ABREAST_M`, and keeps the compile-alone tests (section 11). The data's header gives the two new values their own date (section 6).
- **6. The registry.** Step 0 sets `size=l`, `depends_on=T-2249,T-2250` and the links, with `lib.rs`, `snapshot.rs` and `traffic_replay.rs` added (section 14).

### The five risks

- **0. The two builds before this one.** Kept as R0, with the places this plan leans on named (section 12).
- **1. A shared walk can hide its own defect.** The overlap check reads the boxes' corners, not the walk. The clear-junction map keeps its own walk. O1 holds the production walk to an independent list (R1).
- **2. The one-lane control measures nothing new.** No cost is claimed for lane changes (section 10), and follow-up F3 measures them.
- **3. Re-recording can hide a regression.** Each drive's first divergence is explained and kept before anything is recorded again (section 9, R3).
- **4. Size and motion.** The 2,500-line gate is counted as soon as the change compiles. The two game checks that need a window are named as not run (R4, R2).

### Verified claims that did not hold

- **3, the sums.** Only the work log had moved. The table above is new.
- **12 and 13, the s* bound and MOBIL.** Disagreement 5: the check is now MOBIL's own, with each road user's b.
- **14, the signed offset.** Disagreement 2.
- **15 and 16, the times and the centre.** Missing item 0. D/v0 = √9.75 = 3.1225 s is the front's sweep, and (D + L)/v0 is the whole change.
- **19, the rounding.** Disagreement 4.
- **21, the junction state.** Disagreement 3.
- **24, the restore checks.** Disagreement 1.
- **25, the signal's time.** Disagreement 6.
- **28, T2's identical drivers.** Missing item 1.
- **29, the replay twin.** Missing item 2.

Round 1's notes on items 18, 20 and 23 are answered too. The network's route rule does not cover loose routes, so the traffic's check proves chains itself. The walk keeps raw and clipped places apart. Its note on item 34 holds: the frame check's 0.9 % is the district's figure only (R5).

### Rulings taken from round 1

- **Size l.** Judged reasonable; step 0 records it.
- **Rule 19.** The reviewer reads rule 19 as allowing the route drawn at arrival to be kept while a fallback is chosen later. So no decision is raised and plan 1's draft brief is dropped. Rule 19's Kept by gains one sentence (section 11). Plan 1's gate R1 is gone.

### Found by the planner since round 1

1. **The snapshot's format.** `Car` gains a field, and `snapshot.rs:10-18` bumps the format whenever the saved layout changes. `FORMAT_VERSION` goes from 11 to 12, with its note. Plan 1 missed it.
2. **The redraw's counters.** Reusing 10 + n would hand the redrawn turn the number that drew the lane beside's turn. On S2, after a missed left at J(-400), it would always give right. Fresh counters 2³¹ + n follow the shares (T4b, M-counter).
3. **The old lane's leader** is followed only until the front is across, at travelled = D, not to the change's end.
4. **Places from the run's end.** The two runs are matched by the distance to their ends, which the route always holds. So the body's walk needs only the road network, and `view`, `vehicles`, `band_excess` and `collider_mismatch` keep their signatures.
5. **The module walls.** The vehicle-free parts go to `traffic_map.rs`. It may not hold the word "extern" (`tests/traffic_modules.rs`), and `traffic_map_alone.rs` gives it `DT` but not `TICKS_PER_SECOND`. So N is worked out in `traffic.rs`.
6. **The test helpers.** `decide`, `explain` and `decisions_as_afresh` take their snapshot after the pass, on a copy of the cars, or they would read another route than the step does.
7. **T-2249's stand check** and lane changes never meet: no change is made on a path, and a change ends before the line.
8. **The drivers on restore.** Their values are checked finite and positive, since the driver model takes √(ab).
9. **The shared stretch.** The window uses the shorter of the two runs' chords and a 10 cm edge, so a changing body never hangs past either run's start or end.

## 1. Is it still needed

Yes, and nothing has delivered any part of it. Round 1 confirmed this reading (its verified items 6 to 8).

- Rule 7 of the traffic's page (README:54) says a driver "never moves into the lane beside".
- The Known gaps line at README:272 is marked T-2107.
- The route walk (`route`, traffic.rs:892-1041) lets a vehicle choose among lanes side by side only at its entry (rule 1, README:44). After that, its candidates are only the lanes the drawn turn's paths lead into (:1019-1029).
- On the district this hides real turns. The district's only entries are the main road's two northbound lanes (`traffic_tests.rs:1926-1931`).
  - A straight path at the signals with left-turn lanes starts only from lane 1 (`junctions.rs:119-121`).
  - So every vehicle that goes straight at J(-400) is in lane 1 on the stretch to J(-500), called S3 below.
  - The left into Mill lane at J(-500) starts from lane 0 (:123). No vehicle from the south ever takes it.
  - Likewise, a vehicle in lane 1 at J(-600) can only turn right (:122).

Test T8 shows both on F1 (section 8).

The brief's line in slice 4 (step 7, `slice-4.md:95-96`) is "a change of lane by other drivers where a route needs it, with a safety check and no overtaking". This plan does exactly that. Pedestrians are the other half of step 7 and stay out.

## 2. The model (brief point 1)

Words used below:
- **Run:** lanes joined end to end, as the route walk follows them (traffic.rs:931-944). Its **last piece** is the lane before the junction.
- **Source** and **target:** the run a driver changes from and the run it changes to.
- **e:** a place's distance to the end of its run, along the route's pieces. For a front: what is left of its piece, plus the pieces up to the run's last.
- **r:** the shorter of the two runs' chords, each the straight line from a run's first point to its last.
- **x:** the same place from the start, x = r − e. Windows are quoted in x.
- **L:** the vehicle's length. **v0:** the higher limit of the two runs, times the driver's speed factor.
- **D:** the change's length. **w:** the distance between the two centre lines.
- **EDGE:** 0.1 m, the margin each window keeps at its ends (section 3).

### When a driver needs another lane

The route says so. A route that needs a change is a loose chain:
- the source run's pieces;
- then the junction path, whose `from` is the target run's last piece, not the source's;
- then the rest.

A driver needs a change while its front is on a lane, and the first junction path after its front starts from a lane other than the route link before it. The target is the run whose last piece is that path's `from`. The ChangeRun that names it (section 3) gives the side.

**When the signal begins.** It begins `change_within_m` before the junction's line, measured as e, or where the run begins if that is nearer.
- The data value is 200 m: version 4, `[gaps]`, grade C.
- Its source line: "chosen for this slice: longer than every run of the district on which a change may be needed (the longest, the 183.5 m between J(-200) and J(-400)), so a driver may change anywhere on them; checked by T3L and the long runs".

Options weighed for the start:
- **From the run's start (no number).** Rejected: on a run of a kilometre, a driver would indicate for a kilometre.
- **From `indicator_m` (40 m).** Rejected: a change needs about D + L + 1 s, about 62 m at 50 km/h (below).
- **A number of its own.** Chosen.

**How long it signals.** The pass at the step's start (section 4) sets the record's `since` to the tick in which the need is first met. A change may begin only once now − since ≥ N = ⌈`change_signal_s` × `TICKS_PER_SECOND`⌉, which is 60 for the data's 1.0 s.
- So at least 60 states show the indicator with the body still in its lane, at any speed and however the car came onto the run.
- `since` is state: saved, restored and checked (section 6).

### How the body moves across

The body follows a smooth step. The lateral offset is y = w·(3u² − 2u³), where:
- w is the distance between the two centre lines, worked out once (section 3), always positive;
- u = travelled / D, the front's share of the change, clamped to [0, 1].

The rear follows the same curve one body length behind: u_rear = (travelled − L) / D, clamped.

The change's length is D = v0·√(6w / `curve_lateral_mps2`).
- The curve's sharpest bend, 6w/D², is at its two ends. At speed v, its sideways acceleration peaks at `curve_lateral_mps2`·(v/v0)².
- That is at most the data's 2.0 m/s² (default.toml:52): a change begins at or below v0, and the driver model never accelerates past the lane's own desired speed, which is at most v0. Braking along the lane adds at most y′·b, about 0.3 m/s², since y′ ≤ 1.5w/D.
- `curve_lateral_mps2` is the number the junction paths already use for the speed a curve allows. No number is added.
- On the district's main road (w = 3.25 m, 50 km/h, speed factor 0.85 to 1.0), D is 36.9 to 43.4 m. D/v0 = √9.75 = 3.12 s is the front's sweep.
- The front is across at travelled = D. The change ends at travelled ≥ D + L, when the rear is across. At v0, that takes 3.44 s for a car at speed factor 1.0, 3.50 s for one at 0.85, 3.51 s for a van at 1.0 and 3.58 s for a van at 0.85.
- The centre, half-way between front and rear, crosses w/2 at u = 0.5 + L/(2D), not at 0.5.

Options weighed for the movement:

| path | new numbers | cost |
|---|---|---|
| smooth step by distance, D from v0 and `curve_lateral_mps2` (chosen) | none | 3.4 to 3.6 s at 50 km/h may look quick beside the player (risk R2) |
| a fixed time, moving across at a steady speed | one, with no source to hand | the heading snaps at both ends |
| a jump into the lane | none | the box crosses 3.25 m in a tick and can overlap |

D depends only on the run and the driver, never on the moment. So whether a change fits is known when the route is drawn (section 5).

### How it chooses a gap

The gap is read from the snapshot (rule 20) and judged by the driver model itself (`idm`, traffic.rs:1446-1466). A change may begin in a step only when all of these hold:

1. **Signalled:** now − since ≥ 60.
2. **Placed:** the front's x is in the vehicle's window (section 3).
3. **Speed:** `queue_speed_mps` (3.0 m/s) ≤ v ≤ v0.
4. **A moving road:** in neither lane does a road user slower than 3.0 m/s have its rear within D + L ahead of the front.
5. **No grant:** `granted` is None.
6. **Ahead:** the changer's own acceleration behind its new leader is at least −b, its own comfortable deceleration.
   - The leader is the one `plan`'s own search (:1625-1667) finds along the route as the change will leave it: the target pieces from the front's place, the junction path, and road users on that path's siblings.
7. **Behind:** every road user that would then be behind the changer's rear, within the 150 m look-ahead, keeps an acceleration of at least minus its own b.
   - Each is judged by its own driver values and its own desired speed there. The changer is its leader, at the gap from its front to the changer's rear along its own route.
   - That covers road users on the target run behind the changer's rear, and those on the junction paths into the target's first piece. It also covers those `coming` to such a path.
   - The player's car counts when it is on those links, or when its approach (`PlayerSeen::approach`) holds such a path. It counts as a vehicle of its size in its place (README rule 19), with the changer's own driver values and desired speed.
8. **Beside:** a road user on the target whose body overlaps the changer's in x fails the test outright.

**Why nothing has to be assumed.** Plan 1 checked gaps against the desired gap s* and argued from it. That needed v ≤ v0 and a ≤ b, and neither holds for every state and data file (round 1). Plan 2 checks the very thing the guarantee is about: the acceleration the change causes.
- So by the driver model, a change never makes a road user brake harder than its own comfortable deceleration.
- In the step of the begin, a follower has not yet seen the changer, so T2 holds the next step to −b − 0.05 m/s².

This is MOBIL's safety criterion (Kesting, Treiber and Helbing 2007), with each road user's own b as its b_safe. MOBIL's incentive part is not used: the route decides when to change.

Options weighed for the gap:

| gap rule | new numbers | cost |
|---|---|---|
| A. MOBIL's safety criterion, each road user's own b as b_safe (chosen) | none | strict: in dense traffic more changes are missed (the long runs count them) |
| B. the desired gap s* both ways (plan 1) | none | proves the bound only at or below v0 and with a ≤ b, which the data does not enforce |
| C. MOBIL with the paper's b_safe of 4 m/s² | one, from motorway studies | a follower may brake past its comfortable deceleration, which looks rough beside a learner |
| D. a fixed gap acceptance: a lead and a lag gap in seconds | two at least | ignores the speed difference: a fast follower closing in passes the test |

**Rule 22 is not touched.** The gap is the changing driver's own check. No road user gives way to it, and nobody's priority is decided between two road users. So it is not a second place that decides priority, which rule 22 of the system model forbids (`system-model.md:250-256`). The page says so in one sentence (section 11).

### How the snapshot places a body on two lanes

One function, `body_on(map, car, length)`, gives every link a body covers as (link, rear, front). Both are metres from that link's start, not clipped: a rear may be negative and a front past the link's end.
- First come the route's links, from the front's back to the rear's, as `covered` and the registration loop walk them today (:1085-1101, :1217-1236).
- Then, for a begun change, the source pieces, from the one under the front back to the one under the rear.
- The source pieces are found by walking back from the source run's last piece through `previous`, by the front's e and by e + L. The network keeps `previous` the mirror of `next` (road-network lib.rs:519-545), and a ChangeRun needs both runs to be plain chains (section 3).

Who reads it:
- `Snapshot::of` registers the values as they are, as its loop does today. So a follower in either lane follows the changer.
- `covered` clips each pair to [0, the link's length], as today, for `band_excess` (:638-672).
- The Checks keep their own walk (traffic_tests.rs:419-445), extended with the source pieces by the test's own arithmetic (section 7).

The box's pose blends the two runs' points at the same e:
- front = the source point at e + (the target point at e − the source point at e) × smooth(u);
- rear = the same at e + L, with smooth(u_rear).

At travelled = 0 the pose is the source's, as before the begin. At D + L it is the target's, as after the end. The box lies along the chord from rear to front, as `centre_of` does today (:1068-1082), so its heading turns a little toward the new lane and back. No `TrafficMap` is needed: D is kept in the record, and the road network gives both runs' points.

### How the leader is found during a change

The driver follows the nearer of two leaders:
- the nearest road user ahead along its route, as today (`plan`, :1625-1670): the target pieces, the junction path, its siblings;
- while travelled < D, the nearest ahead on the source pieces, from the front's e to the source run's end.

The hard room clamp (:339-345, through `Decision::room`) takes both. Lower speeds ahead, crossings and the junction decision read the route as today: the target's.
- From travelled = D the front is across, and only the route's leader counts.
- In the step in which a car begins, both leaders count already.

### What forbids overtaking

- A change is made only toward the lane the route needs. There is no change for its own sake, and none to pass.
- A driver changes at most once on a run, and never back. The rewrite joins the route up again (section 6), and a route drawn again after a miss adds no change on the run it is drawn from (section 4).
- Until its front is across, the driver follows the nearest road user ahead in both lanes. So it cannot pass anyone ahead in either lane. After that it is in the new lane, behind its leader there.
- **Rule A.** A run with a lane the same way on its far side, anywhere along it, is never a target. This keeps two drivers from both sides moving into one middle lane in the same step. No generated world has three lanes each way today.

**Two changes in one step are safe or refused.** Each case was walked against the rules above, and S1 and S2 test them:
- Two drivers in one lane, one behind the other, both changing. The one behind keeps following the one ahead in the old lane, and then sees it in both.
- Two drivers swapping lanes. Each sees the other on its target, where the other is registered on its own lane. So the behind and ahead tests judge one gap the same way from both sides.
- Two drivers level with each other. Both fail the beside test.

## 3. Where lanes may be changed (brief point 2)

**Worked out once.** `TrafficMap::new` (traffic_map.rs:239-389) also works out:
- `run_last`: for each lane, its run's last piece;
- the ChangeRuns: for each run that ends before a junction and each side, at most one, kept by the source's last piece and the side.

Terms: P0 and P1 are the source run's first and last centre-line points, u = (P1 − P0)/|P1 − P0|, and along(Q) = (Q − P0)·u. l(Q) is Q's offset from the source's chord, with `Location::offset`'s sign. Q0 and Q1 are the target's first and last points.

A ChangeRun exists only when all of these hold:
1. **After a junction.** Both runs begin at a junction path's end. So no change is ever made on a run where vehicles enter, and arrivals never meet a changing body.
2. **Named beside.** The source pieces that name a lane the same way on that side (`Side::beyond`, road-network lib.rs:49-64) all name lanes of one run, and at least one does. A cut can leave a median where its neighbour does not name the piece back (`with_one_lane_cut`, traffic_tests.rs:2002), so the others may name none.
3. **Plain chains.** In both runs, each piece but the first has one lane before it, and each but the last one lane after it.
4. **Straight.** Every centre-line point of each run lies within `ABREAST_M` = 0.05 m of its own chord.
5. **Abreast.** |along(Q0)| ≤ `ABREAST_M` and |along(Q1) − |P1 − P0|| ≤ `ABREAST_M`. Both runs start after one junction and end at the next one's line.
6. **Parallel, on its side.** |l(Q0) − l(Q1)| ≤ `ABREAST_M`, and both offsets have the side's sign: positive for right, negative for left.
7. **Rule A.** No target piece names a lane the same way on its far side.
8. **Real.** w = (|l(Q0)| + |l(Q1)|)/2 > 0, and the limit below is positive.

Its values:
- `side`, `target_first`, `target_last` and w;
- r, the shorter of |P1 − P0| and |Q1 − Q0|;
- `limit`, the highest limit (`TrafficMap::limit`) of all the pieces of both runs;
- `forbidden`, the stretches no changing body may cover, as intervals of e measured on the source's chord (e = |P1 − P0| − along):
  - each pedestrian crossing that names a piece of either run, from its four corners (`Crossing::area`, road-network lib.rs:157-162);
  - each source piece whose line toward the target is not `Broken`, from its first and last points. A line that may be crossed only from the other side counts as solid (`Side` and `Line`, road-network lib.rs:41-54; the symmetry check allows one-sided lines, :332-359);
  - merged where they touch within 1e-3 m.

**A cut changes none of it.** Every value comes from points a cut keeps, or properties it copies:
- the runs' end points and the crossings' corners;
- the end points of pieces with lines, which a cut splits at a point both halves share, so merging gives the same stretch;
- the lines themselves, which cut pieces clone (round 1's verified item 17).

So the table is the same bit for bit however the lanes are cut. The straightness test reads every point, but the points a cut or densify adds lie on the original segments to f32 rounding, about 1e-4 m at 1 km. So only a run whose own bend lies within that of 5 cm could flip. A straight road is off by nothing, and a bend by metres.

**Per vehicle.** Pure functions in `traffic_map.rs`, given only numbers: the ChangeRun, L, the speed factor and `curve_lateral_mps2`.
- D = v0·√(6w/a_lat).
- The front may begin at x0 when L + EDGE ≤ x0 ≤ r − D − L − EDGE, and the span [x0 − L − EDGE, x0 + D + L + EDGE] meets no forbidden stretch.
- x_last, the window's largest x0, is the last place a change may begin.

What each bound does:
- **x0 ≥ L + EDGE:** the rear has left the junction path behind, on both runs.
- **x0 ≤ r − D − L − EDGE:** the rear is across before the front comes within EDGE of either run's end.
- **The span:** no part of a changing body is ever over a crossing, or beside a line it may not cross.

So no part of a changing body is ever on a junction path. EDGE covers two things: the runs' ends may lie up to `ABREAST_M` apart, and a run's length along its pieces may exceed its chord. A polyline is never shorter than its chord, and test D3 holds the excess under 1 cm on every ChangeRun of the district and of T3L's worlds. Plan 1's bound at `decide_m` is dropped (section 4).

**The vehicle's own place.** The car's x is r − e, where e is a sum of link lengths along its route. Like every distance the step reads, a cut changes it by the f32 sums' rounding. The window is fixed, so only the tick on which the car crosses a window's edge can move (R11).

**The left-turn lanes.** The approach to the signals at J(-400) has a solid line between lanes 0 and 1 for its last 40 m (`lanes.rs:305-311`; `district.toml`, left-turn lanes of 40 m). That stretch is forbidden. So a driver needing the left-turn lane, or needing to leave it for straight on, changes before the solid line.

**The district's windows**, estimated from `lanes.rs:145` and the district's widths; the builder's tests assert the real ones:
- S2 (J(-200) to J(-400), about 183.5 m, its crossing at about 90 to 94 m, the solid line over its last 40 m):
  - a car at speed factor 1.0: x0 from 4.5 to 42.1 m;
  - a van at 1.0: from 5.5 to 41.1 m;
  - a car at 0.85: from 4.5 to 48.6 m, and again from 98.5 to 102.1 m;
  - a van at 0.85: from 5.5 to 47.6 m, and again from 99.5 to 101.1 m.
- S3 and S4 northbound (about 85.1 m each, no crossing, no solid line):
  - a car at 1.0: from 4.5 to 37.2 m; a van at 1.0: from 5.5 to 36.2 m;
  - a car at 0.85: from 4.5 to 43.7 m; a van at 0.85: from 5.5 to 42.7 m.
- S3 southbound ends in the solid line and is about 85 m long, so no change fits there. The southbound left at J(-400) stays only for drivers already in lane 0 (Limits, section 12).

With the 60-tick signal, the earliest begin is about 12 to 14 m into a run, after a straight path at the desired speed. The last place lies 41 to 49 m before the line.

**Rule 13 (a cut changes nothing).** The table and every window are the same bit for bit, as T3L asserts. A vehicle's e is a sum like every distance the step reads, and T3 and the cut test cover its moments. Section 12 names the one exposure left (R11).

## 4. A driver who cannot change in time (brief point 3)

**The pass.** At the step's start, before `Snapshot::of` (traffic.rs:322), one pass looks at each car alone. It reads nothing of any other road user, so it keeps rule 20. For a car on a lane that needs a change and has not begun one:
- **A miss.** If its x is past x_last, or its window is empty, its route is drawn again (below). Its amber, its grant and its record are cleared, and the report lists it in `missed`.
- **The signal.** Otherwise, if its front is within `change_within_m` of the line and it has no record, the record starts with the side and `since` = now.

Then the snapshot is taken of the cars as the pass left them. So every decision of the step reads the redrawn route: the amber (`amber_now`, :1472), the junction (`junction`, :1514, cached in the snapshot) and the plan.

**The redraw.** The route becomes `route[..step]`, followed by the walk from the front's piece (section 5), with three differences:
- its only candidate is its own lane;
- no lane beside is added on that first run;
- the counters are 8, 9 and 2³¹ + n for the turn at junction n, n counting on from the junctions already passed (the connectors in `route[..step]`).

So the turn at that junction is drawn among its own lane's turns, by the turning shares, from keyed draws no other draw uses. Reusing 10 + n would not do. It would hand the turn the number that drew the lane beside's turn, and on S2, after a missed left at J(-400), that number always lands on right (T4b).

**What it keeps and what it forgets.**
- **The route's indices.** Up to the run's last piece the route is what it was, so `step`, `s` and the next path's index stay. Everything after the next path is new.
- **The amber** is cleared. The new path's amber is then decided like any amber first seen: the driver goes on only if the amber begins in that very step and the other conditions hold (:1488-1494).
  - On the district, a cached "go" could not survive a miss anyway at or under about 1.035·v0 + 1.47 m/s. The redraw falls at least D + L before the line, farther than v·`amber_s`.
  - Clearing it covers every speed.
- **The grant** is cleared: it named the old path's index.
- **`stood` and `waiting_since`** are kept, and are 0 and None there in any case. `plan` writes them only from a junction decision (:1710-1722), and both need the front within the 3 m stop zone (:1530-1569). The redraw falls at least D + L before the line. Both belong to the line across the driver's own lane, which the redraw does not move.

The driver never stops to wait for a gap, and nobody waits for ever because of a change.

Options weighed:

| rule | cost |
|---|---|
| keep the lane, draw the rest again (chosen) | what is driven can differ from what was drawn; round 1 rules that rule 19 allows it |
| wait at the end of the window for a gap | the player standing in the target lane holds the driver for ever; two drivers swapping lanes on S4 (lane 0 to 1 for a right, 1 to 0 for a left at J(-600)) can stand level and block each other for ever; fails acceptance 4 |
| wait, then draw again after a time | the same dependence as the chosen rule, only later, plus a number with no source |

**Rule 19, ruled by round 1.** Rule 19 says: "Who arrives where and when, with which route, vehicle and driver, does not depend on what the player or another road user does" (`system-model.md:232-240`). The reviewer reads it as allowing the route drawn at arrival to be kept while a keyed fallback is chosen later. The arrival records stay as drawn, and every draw stays keyed. So no decision is raised, and rule 19's Kept by gains one sentence (section 11).

**The blocked-lane tests** are T4 and T4b (section 8):
- T4: the player's car stands in S3's inner northbound lane at [1.625, −450.0], facing north, its rear about 39.5 m into S3, just past every window. A driver in lane 1 that needs lane 0 for the left into Mill lane never begins and never falls below 3 m/s. It is redrawn just past x_last and goes straight at J(-500).
- T4b: S2's lane 0 is blocked by standing cars, and a driver in lane 1 needs the left at J(-400). After the miss, its turn is drawn among straight and right by counter 2³¹ + 1.

Each redrawn route equals the walk run in the test from the driver's own lane, with its counters.

## 5. Routes (brief point 4)

`route` (traffic.rs:892-1041) gains four parameters: the junctions already passed, the vehicle's length, its speed factor, and whether it is a redraw (its own lane only, turn counters from 2³¹). `schedule` (:861-890) already draws the kind and the driver before the route, so it passes them in.

The walk changes in four places:
1. **Lanes beside.** After the place filter (draw 8, :958-968), a lane beside is added for each candidate in order, left then right.
   - This happens only on runs after the walk's first. In `schedule` the first run is an entry run, and in a redraw it is the current run.
   - A lane beside is added only where a ChangeRun exists for the candidate's run and side, and its target is not already a candidate.
   - The vehicle's window there must also hold a stretch at least v0·DT long, lying beyond both L + EDGE and the place its signal would end at v0. That place is the signal's start plus v0·`change_signal_s`.
   - The added link is `(candidate, Link::Lane(target_last))`, marked as a step into the lane beside, so the trace drops it (:1031-1040).
   - The stretch is an estimate, made only so that a change is offered where the driver can make it at its desired speed. The tick rule decides when it begins (section 2).
2. **The kinds.** The kinds of turn are collected in path order, as now (:994-1018). The lanes' own paths come first, so their turns are listed first.
3. **The chosen paths.** These are the lanes' own paths of the drawn turn. Only if the lanes' own paths do not offer that turn are the paths of the lanes beside taken. So a change is drawn only for a turn its own lanes do not offer.
   - In the branch after `max_junctions` (:984-993), the best path over all is kept, the lanes' own first when they reach it too.
4. **The trace.** The trace drops marked links. The route then runs from the source run's last piece straight to the junction path: the loose chain of section 2.

What it does to the district:
- **The first two junctions do not change.** On S2, both northbound lanes are already candidates after a straight at J(-200), so the test at traffic_tests.rs:1921 still holds.
- **J(-500), northbound in lane 1:** the left into Mill lane is offered, by a change on S3. Among the turns offered, left is 0.2 / 0.8 = 0.25 and straight 0.75.
- **J(-600), northbound in lane 1:** the left is offered by a change on S4. Among the turns offered, it is 0.5 each, if both are offered there.
- **Vehicles circling back** onto the main road change where their next turn needs it.
- **Networks with one lane each way** are unchanged byte for byte, so the large grid is the control.

**Arrivals stay independent (rule 19, acceptance 3).**
- The schedule (`schedule`, `headway`) reads only keyed draws. Lane changes never touch an `Arrival`.
- No change is made on an entry run, so `room_to_enter` never sees a changing body.
- A redraw changes the vehicle's own route, never its arrival record.
- The table and the windows are the same bit for bit on a cut network, so routes drawn there are the same (`the_arrivals_routes_do_not_depend_on_how_the_lanes_are_cut`, traffic_tests.rs:2047).

**T-2229's helpers change with the class.**
- `route_problem` (traffic_tests.rs:1855-1880) accepts a Lane-then-Connector step where the table holds that loose step and the arrival's own window on it is not empty.
- The share tests at :1921 and :2148 keep their counting. The test at :2240 runs on a grid with two lanes each way and now meets loose chains, which it checks through `route_problem`.
- These are changes of the class, not fits (rule 25). The handoff lists each.

## 6. State, step and restore: the code by file

**`traffic_map.rs`**, vehicle-free, about +260 lines (507 to about 770):
- `run_last`, the ChangeRun table and `ABREAST_M` (section 3);
- the per-vehicle functions: the change's length, the window, x_last, and the smooth step 3u² − 2u³;
- the walk back from a run's last piece to the place at a given e, which `body_on` uses;
- `joined` and `loose_step`, the two tests of a route's chain.

Every function takes the road network, the table and numbers, never a `Car`, a `Driver` or a `Snapshot` (round 1's verified item 36). The file keeps clear of the word "extern" (`tests/traffic_modules.rs`). It keeps clear of `TICKS_PER_SECOND` too, which `traffic_map_alone.rs` does not give it.

**`traffic.rs`**
- **`Car`** (:129-151) gains `lane_change: Option<LaneChange>`:
  - `LaneChange { side: i8, since: u64, begun: Option<Begun> }`;
  - `Begun { source: LaneId, length: f64, travelled: f64 }`, where `source` is the source run's last piece and `length` is D.

  No cursor is kept: the source place follows from the route and e. D is kept because `view` and `vehicles` have the road network and the data, not the table.
- **`StepReport`** (:180-185) gains `began`, `missed` and `cut_short`: (identity, tick) lists, sorted by identity like `gone`. As today, nothing of it is state.
- **`Traffic::lane_changes`**, public, for the tests' checks: (identity, side, travelled if begun), in storage order.
- **The pass** (section 4): a function of one car, called at the start of `step` (:319), before `Snapshot::of`.
- **`plan`** (:1581-1731) also decides, for a signalling car, whether it may begin (section 2). For a car beginning or changing, it takes both leaders. `Decision` (:1434-1442) gains `begin`.
- **`step`** (:319-444), per car, in order:
  - the plan;
  - a begin's rewrite (below);
  - the advance, as now (:353-367), with `travelled` grown by the same distance;
  - the end at travelled ≥ D + L, which clears the record;
  - should the front reach a path while a change is under way, the end too, listed in `cut_short`. It cannot happen from inside a window, and the Checks fail on it.

  It reports `began` with the rest.
- **The rewrite at a begin.**
  - k is the route index of the piece under the rear, and j that of the source run's last piece.
  - The route becomes `route[..k]`, then the target pieces from the one under the rear's e to `target_last`, then `route[j+1..]`.
  - `step` and `s` are mapped through e: they become the target piece and place whose distance to the target's end is the front's e.
  - The next path and its group are unchanged, so a cached amber stays valid. A begin needs no grant, and `stood` and `waiting_since` are 0 and None that far from the line.
  - The jump left behind lies behind the rear and is never walked. The registration walks only the body's length back from the front, and the restore check holds that length on target pieces.
  - Junctions passed stay countable, since only lanes are replaced.
- **`body_on`, `covered`, `centre_of`:** the walk and the blended pose (section 2). `covered` becomes `body_on` clipped, and the registration loop of `Snapshot::of` (:1217-1236) calls `body_on`, so the walk is written once.
- **`indicator`** (:1135-1152), called by `view` at :544: the record's side while there is a record, else the turn within `indicator_m`, as now.
- **`Traffic::check`** (:755-818) gains `now`: `State::check` passes `self.tick` (lib.rs:185), and the tests pass their run's tick. It refuses, in this order:
  1. a driver of a car or of a waiting arrival with a value not finite or not positive;
  2. a record whose `side` is not −1 or 1, or whose `since` is after `now`;
  3. a record on a car whose front is on a path;
  4. for a begun change: `source` not below the number of lanes, checked before any lookup; no ChangeRun for `(source, side)`; a front piece whose run's last piece is not that ChangeRun's `target_last`;
  5. D not finite, not positive, or more than 1e-9 m from v0·√(6w/a_lat);
  6. `travelled` not finite, negative, or at least D + L;
  7. a begin place off the shared stretch: e + travelled + L > r + `ROUNDING_M`;
  8. a body whose length behind the front is not all on target pieces;
  9. a signalling record on a car whose run does not end in a loose step to that side;
  10. a route that is not a chain, from the front on for a car and whole for a waiting arrival. Each step must be joined, or be a loose step Lane(l) → Connector(c), where l is its run's last piece and the table holds a ChangeRun from l whose `target_last` is c's `from`.

  Today's check follows indices, not chains (round 1's verified item 23), and the network's own route rule does not cover loose steps (verified item 18).
- **Test-only helpers.**
  - `decide` (:2059) and `explain` (:2110) apply the pass to a copy of the cars before their snapshot, and `explain` tells the change.
  - `damage` (:2160-2196) gains the 23 cases of test RC.
  - A setter for `since`, and a reader of a car's e, serve J2 and G3.
- **The doc comments** of `route` (:892-900) and of the file's rules say what changed.

**`traffic_data.rs`.** `Gaps` (:41-60) gains `change_within_m` and `change_signal_s`, each with a doc comment. Both join `check`'s list of positive finite values (:142-159).

**`snapshot.rs`.** `FORMAT_VERSION` goes from 11 to 12 (:19), and its note at :10-18 gains "12 a vehicle's lane change, T-2107". If another build has bumped it first, it takes the next number. The replay's own format (replay.rs:32) is not touched, since its layout does not change.

**`lib.rs`.** `State::check` passes `self.tick` to `Traffic::check` (:185). Test RC goes into its test module, beside `a_snapshot_with_traffic_the_data_does_not_fit_is_refused` (:726-765).

**`data/traffic/default.toml`, version 3 to 4.**
- The version note at :37-40 gains: "4: T-2107: change_within_m and change_signal_s, the lane change's distance and signal time."
- `change_within_m = 200.0` goes under `[gaps]`, commented "the signal for a lane change begins this far before the junction's line". Grade C, with the source line of section 2.
- `change_signal_s = 1.0` goes under `[gaps]`, commented "a lane change begins only after its signal has shown this long: the rules preset's signal_min_s". Grade C.
- The header's date sentence (:11-12) gives them their own date: "Date: 2026-11-17, every value but main_per_hour, of 2026-12-08 (T-2229), and change_within_m and change_signal_s, of <the date the builder writes them> (T-2107); the B values checked against their sources 2026-12-07."
- A source bullet joins :30-34: "The lane change's distance and signal time (T-2107): chosen for this slice (grade C), no source. change_signal_s is the rules preset's signal_min_s (data/rules/presets/default.toml:25), held at or above it by test D2; change_within_m is longer than every run of the district on which a change may be needed."
- `curve_lateral_mps2`'s comment (:52) adds: "and the sideways acceleration that sets a lane change's length (T-2107)".

The other drivers are not judged by the fault engine. These numbers make them look right beside the player, who is judged:
- the indicator shown for `signal_min_s` before moving (presets/default.toml:25, "the indicator must show the side this long before moving off, turning or changing lanes");
- only broken lines crossed;
- no change through a junction, which `street.rs:385-388` would not count as a change.

The mirror look has no meaning for them: the gap rule stands in for it.

**`game/tests/traffic_frames_data.toml`.**
- The two fields are added, and its `version` goes from 1 to 2 (:20).
- Its comment at :19 becomes "# 2: the shipped data's version 4 with main_per_hour = 720."
- `exercise.rs:129-161` holds it equal to the shipped data apart from name, version and rate, so that test enforces this.

**`traffic_tests.rs`**, about +1,300 lines:
- the new tests and the Checks (sections 7 and 8);
- `long_run_on` (:672) prints and returns the change counts;
- `decisions_as_afresh` (:3668) applies the pass to a copy of the cars before its snapshot;
- a "Since T-2107:" paragraph in the file header.

**`tests/traffic_replay.rs`.** Test SR, about 150 lines, built on its helpers `new_sim`, `pick`, `Moment` and `assert_same` (:30-109).

**Size.**
- `traffic.rs` holds 2,006 production lines (module-sizes.yaml, measured 2026-12-10). T-2249 and T-2250 add about 20 to 40.
- This build adds about 380 to 480: the pass, the begin's tests, the rewrite, the walk, the restore checks and the route walk's lanes beside. So it may end near 2,410 to 2,520.
- The builder counts with `count()` of `tools/module-graph.py` as soon as the change compiles, before the long runs. It uses a small script file in the evidence folder.
- Above 2,500 lines it stops: D-0096 asks for a split plan. The split it would propose is the route walk (`route`, `schedule`, `headway`, `draw`, `Arrival`, `Driver`) moved unchanged into `traffic_routes.rs` below the step, with what it reads of `Ctx` passed in, as T-2230 moved the map and the data. That is its own plan and review; nothing is split in this build.

## 7. The checks (brief point 5)

`Checks::after` (traffic_tests.rs:316) keeps every check:
- The overlap check (:323-347) reads the boxes' corners from `vehicles`. So it sees the blended poses, and needs nothing new.
- The band check (:349) counts both lanes through `covered`.
- The clear-junction map keeps its own walk (:419-445). For a begun change it adds the source pieces, which the test finds itself: it walks back from the source run's last piece by its own sums of link lengths, never through `body_on`.

New checks after every step, each a failure naming the vehicle in `0x…` form, so that `explained` (:794) prints what it says:
- "vehicle {id:#x} changing lane covers junction path {c}";
- "vehicle {id:#x} changing lane is over the crossing on lane {l}": the box's corners against the crossing's area, by `Footprint::overlaps`;
- "vehicle {id:#x} changing lane is beside a line it may not cross on lane {l}";
- "vehicle {id:#x} began a change its route did not need (to the {side})": the route before the begin must end its run in a loose step, and the side, worked out by the test from the target's points, must match;
- "vehicle {id:#x} began a second change on one run";
- "vehicle {id:#x} passed {other:#x} while changing lane": at the begin, the Checks record the road users ahead of the front within 150 m in both lanes. Until travelled = D, each stays ahead or has left the run;
- "vehicle {id:#x} began changing lane {n} ticks after its signal began, fewer than 60": the signal's start is the first tick the vehicle appears in `lane_changes`;
- "vehicle {id:#x} cut a lane change short at a junction path": any `cut_short`.

**Counting.** The Checks count `began` and `missed`. `long_run_on`'s line adds "{began} lane changes, {missed} missed".
- `long_run_on` returns each seed's figures.
- The district's tests assert that a change began on every seed.
- The large grid asserts that none began. It is the control: one lane each way.

## 8. The tests (brief point 6)

Every test asserts its scene first, as a "scene:" message: the car, its lane, the route's need, the window from the formula, and who is where. "Red on F1" means it fails on F1 with `traffic.rs` untouched, using only the API that exists. The names are proposed, and the builder may adjust them.

**Changes and gaps.**
- **T1, a change into a safe gap** (`a_driver_changes_into_a_safe_gap_where_its_route_needs_the_lane_beside`).
  - Scene: a car placed (`Traffic::place`, traffic.rs:2015-2055) on lane 1 of S3 at x = 2 m and its v0. Its route needs lane 0 for the left into Mill lane; a test helper builds the loose chain, like `route_to` (traffic_tests.rs:232-243).
  - It asserts that:
    - the signal begins in the first step, and the change at least 60 ticks later, inside the window;
    - its centre's offset moves only from lane 1 toward lane 0, and crosses w/2 at u = 0.5 + L/(2D), within one step's travel;
    - the front is across at travelled = D, and the record ends in the step in which travelled first reaches D + L, before the line;
    - the indicator shows left from the signal's start to the record's end;
    - it turns left.
  - It walks both kinds and speed factors 0.85 and 1.0. Red on F1: the route's path jumps 3.25 m at the run's end.
- **T1r, to the right** (`a_driver_changes_to_the_right_as_it_does_to_the_left`). The same on S4, lane 0 to 1, for the right at J(-600). Red on F1.
- **T2, a gap refused behind and ahead** (`a_gap_that_would_brake_a_driver_harder_than_its_comfortable_deceleration_is_refused`).
  - Seeded scenes of the changer with one or two placed cars: in lane 0 ahead or behind, or on the junction path into lane 0.
  - Each car's T, s0, a and b are drawn independently through `Run::driver`, with a > b among them. Speeds reach 1.2 v0. One scene edits `speed_limit_kmh`, so that the two lanes' limits differ.
  - A change begins in a step if and only if the test's own formula says so. The test writes the driver model's acceleration out itself from the placed values, never calling `idm`. A scene within 0.01 m/s² of the bound is drawn again, so rounding never decides.
  - In the step after a begin, every follower's acceleration is at least −b − 0.05 m/s².
  - Mutants M-ahead (the ahead test dropped) and M-behind (a follower judged by the changer's values) turn it red.
- **G1, the signal from the run's entry** (`the_indicator_shows_for_a_second_before_a_change_from_the_run_entered`). A car driving through J(-400) onto S3 with a need: its signal begins in the step its front is first on S3, and its change no fewer than 60 ticks later.
- **G2, too fast** (`a_driver_faster_than_its_desired_speed_does_not_begin_a_change`). A car placed at 1.2 v0, with its signal 60 ticks old: no begin while v > v0, and a redraw if it passes x_last first. Mutant M-v0 drops the speed bound and turns it red.
- **G3, a restore while signalling** (`a_restore_while_signalling_keeps_the_signals_start`). Mid-signal, the traffic and the physics go through postcard. `Traffic::check` passes, and the begin falls on the same tick as in the run not interrupted.
- Mutant M-signal, a change allowed before 60 ticks, turns T1, G1 and G3 red.

**Where, and cuts.**
- **T3, a cut lane** (`a_lane_change_does_not_depend_on_how_the_lanes_are_cut`). The T1 scene on the plain district, on `with_one_lane_cut` of each of S3's lanes, and on seeded cuts with `densify`, as the cut test makes them (:847-892).
  - The same ticks for the signal, the begin and the end; lateral offsets within 1e-4 m; places within 1 cm every 30 ticks. The scene keeps the begin more than 1 m from both window edges.
  - The existing cut test asserts that a change began in its run.
  - Red on F1 (no begin). Mutant M-cut finds the target from the front piece's own `beyond`.
- **T3L, a long diagonal run** (`a_lane_change_does_not_depend_on_how_a_long_diagonal_run_is_cut`).
  - A two-lane world written in the test as district-gen TOML, as `measured_grid` writes one (:5581), with a straight run of about 1 km. Also the same world turned by (0.8, 0.6), by a helper that turns every point field of the `Network`.
  - Each world is cut on the source run only, the target run only, and both at different places, all densified to 1 m.
  - The table and the windows are equal bit for bit across the cuts of one world. A car placed past its signal's start, on a free road and well inside its window, signals, begins and ends on the same ticks.
  - It prints each run's difference between its length along its pieces and its chord, across the cuts. Some difference must exceed 1 mm, so that M-sum is red; if none does, the run is made longer.
  - Neither the signal nor the change starts more than `change_within_m` before the line. That was plan 1's T1b.
- **T7, where** (`no_change_covers_a_crossing_or_a_line_that_may_not_be_crossed`).
  - Cars in lane 0 of S2 needing lane 1 for straight at J(-400), walked over kinds, speed factors and places, before and after the crossing.
  - Every change's span misses the crossing and the solid stretch. One with no window left is redrawn and turns left.
  - Red on F1 (the jump). Mutants M-solid and M-crossing.

**Misses and junctions.**
- **T4, a blocked lane** (`a_driver_that_finds_no_gap_in_time_keeps_its_lane_and_never_waits`), with the scene of section 4.
  - The driver never begins and never falls below 3 m/s.
  - It is redrawn in the first pass after x_last. Its route equals the walk run in the test from its own lane, with n = the junctions passed.
  - Red on F1: the car jumps to the left path. Mutants M-wait (it waits at the window's end) and M-tick (the redraw keyed on the tick).
- **T4b, the redraw's draw** (`a_missed_change_draws_the_turn_again_from_counters_of_its_own`), with the scene of section 4.
  - Over enough identities to hold the shares, straight 0.75 and right 0.25, within three standard errors.
  - Each turn equals the test's own pick from counter 2³¹ + 1.
  - Mutant M-counter (10 + n reused) gives right every time.
- **J1, a fallback across signal groups** (`a_missed_change_forgets_the_amber_of_the_path_it_no_longer_takes`).
  - Scene: a car in S2's lane 1 needs the left at J(-400), whose path is in group B. The player's car stands in lane 0 with its rear in (x_last − L, x_min + D + L]. So every place of the window is blocked, beside or ahead.
  - Group B turns amber while the car is within the 150 m look-ahead and before x_last: on S2, in its last 8 to 15 m of window. So the car caches (B, false), and B is still amber at the miss.
  - At the miss: `missed` lists it, `memory().1` is None, and `next_signal` is group A, which is red then. The car stops at A's line, and enters only on A's green, never on red.
  - `decisions_as_afresh` holds in every step.
  - Red on F1, by `next_signal` and `memory`. Mutant M-amber keeps the cached amber.
- **J2, the last start place** (`a_change_may_begin_at_its_last_place_and_is_redrawn_just_past_it`). With the setter for `since`, the signal is old enough. The car is placed with its e tuned by ulps:
  - at exactly x_last, a change begins if the gap is open, and the car still signals if it is closed;
  - just past x_last, the pass redraws the car before any decision of the step, gap open or closed;
  - a step that carries it across x_last leaves it signalling in that step, and the next pass redraws it before that step's decisions.

**Safety cases, seeded.** Each walks 16 seeds of gaps, speeds and driver values, and asserts that its scene happened. Each holds the overlap check, the follower bound of T2 and the passing check:
- **S1, a swap** (`two_drivers_swapping_lanes_begin_only_where_both_gaps_hold`): on S4, one driver in each lane needs the other's, staggered and level. Level ones never begin; staggered ones begin only where the gap holds for both.
- **S2, following changes** (`a_driver_changing_behind_another_keeps_behind_it_in_both_lanes`): two drivers in one lane both change. A changer's old-lane leader brakes at its comfortable deceleration after the begin; until travelled = D, the changer's front stays behind that leader's rear. Mutant M-source drops the old lane's leader and turns it red.
- **S3, a follower on a path** (`a_vehicle_on_a_path_into_the_new_lane_counts_as_a_follower`): changes from S3's lane 1 to 0, with a vehicle on, or coming to, the left path from Cross street into lane 0.
- **S4, the player coming** (`the_players_car_coming_to_that_path_counts_as_a_follower`): the same with the player's car on Cross street, coming to J(-400) with that left path in its approach.

**The walk.**
- **O1** (`a_changing_body_is_where_its_box_is_on_both_lanes`). For a car mid-change on S3, plain and with each lane cut, the production walk is compared with an expected list. The test works the list out from its own geometry: each link with its rear and front, unclipped. The clipped form is compared with `covered` too.

**State and restore.**
- **T9, a mid-change snapshot** (`a_vehicle_changing_lane_survives_a_snapshot`). Like the waiting-line snapshot test (:2277):
  - run until a car is mid-change;
  - round-trip the traffic and the physics through postcard, and `Traffic::check` passes;
  - ten minutes on, both runs have the same bytes.

  Each of RC's damages is also refused by `Traffic::check` itself, so a failure names the case at the traffic's level.
- **RC, corruption through the restore API** (`a_snapshot_with_a_lane_change_the_state_does_not_fit_is_refused`, in `lib.rs`).
  - The district's free drive with the shipped traffic, its arrivals doubled, the start moved to [1.625, −450.0] facing north, the brake held. The exercise check asks only for finite values (exercise.rs:160-167).
  - It runs to the first tick with a begun change, a signalling one and a waiting arrival, asserted within 20 minutes.
  - Each of 23 damages, applied with `damage` to a restored copy, makes `Sim::from_snapshot_on` give `SnapshotError::Corrupt`, with no panic:
    - the source equal to the number of lanes; the source `u32::MAX`; the source of another run;
    - the side 0; the side 2; the side flipped;
    - the length 0, negative, NaN, and 1 % long;
    - `travelled` negative, NaN, and equal to the length plus L; a begin before its run;
    - `since` one tick ahead; a signal with no need; a signal to the wrong side; a record on a car on a path;
    - a car's time gap NaN; a waiting arrival's speed factor 0;
    - a jump in a car's route ahead of it; a jump in a waiting arrival's route; the body's back off the target.
  - For the first case, a running simulation's `restore` is refused too, and its state stays as it was, as lib.rs:718-720 checks.
  - Mutant M-check drops the bounds check on `source`, and RC panics.
- **SR, the real snapshot, replay and take-over** (`lane_changes_and_missed_changes_come_through_a_snapshot_a_replay_and_a_take_over`, in `traffic_replay.rs`).
  - The district's free drive with its arrivals doubled (`new_sim`, :30-40), its start moved as in RC, the brake held, on three seeds.
  - The split is the first tick with one change begun and one signalling, read from `lane_changes`, asserted within 20 minutes.
  - The stretch after it must hold a miss and an ended change, read from `lane_changes` step by step. A miss is a signalling record gone without a begin, and an end is a begun record gone.
  - Restored into a new simulation and in place, the snapshot drives the stretch to the same state hash, step for step (`assert_same`, :97-109).
  - A replay of the drive from its first key frame reaches every key frame's hash. Some key frame holds a begun change, asserted. A take-over at the first such frame continues step for step like the drive.

**The traffic's rules on two-lane roads (acceptance 3).**
- **T5, storage order.** `the_order_of_storage_changes_no_byte_of_the_state` (:1821). Its scene asserts that some arrival's route needs a change (red on F1), and on F2 that changes began and one was missed. Mutant M-order lets the gap test read cars already written this step.
- **T6, arrivals.** `the_arrivals_do_not_depend_on_the_player` (:1725, its helper :1738) gains a fourth case: the player standing at [1.625, −450.0], facing north, for the whole run. Its arrivals equal case 0's.
  - Scene: case 0 has routes needing a change (red on F1). On F2, changes began in case 0, and changes were missed in case 3.
- **T8, routes** (`routes_use_the_turns_a_lane_beside_offers_by_the_shares`).
  - Over enough arrivals at both entries that the tolerance is three standard errors or more, n stated in the test.
  - At J(-500) and J(-600), among routes reaching them in lane 1, the turns follow the data's shares among the turns offered. Lane 1's own and lane 0's are read from the network, giving 0.25 for the left at J(-500).
  - Every needed change has a window for the arrival's own kind and factor. No change is needed on an entry run.
  - Red on F1: the left shares are 0.
- **D1.** `the_driver_model_is_its_formula_with_the_datas_numbers` (:4584) asserts D = v0·√(6w/`curve_lateral_mps2`) on the ChangeRuns of S3 and S4, finite and positive. It asserts the left side for S3's lane 1 and the right side for S4's lane 0.
- **D2** (`the_lane_change_numbers_are_checked_and_signal_long_enough`). The shipped data's `change_signal_s` is at least the shipped preset's `signal_min_s`. `TrafficConfig::check` refuses zero, negative and non-finite values of both new fields.
- **D3** (`the_runs_a_lane_may_be_changed_on_are_as_long_along_their_lanes_as_their_chords`). On every ChangeRun of the district and of T3L's worlds, each run's length along its pieces is within 1 cm of its chord, and r is the shorter chord. It prints the largest difference.

**Mutants, sixteen in all,** each run once and reverted: M-ahead, M-behind, M-v0, M-cut, M-sum, M-sign, M-wait, M-tick, M-order, M-solid, M-crossing, M-amber, M-signal, M-source, M-check and M-counter.

**F1 and F2.** On F1 the builder adds T1, T1r, T4, T7, T8 and J1, and the parts of T5 and T6 that today's API allows. The rest need the new API, and come with the change on F2.

**The long runs.**
- **The district:** several seeds (:814, in full :824) and the two hours (:833). Changes and misses are counted. Entered and left stay close, since arrivals are unchanged. The slowest may move, but stays within the 900 s limit.
- **The large grid** (:777): the same five lines as F0, figure for figure. Wall time aside, any difference is a finding.
- **New, ignored:** `traffic_keeps_its_rules_on_a_grid_with_two_lanes_each_way`. It uses `measured_grid_with(12, 2)` (:5625) with `grid_data()` (:761), seeds 0x5EED_4031 to 0x5EED_4033, 40 simulated minutes each, in release.
  - Every check holds, and changes began on every seed. Its main roads offer the left only from lane 0 and the right only from the outer lane (junctions.rs:119-123).

## 9. The drives and the game (brief point 7)

**The drives.** These follow T-2249's step 5 (`plan-2.md:390-402`):
- capture into `drives-F0/` and `drives-F2/`, file by file;
- compare paths and faults with `baseline.py`'s `read`;
- then `baseline.py compare` and `added-T-2202/added.py compare`.

The 27 baseline drives have no traffic. Their paths and faults must be equal; only the build id moves (rule 5).

Two drives have traffic, both written by `record_district.rs`:
- `district-contact` (seed 7): north on the main road, into the queue at the red light at Cross street;
- `district-route-traffic-clean` (seed 1): the tour, with the first clean seed counting up from 1.

Both probably change, since S2's traffic now changes lanes.
- Before anything is recorded again, each difference is explained, and the explanation kept in the evidence (`drives-diff.txt`). It names the first tick where the paths part, which vehicle decided differently, and why.
- `drives-F0/` stays as it was.
- Only then is a drive recorded again, and its new inputs are compared with the old ones.
- The clean seed may move from 1, and the handoff says so.

**The game.**
- The headless traffic check (`traffic.gd:22-23`) and the district check (`district.gd:18-19`) run on F0 and F2. Their logs are kept, and they must end `TRAFFIC OK` and `DISTRICT OK`.
- B1's wait was measured at 396 s against `COVERAGE_S = 540` (`traffic.gd:48-55`). `exercise.rs:225-278` holds it to 486 s in the suite.
- If it moves past 486 s, both places are raised with the measurement, its date and the comment's numbers, never by guess.

**The game's drawing does not change.** `traffic_view.gd` and `vehicle_box.gd` place each box at the state's centre and heading and glide between states. A box between two lanes is an ordinary pose, and the indicator field already carries the side.

One margin to watch (risk R5): the frame check bounds a move by speed × ticks + 5 cm (`traffic.gd:239-241`).
- On the district, a changing box's centre moves at most 0.9 % farther than its speed along the lane, with y′ ≤ 1.5w/D. That is the district's figure, not a bound for every data file.
- It stays inside the 5 cm until a frame spans about 25 ticks, and the check prints such a frame as a stall.
- If B ever fails on a change, `view` reports a changing box's speed along its path, v·√(1 + y′²). The check is not widened.

`traffic_frames` and `traffic_pictures` need a window, so they are not run. The handoff says so.

## 10. Performance and security (brief point 8)

**Performance: not claimed** (rule 12).
- The added work per step:
  - for every car, the pass: a look along its own route to the next path;
  - for a signalling car inside its window: the begin's tests, which are a leader search along the new route and a follower search within 150 m over the target run, the paths into it and their `coming` lists;
  - for a changing car: a second registration walk and a second leader walk;
  - at arrival: up to twice the candidates per run.
- `step-cost.md`'s grid has one lane each way. So no driver there changes lane, and its figures still describe it. The page says so (section 11).
- The large grid's and the two-lane grid's wall times are recorded as evidence, not as a cost. Measuring with lane changes is follow-up F3.

**Security.**
- No new message, field, client setting or input. The view's indicator already exists.
- No client can reach the traffic: rule 18, README "Who can reach it".
- No personal data.
- A restored state's records are checked by `Traffic::check` before any use, the lane id first. So a damaged snapshot cannot index past a list, divide by zero or carry a non-finite number (test RC).

## 11. The pages (brief point 9)

Each page gets `track docs touch T-2107 tech <page>`, and the docs lint runs after it (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`). `track check` runs at the end.

**`docs/driving-simulator/sim-traffic/README.md`.** The net change is at most zero by the docs tool's count (docs.size, 20,000):
- **Rule 3 (:47)** becomes:

  > 3. Each vehicle's route is drawn when it arrives. At each junction it takes a turn toward a way out, drawn by the turning shares among the turns its lanes offer, and after six junctions a path nearest a way out. A lane beside its own that it can change into in time offers its turns too. <!-- T-2107 -->

- **Rule 7 (:54)** becomes:

  > 7. A driver keeps to the centre lines of its lanes and junction paths. It moves into the lane beside only where its route needs it, across a broken line, after signalling for 1 s. It moves only into a gap in which no road user would brake harder than its own comfortable deceleration, by the driver model. One that finds no such gap in time keeps its lane and draws the rest of its route again. <!-- T-2107 -->

- **Rule 18 (:65)** becomes:

  > 18. The simulation's view shows a driver's indicator from 40 m before a turn to the turn's end, and toward a lane change from when it is due to its end. It shows its brake lights while it brakes harder than 0.5 m/s² or stands. <!-- T-2107 -->

- **Limits (:85-89).** "They follow their centre lines exactly" gains ", apart from a lane change". One sentence is added:

  > A driver changes lane only toward the lane its route needs, never to pass, and never slows to make a gap; [lane changes](driving.md#lane-changes) gives what it does not do.

- **Counters (:124-131).** The table gains a row:

  > | 2³¹ + n | after a missed lane change, the turn at the route's n-th junction, drawn again among its own lane's turns |

- **What exists (:110):** "version 3" becomes "version 4".
- **What is worked out once (:150-155)** gains:

  > It also keeps, for each run of lanes that ends before a junction, the run beside it on each side into which a lane may be changed. It keeps the distance between their centre lines and the stretches a change may not cover, all from points a cut does not move.

- **One step (:158-169).** After the snapshot's paragraph:

  > Before the snapshot, a vehicle that has passed the last place its lane change could begin keeps its lane, and the rest of its route is drawn again. One that newly needs a change begins to signal. A vehicle changing lane is in the snapshot on both lanes.

  The cut paragraph (:167-169) states its rounding plainly:

  > Every distance a plan reads runs along the lanes joined end to end and ends at a road user's own front or rear, never where a lane begins. So a cut changes nothing but the rounding of the f32 sums, about a millimetre on a kilometre of lanes cut every metre ([rule 13](../system-model.md#the-road-network)). Where a lane may be changed is read from points no cut moves, so a cut does not change it at all.

- **Moved.** The two paragraphs "On the district, …" and "The 900 s belongs …" (:140-147) move to `routes.md`, with the build's figures. The README keeps: "[How arrivals and routes are drawn](routes.md#on-the-district) gives the district's own figures."
- **Known gaps:** the line at :272 is removed. Rule 7 and `driving.md` now state the current state (docs.gap.closed). The open-work block at the page's end is tool-written and is left to `track build`.

**`driving.md`.**
- "In short" becomes: "How one of the other drivers sets its acceleration, whom it gives way to at a junction without lights, how a standoff ends, and how it changes lane."
- A section `### Lane changes` goes at the end of "The detail":

> A driver needs another lane when the next junction path on its route starts from the lane beside its own: its route was drawn that way, as [how routes are drawn](routes.md#the-route) says. A change is planned only where the two lanes run straight and side by side from one junction to the next, neither of them a lane where vehicles enter.
>
> The need is met with a signal 200 m before the junction's line, the data's `change_within_m`, or where the lane begins if that is nearer. The change may start once the indicator has shown for 60 ticks, the data's `change_signal_s` of 1 s on the simulation's clock. That matches the least time the rules preset asks of an indicator.
>
> A change starts only once the whole body has left the junction path behind it, and it ends with the front at least 10 cm before the line. No part of the body may be over a pedestrian crossing, or beside a line that may not be crossed from the driver's side. On the district's main road, the last place a change may start is 41 to 49 m before the line.
>
> It starts only into a gap read from the snapshot and judged by the driver model itself. The driver's own acceleration behind the road user it would follow in the new lane must be no harsher than its comfortable deceleration. So must that of every road user that would then be behind it, each by its own values and its own desired speed.
>
> That covers road users on the paths into the new lane and those coming to them. The player's car counts as a vehicle of its size, with the driver's own values. A road user level with the driver fails the test. The driver must also move at 3 m/s or more and no faster than its desired speed, with nobody slower than 3 m/s within the change's length ahead in either lane.
>
> This is the safety test of the lane-change model MOBIL (Kesting, Treiber and Helbing 2007), with each road user's own comfortable deceleration as the limit. Whether a change is worth it is not asked: the route decides. No number is added, as rule 23 of [the system model](../system-model.md#the-traffic) asks. No road user gives way to the driver, so this is not a second table of who gives way, which rule 22 forbids.
>
> The body follows a smooth step: its offset is w(3u² − 2u³), where w is the distance between the two centre lines and u the share of the change's length the front has travelled. The length is v0·√(6w/2.0) at the data's `curve_lateral_mps2`. Here v0 is the higher limit of the two lanes times the driver's speed factor, which gives 37 to 43 m on the district's main road.
>
> The rear follows a body length behind. At the desired speed the front is across in about 3.1 s, and the whole body in 3.4 to 3.6 s. While it changes, the vehicle is on both lanes: in the snapshot, in its band and in the checks. Until its front is across, it follows the nearer of the two lanes' leaders and keeps 20 cm short of both, so it passes nobody.
>
> A driver that passes the last place its change could start keeps its lane. The rest of its route is drawn again from there among its own lane's turns, by counters no other draw uses, so it never stops to wait for a gap. That happens at the start of the step, before any decision. What the driver remembered of the junction path it no longer takes, an amber or a grant, is forgotten.
>
> No driver slows to make a gap or lets another in. A driver changes only toward the lane its route needs, at most once before each junction and never back. No change is planned on lanes where vehicles enter, on lanes that bend or begin or end apart, or into the middle of three lanes.

**`routes.md`.**
- Under "The route" (:36-51), this bullet goes after the third:

  > - From the second junction on, a lane beside one of those lanes counts too, where the vehicle could change into it in time ([lane changes](driving.md#lane-changes)). Its turns are drawn among the others, but its paths are taken only for a turn the vehicle's own lanes do not offer.

- A short `### A missed lane change` section:

  > A driver that misses a change keeps its lane, and the rest of its route is drawn again from there by the same walk. The walk starts from its own lane alone, with no lane beside on that first stretch. Its turns take counters 2³¹ + n, n counting on from the junctions passed, so the turn drawn again follows the shares among its own lane's turns.

- `### On the district`: the moved paragraphs. The inner-lane sentence and the two-hour figure are checked against the build's runs, and the share of missed changes per seed is added.

**`checks.md`.**
- "After every step" (:31-43) gains the new checks in their plain form:
  - a vehicle changing lane covers only lanes, no crossing and no line it may not cross;
  - a change starts only where its route needs it, toward that lane, at most once before a junction, and at least 60 ticks after its signal began;
  - until its front is across, a vehicle stays behind every road user that was ahead of it in either lane when it began;
  - no change is cut short at a junction path.

  It also gains: "A vehicle changing lane counts on both lanes, in the band check and wherever the checks look for road users."
- The long runs (:61-79): the build's figures with the change counts, the two-lane grid run, and the large grid as the control.
- The walking tests: rows for T1, T1r, T2, T3, T3L, T4, T4b, T5 to T9, J1, J2, G1 to G3, S1 to S4, O1 and D1 to D3, in the page's own form. RC and SR are named with their files.

**`step-cost.md`** (after :27-29):

> The grid has one lane each way, so no driver changes lane in it; the cost of lane changes is not measured.

**`system-model.md`.**
- Rule 19's "Kept by" (:236-240) gains:

  > Its fourth case stands the player in the lane drivers change into: they miss their changes and the arrivals are the same. A driver that misses a change keeps the route it arrived with up to there and draws the rest from counters of its own. What it drives then depends on the gap it did not find, never on another's draw (T-2107).

- Rule 13's "Kept by" (:187-190) gains `a_lane_change_does_not_depend_on_how_the_lanes_are_cut` and `a_lane_change_does_not_depend_on_how_a_long_diagonal_run_is_cut` (`crates/sim-core/src/traffic_tests.rs`).
- Rule 18's "Kept by" (:226-231) gains `lane_changes_and_missed_changes_come_through_a_snapshot_a_replay_and_a_take_over` (`crates/sim-core/tests/traffic_replay.rs`), which carries changes under way and missed through both.

**`modules.md`, the traffic_map contract (:126-142).**
- **Owns** adds: "and where a lane may be changed: the runs of lanes, the ChangeRuns and each vehicle's window, all from the network's geometry (T-2107)".
- **Exposes**, to the crate only, adds: the fields `run_last` and `change_runs` of `TrafficMap`, `ChangeRun` and its fields, `ABREAST_M`, and the functions for a change's length, its window, its last place, its smooth step, the walk back from a run's end, `joined` and `loose_step`.
- **Must never know** adds: "a window takes a vehicle's length and speed factor as numbers, never a vehicle or a driver".
- **How it is replaced** becomes: by another builder that gives the step the same tables, the give-way table with its `conflicts` and the same ChangeRuns, and refuses the same worlds.
- **Depends on** and **Enforced by** stay: `traffic_map_alone.rs` and `traffic_modules.rs`.
- The size table (:54-66) is tool-written from `project/module-sizes.yaml` (:180-187). The builder re-runs `tools/module-graph.py`, updates the rows that moved and the date in the YAML, and lets `track build` write the table.

## 12. What it does not do, and the risks

**Limits.** These are written as Limits in prose, not as Known gaps, since no follow-up is filed:
- no slowing to make a gap, and no courtesy;
- no change for passing;
- no change planned more than one run ahead. This is why the southbound left at J(-400) stays only for lane 0;
- no change on entry runs, on runs that bend, on runs whose lanes begin or end apart, or into the middle of three lanes;
- the fault engine judges no other driver.

**Risks:**
- **R0. The two builds before this one.** T-2249 and T-2250 change code this plan leans on: `room_after` (T-2249) for the amber's room and the junction, the stand check (T-2249) in the Checks, and `AtJunction::others_only` and the grant (T-2250). The builder re-reads their final code, with the registration loop, `plan`'s leader search and `junction`'s memory, before the first edit.
- **R1. A shared walk can hide its own defect.** The overlap check reads the boxes' corners, the clear-junction map keeps its own walk, and O1 holds the production walk to an independent list.
- **R2. The change takes 3.4 to 3.6 s at 50 km/h,** with a sideways peak of 2.0 m/s². Only a window shows whether that looks quick. If it does, a number of its own is a follow-up.
- **R3. The drives.** Re-recording can hide a regression, so each drive's first divergence is explained and kept first (section 9).
- **R4. `traffic.rs` near the 2,500-line trigger.** Counted as soon as the change compiles; above it, the build stops (section 6).
- **R5. The game check's 5 cm slack** on a frame of 25 ticks or more (section 9).
- **R6. The README's budget.** The move to `routes.md` is planned. If T-2249 already moved those paragraphs, the builder trims elsewhere until docs.size is quiet.
- **R7. The two traffic drives change,** and the clean seed may move.
- **R8. B1's first wait moves,** and `COVERAGE_S` may need the measured rise.
- **R9. A driver can stand part-way through a change,** behind a queue that formed after it began, or at a red light when it began late in its window. Both lanes then wait behind it until it moves, and it ends its change before its front reaches the line. That is never for ever, unless the player's car stands ahead, which already holds anyone today.
- **R10. Misses in queues.** With no slowing to merge, queues at the give-way at J(-600) may make many changes miss there. The turns driven then differ from the shares drawn. The long runs count the misses, and the handoff reports the share.
- **R11. The cut's one exposure.** An event triggered where a vehicle's e crosses a window's edge can move by a tick after a cut. The chance is about the sums' difference over the step's travel: for 0.1 mm at 13.9 m/s, about 1 in 2,300 per crossing.
  - On the district, a signal starts on entering a run, and a begin mostly falls at the signal's end, both on ticks no cut moves.
  - The redraw at x_last is triggered by place, but a tick's shift there changes nothing unless a gap opens in that very tick.
  - A failure of a cut test is analysed, never hidden by another seed. If it is a bound met within the rounding, the builder stops and reports it.

## 13. Size, split and follow-ups

**Size l**, as round 1 judged: about 640 to 740 lines of code, 1,450 of tests, data, six pages, four long runs, the drives and two game checks. The core cannot be split. Routes that need changes without the mechanics, or the mechanics without routes, would each leave the traffic worse than now. It stays one build.

**Acceptance amendments.** The builder makes these at step 0, with a log note:
1. "A driver whose route needs another lane signals for at least the data's `change_signal_s`, then moves to it within the data's `change_within_m` before the junction's line, finishing before the line. It moves only into a gap where every road user behind and ahead, by the driver model with its own values, brakes no harder than its own comfortable deceleration (evidence: seeded tests that walk the class)."
2. "No driver overtakes: it changes lane only toward the lane its route needs, at most once before a junction, and until its front is in the new lane it stays behind every road user ahead in either lane; no two vehicles overlap during a change (evidence: the long run's checks, extended to lane changes)."
3. "The traffic's rules hold for lane changes: the arrivals do not depend on them, the order of storage changes nothing, the numbers are in data, and a snapshot, a replay or a take-over with a change under way or due continues like the drive (evidence: the tests of rules 2, 3 and 6 on roads with several lanes, and the snapshot and replay tests with changes)."
4. "A driver who cannot change in time keeps its lane and draws the rest of its route again from counters of its own, among its own lane's turns; nobody waits for a gap (evidence: a test with a blocked lane)."

**Follow-ups, proposed for the owner and not filed** (filing waits for the owner's word):
- **F1. "Other drivers change lane on roads with three lanes or more each way, on bends, and more than one junction ahead."**
  - Why: T-2107's drivers never move into a middle lane. They change only between straight lanes side by side, and only on the run before the turn. A world with such roads draws fewer turns than it allows, as the district's southbound left at Cross street shows.
  - Acceptance: the same four items on a generated world with three lanes and a bend.
- **F2. "Other drivers slow to merge, and a driver lets another in."**
  - Why: a driver that finds no gap goes on and draws another turn. In dense traffic, the turns driven fall short of the shares drawn.
  - Acceptance: the share of missed changes on the district's two-hour run is below a stated figure; no new overlap; the numbers are in data.
- **F3. "The step's cost with lane changes measured."**
  - Why: `step-cost.md` measures a grid with one lane each way, where nobody changes lane.
  - Acceptance: the measurement grid with two lanes each way on its main roads, measured as the page says, with the figures on it.
- **F4, only if the build stops at the 2,500-line gate. "Move the traffic's route walk out of traffic.rs."**
  - Why: D-0096's trigger, with the measured count.
  - Acceptance: the route walk moved unchanged below the step, with its contract and module test; the state hashes of every recorded drive unchanged apart from the build id.

## 14. The runs, in order

**Evidence and conventions.**
- The evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2107/build/`.
- Each file is named with the 16-digit fingerprint of its tree: F0 is before any edit, F1 is with the F1 tests, F2 is final.
- Every output goes to a file, followed by `exit=$?`.
- Every cargo command runs from the repository's root, inside `nix develop`, with `--manifest-path driving-simulator/Cargo.toml`. Before each, `pgrep -fl "cargo|rustc"` must show nothing else.
- Shell loops are script files, not one-liners (the tool shell is zsh).
- If code changes after step 3, every later step runs again.

**0. Before the first edit.**
- The plan's `build` verdict is on the work log (`review.plan`).
- T-2249 and T-2250 are handed off, and no other session is building in `driving-simulator/`.
- `pmset -g batt` shows the charger, or above 50 % at each long run's start. The runs take over an hour together: the large grid alone took 33 minutes on 2026-12-08.
- Every place this plan cites is re-read by function name, and the new lines are recorded (R0).
- Write `manifest-F0.txt` and take F0.
- Set the registry fields:

  ```
  project-tracker/track set T-2107 size=l depends_on=T-2249,T-2250 links.code=driving-simulator/crates/sim-core/src/traffic.rs,driving-simulator/crates/sim-core/src/traffic_map.rs,driving-simulator/crates/sim-core/src/traffic_data.rs,driving-simulator/crates/sim-core/src/lib.rs,driving-simulator/crates/sim-core/src/snapshot.rs,driving-simulator/data/traffic/default.toml,driving-simulator/game/tests/traffic_frames_data.toml links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs,driving-simulator/crates/sim-core/tests/traffic_replay.rs
  ```

  Test RC lives in `lib.rs`, which is in the code links. `traffic.gd`, `exercise.rs` and the scenario files are added if they change.
- Amend the acceptance items (section 13).

**1. Befores, on F0.**
- `cargo test --workspace --no-fail-fast` → `suite-F0.txt`.
- The drives: the baseline's commands (`project/reviews/T-2151/baseline/README.md:23-25`) into `drives-F0/`.
- In release, by each test's doc-comment command with `--release` added: the two hours → `hours-F0.txt`; the large grid → `grid-F0.txt`; several seeds in full → `full-F0.txt`.
- The replay twin (`traffic_replay.rs:197-202`) → `replay-F0.txt`.
- The game's traffic and district checks → `game-traffic-F0.log` and `game-district-F0.log`, with B1's wait.

**2. Tests, on F1** (`traffic.rs` untouched).
- Add T1, T1r, T4, T7, T8 and J1, and the F1 parts of T5 and T6, with their helpers.
- Run them → `red-F1.txt`, with the failing line of each.

**3. The change, on F2** (section 6).
- Write the code. Count `traffic.rs` as soon as it compiles → `size-F2.txt`; above 2,500, stop (section 6).
- Add T1b's successor T3L and the rest: T2, T3, T4b, T9, J2, G1 to G3, S1 to S4, O1, D1 to D3, RC, SR, the Checks, the counts and the two-lane grid run. Update `route_problem` and the T-2229 tests as section 5 says.
- Run all the new and changed tests → `green-F2.txt`.
- Run each of the 16 mutants once and revert it. Record the files' sums before, during and after → `mutants-F2.txt`. The sums after must equal the change's.
- Then:
  - `cargo fmt --all -- --check` → `fmt-F2.txt`;
  - `cargo clippy --workspace --all-targets -- -D warnings` → `clippy-F2.txt`;
  - `cargo test --workspace --no-fail-fast` → `suite-F2.txt`;
  - the final count of `traffic.rs` and `traffic_map.rs` → `size-F2.txt`.

**4. The long runs, on F2, in release.**
- The two hours, the large grid, the two-lane grid and several seeds in full, each to its file. Every check holds.
- The large grid's lines equal F0's.
- The district's figures, compared with F0 seed by seed, with the change and miss counts.
- The wall times.

**5. The drives, on F2.** Section 9, in T-2249's order: capture, compare, explain and keep the explanation, re-record only after explaining, then check every drive.

**6. Replays and the game, on F2.**
- The replay twin → `replay-F2.txt`.
- Both game checks → their logs.
- B1 compared with F0.

**7. The manifest, on F2.**
- Diff `manifest-F2.txt` with F0's.
- Only T-2107's files may differ: the code and data files of the links, `traffic_tests.rs`, `traffic_replay.rs`, any drive recorded again, and, if raised, `traffic.gd` and `exercise.rs`.
- A foreign change means naming the runs that saw it and running them again.

**8. Pages, review and handoff.**
- Make the page changes of section 11, with the docs lint after each page and `track docs touch` for each.
- Update `project/module-sizes.yaml` and run `track build`.
- Run `track check`, and watch for docs.size and docs.gap.closed.
- Run `/track-external-review T-2107`: Codex at max, at most five rounds. Confirmed critical, high or medium correctness findings are fixed, and the steps they touch run again.
- Write the three-part handoff with `--as claude`. It names the evidence, the fingerprints, the rounds, the size, the cut test's measured sum differences and the follow-ups. It says the cross-review that approves the task waits for the owner's word.
- Then set `status=review`. The builder never approves or commits.
