# Plan: T-2107, other drivers change lane where their route needs it (plan 1)

**Task:** [T-2107](http://127.0.0.1:4400/t/T-2107), "Other drivers change lane where their route needs it". Parent [T-2097](http://127.0.0.1:4400/t/T-2097), area sim-traffic, sized m. Section 13 proposes l.

**Level: key.** By D-0160 (`project/decisions/D-0160.md:114-138`), an area without a level mark is key, and sim-traffic has none.

**Who plans, reviews and builds.**
- Fable 5.2 at max would write this plan. It is at its usage limit until 2026-12-14 08:00Z.
- Claude Opus 5.5 at max effort wrote this plan in Fable's place.
- Codex at max reviews the plan, and then each round of the build.
- Claude Opus 5.5 at max builds.

**The owner's words, 2026-12-12, in the sim-extra session's chat.**
- The question was: "May Claude Opus 5.5 at max effort write the plans for the simulator's key tasks while Fable is at its limit, with Codex at max reviewing them?" The answer: "For this and nested sessions yes, opus 5.5 max may do it".
- On approvals, the same day: "For now, Implement everything is clear, I'll ask you to run cross-review later. The simulator game is not mission-critical, so we can fix it later."
- So the build ends with the task in review, after its Codex rounds.
- On 2026-12-11 the owner said: if Codex runs out, go on and mark the task not reviewed.

**Base.** Two builds change the same files first, and this plan is written against both:
- T-2249, plan `.git/claude-handover-2026-12-06/sim-extra/T-2249/plan-2.md`. It rewrites `room_after` and adds a long-run check of a stand on a junction path. It changes rule 17, Limits and Known gaps on the README.
- T-2250, plan `.git/claude-handover-2026-12-06/sim-extra/T-2250/plan-3.md`. It adds `AtJunction::others_only`, and changes rule 16 and the standoff section of `driving.md`.

Every line number below was read on 2026-12-12 between 12:46Z and 14:40Z, before either build. Once both are handed off, the builder re-reads every cited place by its function's name. It records the new line numbers in its evidence. Where either build changed a function this plan changes, the builder adapts and says so in the handoff.

**Tree fingerprint.** The command is at `project/reviews/T-2151/baseline/README.md:16`, run in `driving-simulator/`.
- It read `77c2e6e77aedb995` over 170 files at 13:11Z, 13:40Z and 14:40Z.
- At 12:46Z it read `2cb391fd35cc7ff7`. It moved when another lane edited district-gen's `extras.rs` and `tests.rs`, at about 12:47Z to 12:48Z.
- No traffic file changed. The builder's F0 is its own, taken after T-2249 and T-2250.

**sha256 of the files read** (paths under `driving-simulator/` unless they start otherwise):

| file | sha256 |
|---|---|
| crates/sim-core/src/traffic.rs (2,209 lines) | c6c15f7e53a5ed2c38ef096c04b32e0423f39e2b253a9ae7964d298752b61c20 |
| crates/sim-core/src/traffic_map.rs | 0cd281d787479010bedbabac30e2a808cba17a89db7d33daf25815fc1ea9a81a |
| crates/sim-core/src/traffic_data.rs | 66950c8f4713e658f856b9b93bdf378355430c2600a138d2a29c34b1ee697331 |
| crates/sim-core/src/traffic_tests.rs (4,811 lines) | 7729fe16f7e82a5e18aa6431b296a3407b351a45bdc0d3af14416e3ac8956588 |
| data/traffic/default.toml | 5539b3b43595395d22433e45922853cb382ec34f48fc25579b8f11dd0d7c604b |
| crates/road-network/src/lib.rs | 3bae1ff4f967fce75fb2b1840c33922073f268246ad42c6a76357fd9934541b9 |
| crates/road-network/src/locate.rs | 5aa3056ae6bdd025e8ad9b78a61a9b703df538c6d1fa085974156cb399902bbf |
| crates/road-network/src/transform.rs | b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248 |
| crates/district-gen/src/lanes.rs | 3d57a63ee21dd9b27c9dcf30be132d303cf4cabca9d956bcf8965023edbd2454 |
| crates/district-gen/src/junctions.rs | ad986e32166f69d199b002257d37d8b93149d1cdba6831c9da985dbbb496578b |
| crates/district-gen/src/extras.rs (after the other lane's edit) | d08c38cf4c5020dbd4225afda019be368e560867dd21c7d5f38fc545e28ce568 |
| crates/sim-core/src/street.rs | cbc848b89079f94229c83d0e29b0bbb54ef516a333ca9b7cefcc66a8b0ed9b95 |
| crates/sim-core/src/street_tests.rs | 7a18f45c2e6abc0a66a7f745fe09cc51d1baad6725e783a43df8e6ea553425b6 |
| crates/sim-core/src/lib.rs | 9acdea7c0f9824ffb6427c3ef5a5a7dae520db83542e33ed9a8cbb3ceaede98f |
| crates/sim-core/tests/exercise.rs | efc45399019113729257eb8a38cb3eac9e43fbc1bb0be1290ac0541d446064e8 |
| crates/sim-core/tests/traffic_replay.rs | 3d97ae4be66fd7490919d631cd9bec7f68c757158bc3a6406ed5e5344c328f11 |
| data/worlds/district.toml | b2143cf3cb958361c6eeb69a8f4080e93781ac2e04f23a395bf1ff36ef8497ce |
| data/rules/presets/default.toml | b54f5f484d4decaa0d4f14d53ae024e431c82ccbaa21237fa3120dbfc9a56b62 |
| data/scenarios/district-contact.toml | 8f4cb072d3c2b7c859decbe0becfd38159c0ae2969e0d403653e75c902b75cb7 |
| data/scenarios/district-route-traffic-clean.toml | fb7aef47d464f11c5ac173e30065b0b2f6cf06582187d211ac372e38f7da68c4 |
| game/tests/traffic.gd | f80ab749ab80964e913c27412747d32785dbfe739a5b62deca53ccce06d08340 |
| game/tests/traffic_frames_data.toml | df7cd3ffe164645576e52a590153c3810d167592b3d2d436d64a52aab719b683 |
| game/tests/district.gd | a30bc2c84e9bfe14f0d2d19c3f1b2e6cca1bf985ba5ace25999258fd1f8b464d |
| game/traffic_view.gd | 2554aa7df931d8d1363aa536911d2efaf0bf4d539b35a8df0c8de1e4ef9e3ebf |
| game/vehicle_box.gd | 699da5eef11ff638355c26f7286637c752ae454d5297042811fe5f2b4058930f |
| docs/briefs/slice-4.md | 5f0969d1b2b5d8e48266e18ff6d81db2a421306697061ea7404dff211bfb3f8d |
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
| project/work/T-2107.md | f29e650e9c2cf30d47eb9a2c11d540626c1ba53a7b4853a9d23d4fbbb1474812 |
| project/decisions/D-0160.md | 0b7f75271ac8ab4cc29a6678a4ddf668ede021ffb32ff0adc16ff2540462edea |
| project/module-sizes.yaml | 242ab00a56b22326f686e999f17b003823910ab7c9e17cea4dcf62275e6756b0 |
| project/reviews/T-2151/baseline/README.md | 173fa9ca2b591be2a45ab63489cd3feacec4ce6c1fdc4eb99dad286ab4c08899 |
| project/reviews/T-2151/baseline/added-T-2202/README.md | 081f29ea4c357859212cd8f8282a805faac8a6988eb68d71ae61ee91e6a6bb66 |
| tools/module-graph.py | 1a9f4b6fe9253b63829d967fb081cd9a85f6dc88fabf599a21bd91fb10dd3dc8 |
| project-tracker/packages/core/src/docshape.ts | 45d360bf3a92faf191fb9a5219d36646d002e4b616061f4b72f0031b93d02a1f |
| .git/…/sim-extra/T-2249/plan-2.md | e836e842bbe149e5f82e0dbe3d4eb4ce6c72da0db77890e30007c283f0e3cd21 |
| .git/…/sim-extra/T-2250/plan-3.md | 3c8c1143e74b46a1308d546ce27cd0b0724c4b62708db9996d2f886f74110fd2 |
| .git/…/sim-extra/T-2107/opus-brief-1.md | f9e8f4ccd89ed59edb1a213ec4e97b2a6d1e71fbc60a04bbbcf1c0025b0629cb |

## 1. Is it still needed

Yes, and nothing has delivered any part of it.

- Rule 7 of the traffic's page (README:54) says a driver "never moves into the lane beside".
- The Known gaps line at README:272 is marked T-2107.
- The route walk (`route`, traffic.rs:892-1041) lets a vehicle choose among lanes side by side only at its entry (rule 1, README:44). After that, its candidates are only the lanes the drawn turn's paths lead into (:1019-1029).
- On the district this hides real turns. The district's only entries are the main road's two northbound lanes (`traffic_tests.rs:1819-1823`).
  - A straight path at the signals with left-turn lanes starts only from lane 1 (`junctions.rs:117-119`).
  - So every vehicle that goes straight at J(-400) is in lane 1 on the stretch to J(-500), called S3 below.
  - The left into Mill lane at J(-500) starts from lane 0 (:121). No vehicle from the south ever takes it.
  - Likewise, a vehicle in lane 1 at J(-600) can only turn right.

Test T8 shows both on F1 (section 8).

The brief's line in slice 4 (step 7, `slice-4.md:95-96`) is "a change of lane by other drivers where a route needs it, with a safety check and no overtaking". This plan does exactly that. Pedestrians are the other half of step 7 and stay out.

## 2. The model (brief point 1)

Words used below:
- **Run:** lanes joined end to end, as the route walk follows them (traffic.rs:931-944).
- **Source** and **target:** the run a driver changes from and the run it changes to.
- **x:** a place on a run, measured from the run's start: the piece's offset in its run plus the distance along the piece.
- **R:** the run's length.
- **L:** the vehicle's length.
- **v0:** the run's highest limit times the driver's speed factor.

### When a driver needs another lane

The route says so. A route that needs a change is a loose chain:
- the source run's pieces;
- then the junction path, whose `from` is the target run's last piece, not the source's;
- then the rest.

A driver needs a change while its front is on a lane, and the first junction path after its front starts from a lane other than the route link before it. The target is the run beside whose last piece is that path's `from`. The side is the side of the ChangeRun (below) that names it.

**When the need begins.** It begins `change_within_m` before the junction's line, measured back along the run: x_open = max(0, R − change_within_m).
- The data value is 200 m: version 4, `[gaps]`, grade C.
- Its source line: "chosen for this slice: longer than every run of the district on which a change may be needed (the longest, the 183.5 m between J(-200) and J(-400)), so a driver may change anywhere on them; checked by test T1b and the long runs".

Options weighed for the start:
- **From the run's start (no number).** Rejected: on a run of a kilometre, a driver would indicate for a kilometre.
- **From `indicator_m` (40 m).** Rejected: a change needs about D + L + 1 s, about 60 m at 50 km/h (below).
- **A number of its own.** Chosen.

### How the body moves across

The body follows a smooth step. The lateral offset is y = w(3u² − 2u³), where:
- w is the distance between the two runs' centre lines, worked out once;
- u = travelled / D, clamped to [0, 1].

The rear follows the same curve one body length behind: u_rear = (travelled − L) / D.

The change's length is D = v0·√(6w / curve_lateral_mps2).
- The curve's sharpest bend, 6w/D², is at its two ends. So at the desired speed, the sideways acceleration peaks at `curve_lateral_mps2`, 2.0 m/s² (default.toml:52).
- That is the number the junction paths already use for the speed a curve allows. No number is added.
- On the district's main road (w = 3.25 m, 50 km/h, speed factor 0.85 to 1.0), D is 36.9 to 43.4 m, about 3.1 s.
- The change ends when travelled ≥ D + L: the rear is then across.

Options weighed for the movement:

| path | new numbers | cost |
|---|---|---|
| smooth step by distance, D from v0 and `curve_lateral_mps2` (chosen) | none | 3.1 s at 50 km/h may look quick beside the player (risk R2) |
| a fixed time, moving across at a steady speed | one, with no source to hand | the heading snaps at both ends |
| a jump into the lane | none | the box crosses 3.25 m in a tick and can overlap |

D depends only on the run and the driver, never on the moment. So whether a change fits is known when the route is drawn (section 5).

### How it chooses a gap

A gap is safe by the driver model's own desired gap, s*(v, Δv) = s0 + max(0, v·T + v·Δv / (2√(ab))) (`idm`, traffic.rs:1444-1466). The gap is read from the snapshot (rule 20). A change may begin in a step only when all of these hold:

1. **Ahead:** every road user ahead along the driver's route after the change, within the 150 m look-ahead, is far enough ahead. Its rear − the driver's front ≥ the driver's own s*(v, v − v_ahead). The route after the change means the target pieces, then the junction path and beyond.
2. **Behind:** every road user behind the driver's rear in the target lane, within 150 m, is far enough behind. The driver's rear − its front ≥ that road user's own s*(v_b, v_b − v).
   - "Behind" covers the target run, the junction paths into its first piece and the vehicles `coming` to those paths.
   - The player's car counts there too, when it is on those links or when its approach (`PlayerSeen::approach`) holds such a path. It counts with the changing driver's own values, as rule 19 of the README asks.
3. **Beside:** a road user level with the driver, its body overlapping in x, fails both tests.
4. **Moving:** the driver moves at `queue_speed_mps` (3.0 m/s) or faster. In neither lane is a road user ahead within D + L slower than that.
5. **No grant:** `granted` is None.
6. **The window holds** (section 3).

**Why this rule is safe without a new number.** At a gap of exactly s*, the driver model gives a follower an acceleration of a·(1 − (v/v0)⁴ − 1). That is at least −a, at or under its desired speed. Every driver's range of a lies below its range of b: 1.0 to 1.8 against 1.8 to 2.5 m/s² (default.toml:48-49). So a change never makes a follower brake harder than its own comfortable deceleration. The same holds for the changing driver behind its new leader.

This is MOBIL's safety criterion, with its b_safe set by the model to the follower's own a.

Options weighed for the gap:

| gap rule | new numbers | cost |
|---|---|---|
| A. s* both ways, from the driver model (chosen) | none | strict: in dense traffic more changes are missed (the long runs count them) |
| B. MOBIL's safety criterion without its incentive (Kesting, Treiber and Helbing 2007): the new follower's acceleration after the change ≥ −b_safe | b_safe (4 m/s² in the paper, for motorways) | a follower may brake past its comfortable deceleration, which looks rough beside a learner |
| C. a fixed gap acceptance: a lead and a lag gap in seconds | two at least, from motorway studies | ignores the speed difference: a fast follower closing in passes the test |

**Rule 22 is not touched.** The gap is the changing driver's own check. No road user gives way to it, and nobody's priority is decided between two road users. So it is not a second place that decides priority, which rule 22 of the system model forbids (`system-model.md:249-255`). The page says so in one sentence (section 11).

### How the snapshot places a body on two lanes

While a vehicle changes, its body is registered as an occupant on every piece it covers in both lanes:
- the target pieces, from the route, as today (`Snapshot::of`, traffic.rs:1217-1236);
- the source pieces, from the change record, with the same front, rear and speed in each piece's coordinates.

One walk serves `Snapshot::of`, `covered` (:1084-1101, so `band_excess` :634-672 counts both lanes) and the Checks' own map of who is where (traffic_tests.rs:370-391). So a follower in either lane follows it, and "a road user is where its body is" (checks.md) stays true.

The box's pose blends the source and target points:
- front = source front + (target front − source front) × smooth(u_front);
- rear = source rear + (target rear − source rear) × smooth(u_rear).

The box lies along the chord from rear to front, as `centre_of` does today (:1065-1082). So its heading turns a little toward the new lane and back.

### How the leader is found during a change

The driver follows the nearer of two leaders:
- the nearest road user ahead along its route, as today (`plan`, :1625-1670);
- the nearest ahead on the source pieces, from its front's place there to the source run's end.

The hard room clamp (:339-345, through `Decision::room`) takes both. Lower speeds ahead, crossings and the junction decision read the route as today. After the rewrite (below) that route is the target's.

### What forbids overtaking

- A change is made only toward the lane the route needs. There is no change for its own sake, and none to pass.
- A driver changes at most once on a run, and never back. After the change, the route is joined up again. A route drawn again after a miss adds no change on the run it is drawn from (section 4).
- While it changes, the driver follows the nearest road user ahead in both lanes. So it cannot pass anyone ahead in either lane.
- **Rule A.** A run with a lane the same way on its far side, anywhere along it, is never the target of a change. This keeps two drivers from both sides moving into one middle lane in the same step. No generated world has three lanes each way today.

**Two changes in one step are safe or refused.** All of these were walked against the rules above:
- Two drivers in one lane, one behind the other, both changing. The one behind keeps following the one ahead in both lanes.
- Two drivers swapping lanes. The one behind sees the one ahead in its target lane, by the same s* that the other's behind test used.
- Two drivers level with each other. Both fail the beside test.

## 3. Where lanes may be changed (brief point 2)

**Worked out once.** `TrafficMap::new` (traffic_map.rs:239-389) also works out, per lane piece:
- `run_offset`: the start of its piece in its run;
- `run_last`: its run's last piece.

For each run that ends before a junction, and for each side, it finds a `ChangeRun { target_first, target_last, w, limit, forbidden }`. A ChangeRun exists only when all of these hold:
- Both runs begin at a junction path's end. So no change is ever made on a run where vehicles enter, and arrivals never meet a changing body.
- The target is found from the source pieces that name a lane the same way on that side, and all such names lie in one run. The per-piece `beyond` is not read otherwise. A cut can leave a median where its neighbour does not name the piece back (`with_one_lane_cut`, traffic_tests.rs:1888-1930).
- The two runs are parallel. They are equal in length within `ROUNDING_M` (traffic_map.rs:411), and the target's first point projects onto the source's first piece within `ROUNDING_M` of its start. w is that projection's offset.
- Rule A holds for the target run.

**Forbidden stretches.** Each is in run coordinates:
- each pedestrian crossing's stretch on either run (from `TrafficMap::crossings`);
- each source piece whose line toward the target is not `Broken`, so a line that may be crossed only from the other side counts as solid (`Side` and `Line`, road-network lib.rs:41-54; the symmetry check allows one-sided lines, :332-359).

**Per vehicle.** A change may begin with the front at x0 when:
- max(L, x_open + v0·change_signal_s) ≤ x0 ≤ R − max(D + L, decide_m);
- and no forbidden stretch [f1, f2] meets [x0 − L, x0 + D + L].

So no part of a changing body is ever on a junction path, over a crossing or beside a line it may not cross. What each bound does:
- **x0 ≥ L:** the rear has left the junction path behind.
- **x0 ≤ R − D − L:** the rear is across before the front reaches the line.
- **x0 ≤ R − decide_m (40 m):** a driver still needing a change has not begun deciding at the junction (section 4).
- **x_open + v0·change_signal_s:** the indicator has shown for `change_signal_s` before the body moves, at or under the desired speed (section 6). A pure function in `traffic_map.rs` answers "may it begin here" and "the last place it may begin".

**The left-turn lanes.** The approach to the signals at J(-400) has a solid line between lanes 0 and 1 for its last 40 m (`lanes.rs:305-311`; `district.toml`, left-turn lanes of 40 m). That stretch is forbidden. So a driver needing the left-turn lane, or needing to leave it for straight on, changes before the solid line.

S2 (J(-200) to J(-400), about 183.5 m, crossing at about 91.75 m) has these windows:
- a van at speed factor 1.0: from about 14 to 41 m;
- a car at 0.85: from about 12 to 48 m, and again from about 98 to 102 m.

S3 southbound ends in that solid line and is about 85 m long, so no change fits there. The southbound left at J(-400) stays only for drivers already in lane 0 (Limits, section 12). The figures are estimates from `lanes.rs:145` and the district's widths; the builder's tests assert the real ones.

**S3 and S4 northbound** have no crossing and no solid line, and each is about 85.1 m. The windows run from about 14 to 36 m for a van at 1.0, and from about 12 to 44 m for a car at 0.85.

**Rule 13 (a cut changes nothing).**
- Every quantity above is in run coordinates.
- Every whole-run condition reads any piece of the run.
- Lines are copied by a cut.

A cut moves only where pieces meet. A decision could flip only if a sum's rounding, about 1e-12 m, straddled a threshold. That is the same exposure every distance the plan reads already has (README:162-164). Test T3 and the cut test cover it, and the builder also runs the cut test over more seeds by hand (section 7).

## 4. A driver who cannot change in time (brief point 3)

**The rule.** When the front passes the last place the change could begin, without beginning, the driver keeps its lane. Its route from its current piece is drawn again by the same walk (section 5), with three differences:
- its only candidate is its own lane;
- no lane beside is added on that first run;
- the counters are 8, 9 and 10 + n, n counting on from the junctions the route has already passed (the connectors in `route[..step]`).

So the turn at that junction is drawn among its own lane's turns, from its own keyed draws. The driver never stops to wait for a gap, and nobody waits for ever because of a change. The redraw falls at x ≤ R − decide_m, before the junction decision begins. So `granted`, `amber`, `stood` and `waiting_since` are still unset.

Options weighed:

| rule | cost |
|---|---|
| keep the lane, draw the rest again (chosen) | what is driven can differ from what was drawn (rule 19, below) |
| wait at the end of the window for a gap | the player standing in the target lane holds the driver for ever; two drivers swapping lanes on S4 (lane 0 to 1 for a right, 1 to 0 for a left at J(-600)) can stand level and block each other for ever; fails acceptance 4 |
| wait, then draw again after a time | the same dependence as the chosen rule, only later, plus a number with no source |

**Rule 19: the reviewer's ruling is needed before the build.** Rule 19 says: "Who arrives where and when, with which route, vehicle and driver, does not depend on what the player or another road user does" (`system-model.md:232-240`).

This plan's reading:
- The sentence speaks of the arrival: the route a vehicle arrives with, which its test compares (`the_arrivals_do_not_depend_on_the_player`, traffic_tests.rs:1610-1702, comparing `Arrival` records).
- Those stay as drawn. Every draw stays keyed.
- But the route driven after a missed change does depend on whether a gap came, much as when a driver enters a junction depends on others.

Acceptance 4 makes this unavoidable. With a lane blocked for good, a driver either waits for ever or drives a route other than the one drawn.

`system-model.md:62-63` says a change that would bend a rule needs a decision. So the plan's reviewer is asked to rule:
- **If it reads as above,** rule 19 gains one sentence under "Kept by" (section 11), and the build goes on.
- **If it is a bend,** the build waits. The brief below is raised as a decision and settled as `docs/tooling/decisions.md` says for a technical design decision, before the first edit.

Draft brief (its Boundaries section is plain prose, with no backtick and no double quote; `decisions.test.ts` runs after it):
- **Title:** A driver who misses a lane change: may the rest of its route be drawn again?
- **In short:** Other drivers will change lane where their route needs it. When no safe gap comes in time, a driver must either wait or keep its lane and take another turn. Waiting can last for ever: the player can stand in the lane, and two drivers swapping lanes can block each other. Taking another turn means the route driven can depend on the traffic, while rule 19 says no route depends on what others do. The recommendation keeps rule 19 for the route drawn at arrival. A missed change then draws the rest again from the driver's own numbers.
- **Boundaries:** It binds the traffic module only: its step, its route drawing and its pages, with rule 19 of the simulator's system model. Nothing outside the traffic reads a route after arrival, and the arrival records stay as drawn. A replacement changes only what the step does at a missed change. No data migrates, since no state is kept in the repository. The blast radius is the traffic, its long runs and the two recorded drives with traffic.
- **Options:**
  - A, keep the lane and draw again (recommended);
  - B, wait for a gap (fails acceptance 4 and can deadlock);
  - C, wait, then draw again after a time (the same dependence, later, with a new number);
  - D, no lane changes (the task is dropped).
- **Tasks:** T-2107.

**The blocked-lane test.** This is T4 in section 8. The player stands in S3's inner northbound lane at [1.625, −450.0], just past the window, or the lane is blocked by standing or close-packed placed cars. A driver in lane 1 that needs lane 0:
- never begins and never slows below a stated speed;
- after the window, draws again and goes straight at J(-500);
- drives exactly the route the keyed draws give.

## 5. Routes (brief point 4)

`route` (traffic.rs:892-1041) gains three parameters: the junctions already passed, the vehicle's length and its speed factor. `schedule` (:859-890) already draws the kind and the driver before the route, so it passes them in.

The walk changes in four places:

1. **Lanes beside.** After the place filter (draw 8, :958-968), a lane beside is added for each candidate in order, left then right. This happens only on runs after the walk's first: in `schedule` the first run is an entry run, and in a redraw it is the current run. It is added only where three things hold:
   - a ChangeRun exists;
   - the vehicle's own window on it is not empty;
   - its target is not already a candidate.

   The added link is `(candidate, Link::Lane(target_last))`. It is marked as a step into the lane beside, so the trace drops it (:1031-1040).
2. **The kinds.** The kinds of turn are collected in path order, as now (:994-1018). The lanes' own paths come first, so their turns are listed first.
3. **The chosen paths.** These are the lanes' own paths of the drawn turn. Only if the lanes' own paths do not offer that turn are the paths of the lanes beside taken. So a change is drawn only for a turn its own lanes do not offer.
   - In the branch after `max_junctions` (:984-993), the best path over all is kept, the lanes' own first when they reach it too.
4. **The trace.** The trace drops marked links. The route then runs from the source run's last piece straight to the junction path, the loose chain of section 2.

What it does to the district:
- **The first two junctions do not change.** On S2, both northbound lanes are already candidates after a straight at J(-200), so the test at traffic_tests.rs:1806-1855 still holds.
- **J(-500), northbound in lane 1:** the left into Mill lane is offered, by a change on S3. Among the turns offered, left is 0.2 / 0.8 = 0.25 and straight 0.75.
- **J(-600), northbound in lane 1:** the left is offered by a change on S4. Among the turns offered, 0.5 each, if both are offered there.
- **Vehicles circling back** onto the main road change where their next turn needs it.
- **Networks with one lane each way** are unchanged byte for byte. So the large grid is the control.

**Arrivals stay independent (rule 19, acceptance 3).**
- The schedule (`schedule`, `headway`) reads only keyed draws. Lane changes never touch an `Arrival`.
- No change is made on an entry run, so `room_to_enter` never sees a changing body.
- A redraw changes the vehicle's own route, never its arrival record.

**T-2229's helpers change with the class.**
- `route_problem` (traffic_tests.rs:1741-1766) accepts a Lane-then-Connector step when the path starts at the source run's beside target and the vehicle's window is not empty.
- The share tests at :1806 and :2034 keep their counting. The test at :2126 runs on a network with two lanes each way and now meets loose chains. It checks them through `route_problem`.
- These are changes of the class, not fits (rule 25). The handoff lists each.

## 6. State, step and restore: the code by file

**`traffic_map.rs`**
- Adds `run_offset`, `run_last` and the ChangeRuns per run end and side (section 3).
- Adds the window function: may the front begin at x, and where is the last place.
- About 110 lines.

**`traffic.rs`**
- **`Car`** (:129-151) gains `change: Option<Change>`. `Change` holds:
  - `side: i8`;
  - `from: Vec<LaneId>`, the source pieces from the one under the rear at the start to the run's end;
  - `from_step: u16` and `from_s: f64`, the front's place on them;
  - `length: f64`, D;
  - `travelled: f64`.
- **`StepReport`** (:180-185) gains `began` and `missed`: (identity, tick) lists, sorted by identity like `gone`. As today, nothing of it is state.
- **`plan`** (:1581-1731) decides each step, from the snapshot:
  - whether the car needs a change, may begin, or has missed;
  - for a car beginning or changing, the acceleration and room from both lanes' leaders.

  `Decision` (:1723-1730) gains `begin` and `missed`.
- **`step`** (:317-444) does, in order: the plan; then beginning (the rewrite below) or the redraw; then the advance as now (:355-367), and the source place by the same distance; then ending at travelled ≥ D + L. It reports `began` and `missed`.
- **The rewrite at the start.**
  - k is the route index of the piece under the rear, and j that of the source run's last piece.
  - The route becomes `route[..k]`, then the target pieces covering [run_offset(route[k]), R], then `route[j+1..]`.
  - `step` and `s` are mapped through run coordinates.
  - The jump left behind lies behind the rear and is never walked back over. The registration walk covers only the body's length from the front.
  - Junctions passed stay countable, since only lanes are replaced.
  - The network's fixed routes already allow a step into the lane beside (road-network lib.rs:660-678).
- **`Snapshot::of`, `covered`, `centre_of`:** the shared walk and the blended pose (section 2).
- **`indicator`** (:1134-1152), called by `view` at :544:
  - while changing, the change's side;
  - else, while a change is needed and x ≥ x_open, its side;
  - else the turn within `indicator_m`, as now.
- **`Traffic::check`** (:751-818) also refuses a restored change record when:
  - `from_step` is past `from`;
  - a link of `from` is not a lane;
  - a number is not finite;
  - `travelled` is beyond length + L plus `ROUNDING_M`;
  - `side` is not −1 or 1;
  - there is no ChangeRun for that side.

  Nothing else in the route needs a new check: today's check follows indices, not chains.
- **`explain`** (test-only, :2110-2136) tells the change, and `damage` (:2160-2196) gains a case for each refusal above.
- **The doc comments** of `route` (:892-900) and of the file's rules say what changed.

**`traffic_data.rs`.** `Gaps` (:41-60) gains `change_within_m` and `change_signal_s`, each with a doc comment. Both are added to `check`'s list of positive values (:142-159).

**`data/traffic/default.toml`, version 3 to 4.**
- A version note goes at :37-40.
- `change_within_m = 200.0` goes under `[gaps]`, with the source in section 2.
- `change_signal_s = 1.0` goes under `[gaps]`, grade C. Its source line: "the rules preset's `signal_min_s` (presets/default.toml:25), the least time an indicator must show before a lane change; held at or above it by test D2".
- `curve_lateral_mps2`'s comment (:52) adds: "and the sideways acceleration that sets a lane change's length (T-2107)".

The other drivers are not judged by the fault engine. These two numbers make them look right beside the player, who is judged:
- the indicator shown for `signal_min_s` before moving;
- only broken lines crossed;
- no change through a junction, which `street.rs:385-388` would not count as a change.

The mirror look has no meaning for them: the gap rule stands in for it.

**`game/tests/traffic_frames_data.toml`.**
- The two fields are added, and its `version` goes from 1 to 2.
- Its comment becomes "2: the shipped data's version 4 with main_per_hour = 720".
- `exercise.rs:129-161` holds it equal to the shipped data apart from name, version and rate, so that test enforces this.

**`traffic_tests.rs`.**
- The new tests and the Checks (sections 7 and 8).
- `long_run_on` prints and returns the change counts.
- A "Since T-2107:" paragraph goes in the file header.

**Size.**
- `traffic.rs` holds 2,006 production lines (module-sizes.yaml, measured 2026-12-10).
- T-2249 and T-2250 add about 20. This build adds about 330, ending near 2,360.
- The builder counts with `count()` of `tools/module-graph.py`: comments and blanks in, test code out, as the table counts. It uses a small script file in the evidence folder.
- Above 2,500 lines it stops: D-0096 asks for a split plan.

## 7. The checks (brief point 5)

`Checks::after` (traffic_tests.rs:267-538) keeps every check:
- The overlap check (:274-298) needs nothing new, since poses are the blended ones.
- The band check counts both lanes through `covered`.
- The clear-junction map (:370-391) uses the shared walk.

New checks after every step, each a failure naming the vehicle in `0x…` form, so that `explained` (:680-695) prints what it says:
- "vehicle {id:#x} changing lane covers junction path {c}";
- "vehicle {id:#x} changing lane is over the crossing on lane {l}";
- "vehicle {id:#x} changing lane is beside a line it may not cross on lane {l}";
- "vehicle {id:#x} began a change its route did not need (to the {side})": the path after the target run starts from the target's last piece, and the side matches;
- "vehicle {id:#x} began a second change on one run";
- "vehicle {id:#x} passed {other:#x} while changing lane".

The last check works like this. At the start, the Checks record the road users ahead of the front within 150 m in both lanes. Until the change ends, each stays ahead or has left the run.

**Counting.** The Checks count `began` and `missed`. The long run's line (:617-625) adds "{began} lane changes, {missed} missed".
- `long_run_on` returns each seed's figures.
- The district's tests assert a change began on every seed.
- The large grid asserts none began. It is the control: one lane each way.

## 8. The tests (brief point 6)

Every test asserts its scene first, as a "scene:" message: the car, its lane, the route's need, the window from the formula, and who is where. "Red on F1" means it fails on F1 with `traffic.rs` untouched, using only the API that exists. The tests are named as proposed; the builder may adjust the names.

- **T1, a change into a safe gap** (`a_driver_changes_into_a_safe_gap_where_its_route_needs_the_lane_beside`).
  - Scene: a car placed (`Traffic::place`, :2015-2055) on lane 1 of S3 at x = 2 m and 13.9 m/s, with a route needing lane 0 for the left into Mill lane. A test helper builds the loose chain, like `route_to` (:197-208).
  - It asserts:
    - it begins within its window, and not before the indicator has shown for `change_signal_s`;
    - its centre's offset moves only from lane 1 to lane 0, with the half-way offset at u = 0.5;
    - its rear is across before the line;
    - the indicator shows left throughout;
    - it turns left.
  - It walks kinds and speed factors. Red on F1: the route's path jumps 3.25 m at the run's end.
- **T1b, the stated distance.** A world written in the test as district-gen TOML, as `measured_grid` writes one (:4534), with a two-lane run longer than 200 m. Neither the indicator nor the change starts more than `change_within_m` before the line. Red on F1.
- **T2, a gap refused behind and ahead** (`a_gap_short_of_either_drivers_desired_gap_is_refused`).
  - Seeded gaps and speeds of one placed car in lane 0, ahead or behind. A change begins in a step if and only if the gaps at that step's start meet both s*, computed in the test from the placed values (:2031-2037).
  - Every follower then brakes no harder than its b.
  - Red on F1, since nothing begins. Mutants M-ahead (the ahead test dropped) and M-behind (the follower's s* with the changing driver's values) turn it red on F2.
- **T3, a cut lane** (`a_lane_change_does_not_depend_on_how_the_lanes_are_cut`).
  - The T1 scene on the plain district, on `with_one_lane_cut` of each of S3's lanes, and on seeded cuts with `densify`.
  - Same start tick, and the same place every 30 ticks within 1 cm.
  - The existing cut test (:732-776) asserts that a change began in its run.
  - Red on F1 (scene). Mutant M-cut finds the target from the front's piece's own `beyond`.
- **T4, a blocked lane** (`a_driver_that_finds_no_gap_in_time_keeps_its_lane_and_never_waits`). The scene and assertions are in section 4.
  - The redrawn route equals the walk run in the test from `[lane]`, with n = the junctions passed.
  - Red on F1: the car jumps to the left path.
  - Mutants: M-wait (it waits at the window's end) and M-tick (the redraw keyed on the tick).
- **T5, storage order.** `the_order_of_storage_changes_no_byte_of_the_state` (:1706-1737). Its scene asserts some arrival's route needs a change (red on F1), and on F2 that changes began. Mutant M-order lets the gap test read cars already written this step.
- **T6, arrivals.** `the_arrivals_do_not_depend_on_the_player` (:1610-1702) gains a fourth case: the player standing at [1.625, −450.0] facing north for the whole run. Its arrivals equal case 0's.
  - Scene: case 0 has routes needing a change (red on F1), and on F2 changes began in case 0 and misses in case 3.
- **T7, where** (`no_change_covers_a_crossing_or_a_line_that_may_not_be_crossed`).
  - Cars in lane 0 of S2 needing lane 1 for straight at J(-400), walked over kinds, speed factors and places, before and after the crossing.
  - Every change's span [x0 − L, x0 + D + L] misses the crossing and the solid stretch. One with no window left draws again and turns left.
  - Red on F1 (scene). Mutants M-solid and M-crossing.
- **T8, routes** (`routes_use_the_turns_a_lane_beside_offers_by_the_shares`).
  - Over enough arrivals at both entries that the tolerance is three standard errors or more (n stated in the test).
  - At J(-500) and J(-600), among routes reaching them in lane 1, the turns follow the data's shares among the turns offered. Lane 1's own and lane 0's are read from the network, giving 0.25 for the left at J(-500).
  - Every needed change has a window for the arrival's own kind and factor. No change is needed on an entry run.
  - Red on F1: the left shares are 0.
- **T9, mid-change snapshot** (`a_vehicle_changing_lane_survives_a_snapshot`). Like the snapshot test at :2163-2200:
  - run until a car is mid-change;
  - round-trip the traffic and the physics through postcard;
  - `Traffic::check` passes;
  - ten minutes on, both runs have the same bytes.

  Also `damage` cases for the change record, each refused.
- **D1.** `the_driver_model_is_its_formula_with_the_datas_numbers` (:4335) asserts the change's length is v0·√(6w / curve_lateral_mps2).
- **D2.** The shipped data's `change_signal_s` is at least the shipped preset's `signal_min_s`. `TrafficConfig::check` refuses zero, negative and non-finite values of both new fields.

**The long runs.**
- **The district:** several seeds (:697-712) and the two hours (:714-727). Changes are counted. Entered and left stay close, since arrivals are unchanged. The slowest may move, but stays within the 900 s limit.
- **The large grid** (:656-677): the same five lines as F0, figure for figure. Wall time aside, any difference is a finding.
- **New, ignored:** `traffic_keeps_its_rules_on_a_grid_with_two_lanes_each_way`. It uses `measured_grid_with(12, 2)` (:4578) with `grid_data()` (:647-654), seeds 0x5EED_4031 to 0x5EED_4033, 40 simulated minutes each, in release. Every check holds, and changes began on every seed.

## 9. The drives and the game (brief point 7)

**The drives.** These follow T-2249's step 5 (`plan-2.md:390-402`):
- capture into `drives-F0/` and `drives-F2/`, file by file;
- compare paths and faults with `baseline.py`'s `read`;
- then `baseline.py compare` and `added-T-2202/added.py compare`.

The 27 baseline drives have no traffic. Their paths and faults must be equal; only the build id moves (rule 5).

Two drives have traffic, both written by `record_district.rs`:
- `district-contact` (seed 7): north on the main road, into the queue at the red light at Cross street;
- `district-route-traffic-clean` (seed 1): the tour, with the first clean seed counting up from 1.

Both probably change, since S2's traffic now changes lanes. Each difference is explained first: the first tick where the paths part, which vehicle decided differently, and why. Only then is a drive recorded again. The clean seed may move from 1, and the handoff says so. The re-recorded inputs are compared with the old ones.

**The game.**
- The headless traffic check (`traffic.gd:22-23`) and the district check (`district.gd:18-19`) run on F0 and F2. Their logs are kept, and they must end `TRAFFIC OK` and `DISTRICT OK`.
- B1's wait was measured at 396 s against `COVERAGE_S = 540` (`traffic.gd:48-55`). `exercise.rs:225-278` holds it to 486 s in the suite.
- If it moves past 486 s, both places are raised with the measurement, its date and the comment's numbers, never by guess.

**The game's drawing does not change.** `traffic_view.gd` and `vehicle_box.gd` place each box at the state's centre and heading and glide between states. A box between two lanes is an ordinary pose, and the indicator field already carries the side.

One margin to watch (risk R5): the frame check bounds a move by speed × ticks + 5 cm (`traffic.gd:240-241`). A changing box's centre moves at most 0.9 % farther than its speed along the lane. That stays inside the 5 cm until a frame spans about 25 ticks, and the check prints such a frame as a stall. If B ever fails on a change, `view` reports a changing box's speed along its path, v·√(1 + slope²). The check is not widened.

`traffic_frames` and `traffic_pictures` need a window, so they are not run. The handoff says so.

## 10. Performance and security (brief point 8)

**Performance: not claimed** (rule 12).
- The added work per step:
  - for a car needing a change: the window, plus a gap read over the target run's occupants and `coming` lists within 150 m;
  - for a changing car: a second registration walk and a second leader walk;
  - at arrival: up to twice the candidates per run.
- `step-cost.md`'s grid has one lane each way. So no driver there changes lane, and its figures still describe it. The page says so (section 11).
- The large grid's wall time is recorded as evidence of no loss on one-lane roads, not as a cost.
- Measuring with lane changes is follow-up 3.

**Security.**
- No new message, field, client setting or input. The view's indicator already exists.
- No client can reach the traffic: rule 18, README "Who can reach it".
- No personal data.
- A restored state's change record is checked by `Traffic::check` before use. So a damaged snapshot cannot index past a list or carry a non-finite number.

## 11. The pages (brief point 9)

Each page gets `track docs touch T-2107 tech <page>`, and the docs lint runs after it (`node --import tsx scripts/docs-lint.ts` in `project-tracker/`, inside `nix develop`). `track check` runs at the end.

**`docs/driving-simulator/sim-traffic/README.md`.** The net change is at most zero by the docs tool's count (docs.size, 20,000):
- **Rule 3 (:47)** becomes:

  > 3. Each vehicle's route is drawn when it arrives. At each junction it takes a turn toward a way out, drawn by the turning shares among the turns its lanes offer, and after six junctions a path nearest a way out. A lane beside its own that it can change into in time offers its turns too. <!-- T-2107 -->

- **Rule 7 (:54)** becomes:

  > 7. A driver keeps to the centre lines of its lanes and junction paths. It moves into the lane beside only where its route needs it, across a broken line, into a gap that leaves the road users behind and ahead their safe distance. One that finds no such gap in time keeps its lane and draws the rest of its route again. <!-- T-2107 -->

- **Rule 18 (:65)** becomes:

  > 18. The simulation's view shows a driver's indicator from 40 m before a turn to the turn's end, and toward a lane change while it is due or under way. It shows its brake lights while it brakes harder than 0.5 m/s² or stands. <!-- T-2107 -->

- **Limits (:85-89).** "They follow their centre lines exactly" gains ", apart from a lane change". One sentence is added:

  > A driver changes lane only toward the lane its route needs, never to pass, and never slows to make a gap; [lane changes](driving.md#lane-changes) gives what it does not do.

- **Counters (:124-131).** This line goes below the table:

  > A route drawn again after a missed lane change takes counters 8, 9 and 10 + n, with n counting on from the junctions already passed.

- **What exists (:110):** "version 3" becomes "version 4".
- **What is worked out once (:150-155)** gains:

  > It also keeps, for each run of lanes, the run beside it on each side where a lane may be changed, with the stretches a change may not cover.

- **One step (:158-164)** gains:

  > A vehicle changing lane is in the snapshot on both lanes.

- **Moved.** The two paragraphs "On the district, …" and "The 900 s belongs …" (:140-147) move to `routes.md`, with the build's figures. The README keeps: "[How arrivals and routes are drawn](routes.md#on-the-district) gives the district's own figures."
- **Known gaps:** the bullet at :272 is removed. Rule 7 and `driving.md` now state the current state (docs.gap.closed).

**`driving.md`.**
- "In short" becomes: "How one of the other drivers sets its acceleration, whom it gives way to at a junction without lights, how a standoff ends, and how it changes lane."
- A section `### Lane changes` goes at the end of "The detail", with these paragraphs:

> A driver needs another lane when the next junction path on its route starts from the lane beside its own: its route was drawn that way, as [how routes are drawn](routes.md#the-route) says. The need begins 200 m before the junction's line, the data's `change_within_m`, measured back along the lanes joined end to end.
>
> The indicator shows the change's side from there. The change may start once the driver has covered, at its desired speed, the distance of 1 s, the data's `change_signal_s`. That matches the least time the rules preset asks of an indicator.
>
> A change starts only once the whole body has left the junction path behind it, and at least 40 m before the line, the data's `decide_m`. It ends before the line. No part of the body may be over a pedestrian crossing, or beside a line that may not be crossed from the driver's side.
>
> It starts only into a gap read from the snapshot. Every road user ahead along its route must be at least the driver's own desired gap s* ahead of its front. Every road user behind in the new lane must be at least its own s* behind the driver's rear. That covers road users on the paths into that lane and those coming to them. The player's car counts with the driver's own values, and a road user level with the driver fails both.
>
> At a gap of s*, the driver model brakes a follower by at most its own acceleration, and every driver's acceleration lies below its comfortable deceleration. No number is added, as rule 23 of [the system model](../system-model.md#the-traffic) asks. The gap is the changing driver's own check: no road user gives way to it, so it is not a second table of who gives way, which rule 22 forbids.
>
> The body follows a smooth step: its offset is w(3u² − 2u³), where w is the distance between the two centre lines and u the share of the change's length travelled. The length is v0·√(6w/2.0) at the data's `curve_lateral_mps2`, 37 to 43 m on the district's main road. The rear follows a body length behind.
>
> While it changes, the vehicle is on both lanes: in the snapshot, in its band and in the checks. It follows the nearer of the two lanes' leaders, and keeps 20 cm short of both. A road user behind it in either lane follows it.
>
> A driver that has passed the last place it could start keeps its lane. Its route is drawn again from there among its own lane's turns, so it never stops to wait for a gap. It changes only toward the lane its route needs, at most once before each junction and never back, and passes nobody while it changes.
>
> No driver slows to make a gap or lets another in. A change is planned only on the lanes just before the junction that needs it. It is never planned on lanes where vehicles enter, where the two lanes differ in length, or into the middle of three lanes.

**`routes.md`.**
- Under "The route" (:36-51), this bullet goes after the third:

  > - From the second junction on, a lane beside one of those lanes counts too, where the vehicle could change into it in time ([lane changes](driving.md#lane-changes)). Its turns are drawn among the others, but its paths are taken only for a turn the vehicle's own lanes do not offer.

- A short `### A missed lane change` section:

  > A driver that misses a change keeps its lane, and the rest of its route is drawn again from there. The walk is the same, from its own lane alone, with counters 8, 9 and 10 + n, n counting on from the junctions passed.

- `### On the district`: the moved paragraphs, with the inner-lane sentence and the two-hour figure checked against the build's runs.

**`checks.md`.**
- "After every step" (:31-43) gains the three checks in their plain form:
  - a vehicle changing lane covers only lanes, no crossing and no line it may not cross;
  - a change starts only where its route needs it, toward that lane, at most once before a junction;
  - while changing, a vehicle stays behind every road user ahead of it in either lane when it began.

  It also gains this sentence: "A vehicle changing lane counts on both lanes, in the band check and wherever the checks look for road users."
- The long runs (:61-79): the build's figures with the change counts, the two-lane grid run, and the large grid as the control.
- The walking tests: rows for T1 to T9, D1 and D2, in the page's own form.

**`step-cost.md`** (after :27-29):

> The grid has one lane each way, so no driver changes lane in it; the cost of lane changes is not measured.

**`system-model.md`, rule 19 (:232-240)**, if the ruling of section 4 allows. "Kept by" gains:

> Its fourth case stands the player in the lane drivers change into: they miss their changes and the arrivals are the same. A driver that misses a change draws the rest of its route again from its own counters, so what it drives then depends on the gap it did not find, never on a draw (T-2107).

## 12. What it does not do, and the risks

**Limits.** These are written as Limits in prose, not as Known gaps, since no follow-up is filed:
- no slowing to make a gap, and no courtesy;
- no change for passing;
- no change planned more than one run ahead. This is why the southbound left at J(-400) stays only for lane 0;
- no change on entry runs, on runs whose two lanes differ in length (bends), or into the middle of three lanes;
- the fault engine judges no other driver.

**Risks:**
- **R1. Rule 19's reading** (section 4). This is the gate.
- **R2. The change takes about 3.1 s at 50 km/h,** with a sideways peak of 2.0 m/s². Only a window shows whether that looks quick. If it does, a number of its own is a follow-up.
- **R3. Misses in queues.** With no slowing to merge, queues at the give-way at J(-600) may make many changes miss there. The turns driven then differ from the shares drawn. The long runs count the misses, and the handoff reports the share.
- **R4. `traffic.rs` near the 2,500-line trigger** (section 6).
- **R5. The game check's 5 cm slack on a frame of 25 ticks or more** (section 9).
- **R6. The README's budget.** The move to `routes.md` is planned. If T-2249 already moved those paragraphs, the builder trims elsewhere until docs.size is quiet.
- **R7. The two traffic drives change,** and the clean seed may move.
- **R8. B1's first wait moves,** and `COVERAGE_S` may need the measured rise.
- **R9. A driver can stand part-way through a change** when a queue forms after it began. Both lanes then wait behind it until the queue moves. That is never for ever, unless the player stands ahead, which already holds anyone today.
- **R10. The window uses v0, not the speed.** Faster than v0, for instance where a lower limit begins mid-run, the indicator shows for less than 1 s. No generated world has that on a run where a change is due.

## 13. Size, split and follow-ups

**Size.** The build is more than m: about 450 lines of code, 700 of tests, data, five pages, three long runs, the drives and two game checks. The plan proposes l, for the reviewer to confirm. The core cannot be split. Routes that need changes without the mechanics, or the mechanics without routes, would each leave the traffic worse than now. It stays one build.

**Acceptance amendments.** The builder makes these at step 0, with a log note, after the ruling of section 4:
1. "A driver whose route needs another lane moves to it within the data's distance before the junction's line (`change_within_m`), finishing before the line, and only into a gap that leaves every road user behind and ahead in that lane at least its desired gap s* of the driver model (evidence: seeded tests that walk the class)."
2. "No driver overtakes: it changes lane only toward the lane its route needs, at most once before a junction, and passes nobody while it changes; no two vehicles overlap during a change (evidence: the long run's checks, extended to lane changes)."
3. No change.
4. "A driver who cannot change in time keeps its lane and draws the rest of its route again from its own counters, among its own lane's turns; nobody waits for a gap (evidence: a test with a blocked lane)."

**Follow-ups, proposed for the owner and not filed** (filing waits for the owner's word):
- **F1. "Other drivers change lane on roads with three lanes or more each way, on bends, and more than one junction ahead."**
  - Why: T-2107's drivers never move into a middle lane. They change only between lanes of equal length, and only on the run before the turn. A world with such roads draws fewer turns than it allows, as the district's southbound left at Cross street shows.
  - Acceptance: the same four items on a generated world with three lanes and a bend.
- **F2. "Other drivers slow to merge, and a driver lets another in."**
  - Why: a driver that finds no gap goes on and draws another turn. In dense traffic the turns driven fall short of the shares drawn.
  - Acceptance:
    - the share of missed changes on the district's two-hour run is below a stated figure;
    - no new overlap;
    - the numbers are in data.
- **F3. "The step's cost with lane changes measured."**
  - Why: `step-cost.md` measures a grid with one lane each way, where nobody changes lane.
  - Acceptance: the measurement grid with two lanes each way on its main roads, measured as the page says, with the figures on it.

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
- The rule-19 ruling is recorded. If it is a bend, the decision is settled first (section 4).
- T-2249 and T-2250 are handed off, and no other session is building in `driving-simulator/`.
- `pmset -g batt` shows the charger, or above 50 % at each long run's start. The runs take over an hour together: the large grid alone took 33 minutes on 2026-12-08.
- Every place this plan cites is re-read by function name, and the new lines are recorded.
- Write `manifest-F0.txt` and take F0.
- Set the links with `project-tracker/track set T-2107 links.code=… links.tests=…`:
  - code: `traffic.rs`, `traffic_map.rs`, `traffic_data.rs`, `data/traffic/default.toml`, `game/tests/traffic_frames_data.toml`;
  - tests: `traffic_tests.rs`.
- Amend the acceptance items (section 13).

**1. Befores, on F0.**
- `cargo test --workspace --no-fail-fast` → `suite-F0.txt`.
- The drives: the baseline's commands (`project/reviews/T-2151/baseline/README.md:23-25`) into `drives-F0/`.
- In release, by each test's doc-comment command with `--release` added:
  - the two hours → `hours-F0.txt`;
  - the large grid → `grid-F0.txt`;
  - several seeds in full → `full-F0.txt`.
- The replay twin (`traffic_replay.rs:197-202`) → `replay-F0.txt`.
- The game's traffic and district checks → `game-traffic-F0.log` and `game-district-F0.log`, with B1's wait.

**2. Tests, on F1** (`traffic.rs` untouched).
- Add T1, T1b, T2, T3, T4 and T7, T8, and the F1 parts of T5 and T6, with their helpers.
- Run them → `red-F1.txt`, the failing line of each.

**3. The change, on F2** (section 6).
- Add T9, D1, D2, the Checks, the counts and the two-lane grid run. Update `route_problem` and the T-2229 tests as section 5 says.
- Run all the new and changed tests → `green-F2.txt`.
- Run each mutant once and revert it: M-ahead, M-behind, M-cut, M-wait, M-tick, M-order, M-solid, M-crossing. Record the file's sum before, during and after → `mutants-F2.txt`. The sum after must equal the change's.
- Then:
  - `cargo fmt --all -- --check` → `fmt-F2.txt`;
  - `cargo clippy --workspace --all-targets -- -D warnings` → `clippy-F2.txt`;
  - `cargo test --workspace --no-fail-fast` → `suite-F2.txt`;
  - `traffic.rs`'s production count → `size-F2.txt`.

**4. The long runs, on F2, in release.**
- The two hours, the large grid, the two-lane grid and several seeds in full, each to its file. Every check holds.
- The large grid's lines equal F0's.
- The district's figures, compared with F0 seed by seed, with the change counts.
- The wall times.

**5. The drives, on F2.** Section 9, in T-2249's order: capture, compare, explain, re-record only after explaining, then check every drive.

**6. Replays and the game, on F2.**
- The replay twin → `replay-F2.txt`.
- Both game checks → their logs.
- B1 compared with F0.

**7. The manifest, on F2.**
- Diff `manifest-F2.txt` with F0's.
- Only T-2107's files may differ: the five code and data files, `traffic_tests.rs`, any drive recorded again, and, if raised, `traffic.gd` and `exercise.rs`.
- A foreign change means naming the runs that saw it and running them again.

**8. Pages, review and handoff.**
- Make the page changes of section 11, with the docs lint after each page and `track docs touch` for each.
- Run `track check`, and watch for docs.size and docs.gap.closed.
- Run `/track-external-review T-2107`: Codex at max, at most five rounds. Confirmed critical, high or medium correctness findings are fixed, and the steps they touch run again.
- Write the three-part handoff with `--as claude`. It names the evidence, the fingerprints, the rounds, the size and the follow-ups. It says the cross-review that approves the task waits for the owner's word.
- Then set `status=review`. The builder never approves or commits.
