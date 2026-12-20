# T-2107 plan 6: other drivers change lane at fixed places, stage 1 of D-0188

[T-2107](http://127.0.0.1:4400/t/T-2107), plan 6, written 2026-12-13 by Claude Opus 5.5 at max. It implements [D-0188](http://127.0.0.1:4400/decisions#D-0188)'s option D, as decided at 03:05Z, with the reviewer's refinements from round-1.answer.json and round-2.answer.json.

- **Tree fingerprint:** `96495454a5e2e999` at 04:34Z.
- **Under change during this session:** another lane was editing road-network's `lib.rs`, `locate.rs` and `tests.rs`, and sim-core's `street.rs`, `route.rs` and `street_tests.rs`. Section 16 has the hashes and the re-pinned lines.
- **No writes:** read only. No edits, no builds, no git that writes, no advisor.

---

## What changed from plan 5

**The design.** Plan 5 found change stretches in the open road from the geometry ("ChangeRun", nine conditions, drift-gated). Plan 6 uses D-0188's fixed places.

- The generator describes each place and the network checks it at load. The traffic map indexes it once.
- A driver changes lane only there, from one starting snapshot, at most one movement per place, with a fallback route fixed in advance.
- Retired with ChangeRun:
  - condition 9 and its cumulative vertex distances;
  - T3X;
  - T2D and its reachable-boundary rule;
  - T3D and T3B in their old form;
  - RL(b)'s splice-growth fixture.
- Section 2 is new throughout.

**The scope.** Stage 1 only:

- one district place: Main road northbound, between Cross street and Mill lane, verified in section 2.2;
- the two-lane grid;
- a real intended turn and its blocked fallback.

T-2107's full acceptance stays the target. The widening is named in section 11 and is not built.

**Plan 5's high and medium findings, answered:**

| Plan 5 finding | Plan 6 answer |
|---|---|
| Rotating corners: two vans swapping | Each changer's registered extent along the place's axis is widened by e = (wd/2)·1.5W/D, which contains every corner. Opposing swaps cannot happen: one active movement per place. The reviewer's van scene becomes test T-corners, judged by an exact separating-axis check. |
| Simultaneous entrants from one source lane | One begin per place per step, and none while a movement is active at the step's start. Places whose searches could reach each other are refused at load (2.4). The three-car scene becomes T-simultaneous. |
| Route length (66,009 links) | The route cursor and the grant widen from u16 to u32, with a guard at load computed in u64. The reviewer's arrival on `measured_grid(2)` becomes T-66009, driven through snapshot, restore and exit. It is a present defect, fixed here because the route rewrite needs it. |
| T3X: a structural change under densification | Retired. A place is authored, and densify and cut_across keep it. No length or drift decides whether a place exists. |
| The player's front across a cut | On a place's runs, the player is read in the place's own frame: its corners projected on the axis. Behind the junction, a Euclidean lower bound replaces approach(). So T-2107 does not read approach() and does not depend on [T-2319](http://127.0.0.1:4400/t/T-2319). |
| The last tick's overshoot | The window ends at least D + e before the place's end. Path entry implies the complete pose (2.10). T-overshoot tests it, uncut and cut. |
| Restore of future steps | The stored route is always an ordinary chain, the fallback. The intended tail is a separate record, checked at restore together with the window, the fallback, the counter, the cursor and the grant (2.11). |
| The first response is claimed too broadly | Narrowed. The changer's predicted first acceleration covers the plan's own terms. The follower claim covers only the change's own term. Everything else is reported, not asserted (2.12). |
| A literal 60-tick signal | N comes from `change_signal_s` and the tick rate, used everywhere. The data must give a whole number of ticks. |
| The separate stage verdict | [T-2321](http://127.0.0.1:4400/t/T-2321) has its own plan 3 and verdict. This plan asks for one build verdict, on stage 1 alone. |

**Plan 5's missing items, answered:**

- **A test-owned miss observation.** `StepReport` gains change events by identity (Signalled, Began, Completed, Missed).
- **The `Traffic::check` caller at traffic_tests.rs:2325 is untouched.** The pending state counts its own ticks, so restore needs no tick argument.
- **The mutation count.** 25 mutants, with their commands (section 5).
- **The documentation statements.** The one-leader statement, data version 3 → 4, the step's order and the indicator through the movement are all listed in section 7.
- **Exact contact versus penetration.** Overlap means positive penetration under an exact separating-axis test. Touching is not overlap.

**Plan 5's risks, answered:**

- F0 is taken after the quiet check.
- The guard refusal cannot be reached by any network that fits in memory, so it cannot make routes depend on cuts.
- R9 resumption is tested.
- The rear search is bounded by s*_max.
- The checks built on registration are kept beside independent geometric checks.
- Turn shares are reported.
- The F0 and FA captures are both kept.

---

## 0. Level, roles and the order of work

- **Level:** key ([D-0160](http://127.0.0.1:4400/decisions#D-0160)).
- **Plan:** Claude Opus 5.5 at max.
- **Plan review and build:** Codex gpt-6.3-astra at max.
- **Build review:** Claude, when the owner asks ([D-0154](http://127.0.0.1:4400/decisions#D-0154): a different model reviews).
- **Registry writes** belong to the sim-extra session. Nobody approves or commits.
- **If Codex runs out:** go on and mark the task not reviewed.

**Order:**

1. T-2321's fix lands first, under its own plan 3 (section 3).
2. Then the quiet check and F0 for T-2107. The other lane editing road-network and sim-core must be finished and in the tree first. A baseline needs an empty window.
3. Then build steps S1 to S8 (section 6).

## 1. Still needed?

Still needed, and amended by D-0188. Today a driver keeps to the lanes its route follows. The traffic README's gap at `docs/driving-simulator/sim-traffic/README.md:276` says so, and rule 7 at :56 says a driver "never moves into the lane beside".

D-0188 replaces plan 5's design and fixes the order of work: first one district place and the grid, widening only after those runs hold. Nothing in the tree delivers any of it.

---

## 2. The design

### 2.1 The place, in the road network

`road_network::Network` gains `places: Vec<ChangePlace>`, after `routes` (lib.rs:262-277):

```rust
pub struct ChangePlace {
    /// Two points on the line between the two lanes, in their direction of travel: the place's own frame.
    pub stretch: [Point; 2],
    /// The two runs, left and right of that line: each the pieces of one lane, joined end to end, in order,
    /// whole from one junction to the next.
    pub runs: [Vec<LaneId>; 2],
}
```

**The frame.** The unit vector u runs along the stretch and n is its normal. The place coordinate of a point p is `(p − stretch[0])·u`, in f64: `ChangePlace::along(p)`, one function used by the map, the step and the pose. The interval P = [along(stretch[0]), along(stretch[1])] is the broken stretch.

**What `Network::check` adds** (lib.rs:284). It is geometry only and does not depend on cuts. It refuses a place, naming it, unless all of these hold:

1. Each run's pieces are joined end to end, within `JOIN_M` (lib.rs:725, 0.05 m).
2. Each run starts just after a junction and ends just before one: its first piece's predecessors are paths and its last piece's successors are paths. No run starts at an entry.
3. Both runs end before the same junction and start after the same junction.
4. The runs are beside each other going the same way, by `beside` (lib.rs:697). Over P the line between them is `Line::Broken` on both sides.
5. Every point of every piece lies within `JOIN_M` of its line: the separator line offset by the lane's half-width. So the runs are straight and parallel at W = (w_left + w_right)/2.
6. P lies within both runs.
7. Each run has one width.
8. No crossing's area touches either run, by the existing `crosses` (lib.rs:742, used for crossings at :650).
9. No lane piece is in two places. This excludes places that share a gap directly, such as two places on a three-lane road.

`check_owners` (lib.rs:518) refuses a lane id out of range, as rule 15 asks.

**Transforms.**

- `cut_across_with` (transform.rs:46) rewrites each run as the pieces of each original lane, in order, and copies `stretch` unchanged.
- `densify` (transform.rs:11) leaves places untouched: it adds points but no pieces.

**The pack.** `pack::FORMAT_VERSION` goes 2 → 3 (pack.rs:12), since every network's bytes change. Nine struct literals need `places: Vec::new()`:

- district-gen lib.rs:190 and tests.rs:775;
- road-network tests.rs:39, 337, 715 and 825;
- sim-core route.rs:444;
- sim-core street_tests.rs:666 and 807.

### 2.2 The generator and the pilot place

`Description` (district-gen lib.rs:24-45) gains `#[serde(default)] change_place: Vec<ChangePlaceSpec>`, with `deny_unknown_fields`:

```toml
[[change_place]]
street = "Main road"
between = ["Cross street", "Mill lane"]
forward = true            # the street's from→to direction, here northbound
```

**What the generator does.** It lays the place over that segment's two lanes in that direction, for the broken stretch between the two junction boxes.

- It refuses a description where:
  - the direction has other than two lanes;
  - the stretch is solid;
  - a crossing lies on the segment;
  - the two names do not bound one segment;
  - a place is described twice.
- It puts places in one canonical order, by their runs' first lane ids, which the generator's own order fixes. So rule 16 holds. The order test (district-gen tests.rs:652) gains shuffled `change_place` entries.

**`data/worlds/district.toml` gains exactly the entry above.** Verified from the code in this session:

- **The segment.**
  - Main road has 2 lanes each way, 3.25 m wide, at 50 km/h.
  - Cross street (1 lane) gives a box half of 3.25 + 5 = 8.25 m at (0,−400). Mill lane (one way west, 1 lane) gives 1.625 + 5 = 6.625 m at (0,−500).
  - So the segment runs from z = −408.25 to −493.375: 85.125 m.
- **The cut.** Cross's southbound 40 m left-turn approach cuts both directions (lanes.rs:213-232). So the northbound pieces are [0, 40] and [40, 85.125].
- **The lines.** Both pieces are broken northbound (`forward_turn` 0: Mill gives way).
- **The lanes.** Lane 0, the inner, is at x = 1.625. Lane 1, the outer, is at 4.875. The line between them is at 3.25. P is the whole segment, 0 to 85.125.
- **The turns** (junctions.rs:119-123):
  - at Mill, lane 0 goes straight or left and lane 1 straight only;
  - at (0,−600), lane 1 goes right only.
- **Who needs the change.** Lane-1 cars (straight from the south through Cross, or right turners from Cross east) intending left into Mill. Left turners from Cross west already arrive in lane 0.
- **Crossings.** None on the segment. They are at (0,−300) and (75,−400).
- **The fallback.** Straight at Mill in lane 1, right at (0,−600), on to a way out. Finite.

**The grid.** The test helper `measured_grid_with(n, 2)` (traffic_tests.rs:5634) gains places on every third internal segment of each main road, each way, starting with the first. That gives:

| Grid | Places | Use |
|---|---:|---|
| n = 6 | 8 | the tests |
| n = 10 | 18 | the measurement, 100 vehicles |
| n = 24 | 128 | the measurement, 500 vehicles |
| n = 72 | 1,152 | the measurement, 2,000 vehicles |

Every third, because consecutive and next-but-one segments interact (2.4). Main-road segments are 100 − 2·8.25 = 83.5 m. At each main-road junction, lane 0 goes straight or left and lane 1 straight or right, so changes go both ways.

Automatic placement over the whole district is the widening, not built.

### 2.3 The traffic's data

`data/traffic/default.toml` goes from version 3 (:41) to 4.

- `[gaps]` gains `change_signal_s = 1.0`: a lane change begins only after the indicator has been on this long. Grade C, chosen for this slice. The header and version comments are updated.
- `game/tests/traffic_frames_data.toml` follows; `exercise.rs` keeps the two equal.

`TrafficConfig::check` (traffic_data.rs) adds two refusals:

- `change_signal_s` that is not finite and positive;
- a largest `max_accel_mps2` above the smallest `comfort_decel_mps2`. Today 1.8 ≤ 1.8. This is the premise of the follower bound in 2.12, so the data cannot break the argument.

The movement's lateral acceleration is the existing `curve_lateral_mps2` (2.0, default.toml:52).

**No tunable number in code** (rule 23). The cubic's coefficients and the 6 and 1.5 in D and e follow from the curve itself. Rule 21 holds: polynomials and square roots only, and the heading is a vector, never an angle.

### 2.4 The traffic's map: index, feasibility, give-way table

`TrafficMap::new` (traffic_map.rs:241) builds the index once. It uses only what `traffic_map_alone.rs` allows: the road network, the profile, the data and `DT`.

**Per lane piece:** `Option<(place, side, x0)>`, where x0 = `along(piece start)` in f64.

**Per place:**

| Figure | How it is computed | District value |
|---|---|---|
| x_start, x_end per run | `along` of the run's first point and of its last point. Both are original points, identical under cuts. | |
| v_top | The larger run limit times the largest speed factor (1.0) | 13.889 m/s |
| D | v_top·√(6W/a_lat), so the peak lateral demand v²·6W/D² equals a_lat | 43.368042 m |
| e_k, per kind | (wd/2)·(1.5W/D) | car 0.101169, van 0.112410 |
| h_k, per kind | The closed-form maximum of W(3q² − 2q³) + (3W·l/D)(q − q²) − W | car 0.023458, van 0.034800 |
| N | round(change_signal_s × 60), with ticks per second = round(1/DT) = 60 | 60 |

The map refuses unless h_k + wd/2 ≤ min(w)/2: 1.035 ≤ 1.625 for the van. So the body never leaves the two lanes.

**The window, for the front, per kind:**

- first_k = P.start + l_k + e_k;
- last_k = min(P.end − D − e_k, min(x_end) − decide_m).

The decide_m clause keeps every junction decision beyond the window. Today `decide_m` is 40 and D + e is 43.5 at 50 km/h.

Window figures (place coordinates):

| Place | car | van |
|---|---|---|
| District | [4.5012, 41.6558] | [5.5124, 41.6445] |
| Grid | [4.5012, 40.0308] | [5.5124, 40.0195] |

The map also refuses unless last_k − x_start ≥ v_top·N·DT for the longest kind. So a car at top speed can signal on the source run and still begin. In the district, 41.64 ≥ 13.889.

**Each road has one limit per run** (stage 1). So the free term reads one value, and the braking check never walks run pieces.

**Coverage.** The map refuses unless s*_max ≤ `look_ahead_m`, where s*_max = s0_max + v_top·T_max + v_top²/(2√(a_min·b_min)). In the district this is 99.39 m ≤ 150. `coming` lists cars within look_ahead of a path's start (traffic.rs:1235-1245). So the rear search sees every road user that could need a larger gap.

**Fallback per place and side.** From the source run's last piece:

1. the straight path if its target has a finite `to_exit`; else the first path, in the network's successor order, with the least `to_exit`;
2. then the nearest-exit walk, the same rule as the route walk's branch after `max_junctions` (traffic.rs:978-986);
3. checked finite and ending at a way out.

The map refuses a place without one.

**Interacting places, refused.**

- The check: from every place's run ends, a walk forward along paths and runs, bounded by `look_ahead_m`. It flags any path into another place's run whose start lies within that distance.
- What it covers: every reach of one place's front search, and every reach of `coming` behind another's target run.
- The refusal names both places.
- The cost: the walk is local, so this is linear validation with no all-pairs scan, as D-0184 asks.
- Restore builds the same map (lib.rs:184), so the refusal holds there too.
- In the grid, segments k and k+2 are 100 m apart and interact; k and k+3 are 200 m apart and do not.

**The route guard.** B = (max_junctions + max finite to_exit + 2)·(longest run's pieces + 2) + longest fallback, computed in u64. The map refuses unless B ≤ u32::MAX. A network large enough to reach it does not fit in memory, so the refusal cannot make routes depend on cuts.

**The give-way table.** `GiveWay` (traffic_map.rs:126) gains, per place, the rule that a change into a lane gives way to everyone in that lane (`Yield::Me`). It is built in `GiveWay::new` from `network.places`.

`waits_for` (traffic.rs:1869) takes `Way`, either `Path(ConnectorId)` or `Change{place, into}` / `Through{place, side}`. Its signals clause applies only to Path against Path. Existing callers wrap `Path(c)`. One table and one function for every road user still holds, as rule 22 asks.

### 2.5 A driver's record

`Car` (traffic.rs:130) gains `change: Option<Change>`:

```rust
struct Change { place: u32, side: u8, from: u32, tail: Vec<Link>, phase: Phase }
enum Phase { Queued, Pending { signalled: u32 }, Active { x_b: f64, d: f64 } }
```

- `from` is the route index of the source run's first piece.
- `tail` is the intended route after the target run, emptied at begin.
- `x_b` is the centre's place coordinate at begin.
- `d` is the map's D, kept so the pose needs no traffic map. Restore checks it against the map.

**The fallback is no state.** After a miss the car carries no record, and its route is already the fallback.

**Other changes:**

- `step` and `granted` widen to u32: traffic.rs:137 and :149, and the two copies at :1444 and :1510.
- `Arrival` gains the same intent.
- `snapshot::FORMAT_VERSION` goes 11 → 12 (snapshot.rs:19), with its history comment.
- The replay format, 6, does not change.

### 2.6 Routes: the intent and the fallback

"Intended real turns are drawn at arrival" (D-0188). The route walk (traffic.rs:901-1042) changes in one place.

**At each junction**, after the candidates C reach their run ends:

- each candidate whose run is a place run gets a change candidate on the partner run's last piece, if that piece is not in C;
- this happens only if the candidate's history holds no change yet: at most one change per vehicle in stage 1.

**The draw.** Kinds are listed in C's order, then the new kinds. The draw counters are unchanged: 8 for the place, 10 + junctions for the turn, 9 for the end.

- If C offers the drawn kind, no change is used: straight on by default.
- Otherwise the paths come from the change candidates, each linked to its source by a sideways step.

**What `route` returns:** `(Vec<Link>, Option<Intent>)`, where the route is prefix ++ source run ++ fallback[place][side], and the intent holds the tail after the target run.

- With no places, routes are identical to today's.
- At entries, every entry lane is already a candidate, so no change candidate arises and T-2229's lane choice is unchanged.
- The [turns] comment "among the turns that the lanes the vehicle may be on offer" now includes the partner lane.

**What it does to the district.** At Mill, a lane-1 car's kinds become straight and left, so left is drawn at 0.2/0.8 = 25%. Before, lane-1 cars could only go straight. Expect drives with traffic near Mill to differ; section 6 explains each difference.

### 2.7 The movement phase in the step

`Traffic::step` (traffic.rs:319) builds the registration first: `on`, `coming`, `reserved` and the player, as `Snapshot::of` does at :1209-1306. These hold indices, not borrows.

**The movement phase** then reads `&self.cars` and the registration and returns its transitions. Every decision reads the same start-of-step state:

1. **Completions:** an active car whose q ≥ 1, or whose front is off the target run.
2. **Misses:** a pending car whose front is past last_k.
3. **Begins.** A place with an active movement at the step's start admits nothing this step. Candidates are pending cars with signalled ≥ N and the front inside the window. They are sorted by (front's place coordinate descending, identity), the existing tie key for vehicles (traffic.rs:1302-1304). The first that passes admission (2.8) begins; the place takes no other begin this step.
4. **Signals:** a queued car whose front is on the source run becomes pending with signalled = 0. Every pending car that did not begin or miss adds one to signalled, stopping at N.

**Then the phase applies the transitions to the cars:**

- **The rewrite at begin.** route ← route[..from] ++ target run pieces ++ tail.
- **The front's position.** step moves to the target piece containing x_f, with s = clamp(x_f − x0, 0, length).
- **The other fields.** granted and amber are already None (2.8). v is unchanged.

The changed cars' entries in `on` and `coming` are patched in place. Only then are the route-dependent caches built (`free`, `amber`, `ahead`, `winner`; traffic.rs:1197-1205), then the plans. So the movement is decided before the plans that depend on the route, as D-0188 asks.

**No standoff override.** A begin requires `granted` to be None.

### 2.8 Admission

These conditions all read the start-of-step state. One function, `admission(old, ctx, i) -> Admission`, returns every value and the verdict. The begin and the tests both use it.

1. **Signal:** pending with signalled ≥ N.
2. **Window:** first_k ≤ x_f ≤ last_k, where x_f = x0(piece) + s.
3. **Speed:** v ≤ v_top.
4. **Place free:** no active movement at the step's start, and no earlier begin at this place this step.
5. **No junction state:** `granted` and `amber` are None.
6. **Front gap.** Take the nearest road user ahead along the intended route:
   - on target-run pieces, in place coordinates;
   - beyond the run end, (x_end − x_f) plus tail lengths, by the planner's leader logic, factored out;
   - the player on the run, in the place frame.

   The gap from x_f + e must be ≥ s*_c(v_c, v_L). That is the planner's wanted-gap formula, factored out of `idm` (traffic.rs:1449).
7. **Rear gap.** Take the nearest road user behind:
   - on target-run pieces behind x_f;
   - on any path into the target run's start (`on`);
   - in `coming` for those paths, at their distance plus the path's length;
   - the player: in the place frame when on either run; otherwise, within look_ahead of the target run's start, at the Euclidean distance from its outline to that start point plus (x_f − l − e − x_start). The Euclidean distance is a lower bound on any path, needs no cut walk and does not read approach().

   Distance is measured to x_f − l − e. The verdict is `waits_for(Change, Through, Yield::Me, 0, d_F/max(v_F, floor), s*_F/max(v_F, floor))` with `eta_floor`. That is exactly d_F < s*_F.
   - The player uses stand-in values: the largest T and s0, the largest a, the smallest b, and its speed along u (its full speed when off the runs).
8. **Own braking.** The predicted first acceleration after begin must be ≥ −b_c. It is the planner's own terms:
   - the free term on the target lane's desired speed;
   - the IDM interaction with the target leader and with the nearest source-run leader;
   - the lower speeds after the run end along the intended tail within look_ahead: curve speeds and real limit changes only, by T-2321's `before` rule, each at distance (x_end − x_f) plus summed tail lengths, with the 0.3 share.

   Run pieces are never walked, so a cut adds no event. Lines, lights and junction decisions are outside this condition: the window keeps them at least decide_m ahead, and a lane-0 car meets the same ones.

Every braking comparison uses the raw formula on the start-of-step state, in the planner's own f64 arithmetic. So a test's reference and the check use one quantity. That answers plan 5's T3B point.

### 2.9 During the movement

**Registration.** An active changer is registered on two sets of links:

- along its route, with its extent widened to [x_f − l − e, x_f + e];
- on the source-run pieces overlapping that extent, clipped to P.

So every road user in either lane follows it as a leader at its widened rear.

**Following.** The plan for an active changer takes the lower of two accelerations:

- the existing leader search along its route, with gaps from x_f + e;
- the IDM with the nearest source-run occupant ahead of x_f + e, up to the source run's end.

The room clamp, which holds a car 20 cm short of its leader, applies to both. The driving page changes from "one leader" to "the nearest in each of its two lanes while changing".

**Pose,** for q = clamp((x_c − x_b)/d, 0, 1) < 1, with σ = 3q² − 2q³:

- centre = stretch[0] + u·x_c + n̂·(−w_S/2 + W·σ(q));
- heading = the unit vector of u + n̂·W·σ′(q)/d;
- for q ≥ 1, the ordinary pose (`centre_of`, traffic.rs:1068).

It reads only the place's own fields and the car's record, so `vehicles`, `view` and `band_excess` (:581, :638) keep their signatures.

**The jumps at begin and completion** are at most the place check's 5 cm tolerance. In the district and the grid the lanes are exact offsets, so the test asserts below 1 mm there.

**Lateral demand** is v²·6W/d²·(σ″/6) ≤ a_lat, plus at most |a|·1.5W/D while braking: 1.01 m/s² at the emergency 9 m/s². This is visual only; the cars are kinematic.

**The indicator** shows the change side while pending or active (`indicator`, traffic.rs:1135). After completion it shows the intended turn as today. `band_excess` checks an active changer against the band of its two lanes.

### 2.10 Completion, miss and the last tick

**Completion arithmetic.**

- At begin, x_b = x_f − l/2 ≤ last_k − l/2.
- While q < 1, x_f < x_b + D + l/2 ≤ last_k + D ≤ P.end − e < x_end.
- So the front cannot reach the path before q = 1.
- At path entry x_c > x_end − l/2 ≥ x_b + D + e, so q is above 1 and clamped to 1, and the pose is the ordinary one.
- The record is cleared at the next step's start. For that one tick the source registration lingers, which is harmless and conservative.

**A miss** clears the record. The car goes on by its fallback route without waiting for another chance.

**R9.** A movement whose leader stops holds both lanes until it moves on, as any queue does. The test covers resumption.

### 2.11 Restore

`Traffic::check` (traffic.rs:755) keeps its signature and adds these checks:

- **Every route** is a chain of links that follow one another and ends at a way out. step < len in u32, and s ≤ the link's length.
- **Queued or pending:**
  - route[from..] equals the source run, then fallback[place][side], exactly;
  - the tail starts with a path from the target run's last piece and is a chain to a way out;
  - the car's kind has a non-empty window.
  - Queued means the front is before or on the source run. Pending means the front is on the source run, signalled ≤ N and granted is None.
- **Active:**
  - the front is on a target-run piece, or past it with q ≥ 1;
  - x_b lies within [first_k − l/2, last_k − l/2], and x_c − x_b ≥ 0;
  - d equals the map's D bit for bit;
  - granted is None, with at most one active car per place.
- **Waiting arrivals' intents** are checked the same way.
- **Restore builds the map** (lib.rs:184), so the place, interaction, coverage, fallback and guard refusals apply.

### 2.12 Why it is safe, in short

| Claim | Argument |
|---|---|
| A. Full-body clearance | The changer's body stays in its two lanes, since h + wd/2 ≤ w/2. Along u it stays inside its registered extent. Every road user in either lane follows that extent, which lies at or behind the body: the changer is a conservative leader and follower. Two bodies apart on one axis do not touch. Everyone else stays in their own lanes. |
| B. Order | Each lane's road users follow their nearest leader on every link they cover, and the changer is on both lanes from begin to completion. So the order holds in both lanes until the rear clears. |
| C. One movement | One begin per place per step, none while active, interacting places refused. No two admissions read the same gap. |
| D. Gaps at begin | Front ≥ s*_c. Rear ≥ s*_F for every road user that could need it: the search covers s*_max, and look_ahead ≥ s*_max is checked. |
| E. Braking | The changer's predicted first acceleration is ≥ −b_c (condition 8). The follower's added term is ≥ −a_F ≥ −b_F, since s ≥ s*_F and the data checks a ≤ b. What it brakes for anyway (limits, lines, other leaders) is reported, not asserted. |
| F. Progress | A pending driver begins or misses by last_k. The fallback is an ordinary finite route checked at load. Nobody waits for a gap. |
| G. Cuts | Eligibility, windows, run ends, the player's frame, the Euclidean bound and the pose read the place's own points and original points only. The car's own s carries per-piece rounding, about 1e-4 m under cuts and about 1 mm on a densified 200 m diagonal. A comparison within that distance of its threshold is a numerical row under D-0184 (T-2306), never a tolerance. |

### 2.13 Cut and densification

Places are structure; the tests below treat it as rule 13's.

- Rule 13's own test (`the_traffic_does_not_depend_on_how_the_lanes_are_cut`, traffic_tests.rs:856) now runs with the district's place. It uses 40 seeded cuts and densifies at 1 m, for 4 minutes on two seeds, so it asserts identical begin ticks in the district.
- If a begin tick ever differs there, the build stops and records it in D-0184's format, linked to [T-2306](http://127.0.0.1:4400/t/T-2306). Such rows expire when [T-2308](http://127.0.0.1:4400/t/T-2308) lands ([T-2311](http://127.0.0.1:4400/t/T-2311) is inside it).

---

## 3. The T-2321 dependency

D-0188 and [D-0184](http://127.0.0.1:4400/decisions#D-0184) require T-2321's admission check to pass before T-2107 is accepted. This plan depends on T-2321's fix, not on its tests. The fix is plan 3: in the anticipation loop, traffic.rs:1621-1635, only a change of target from the previous link counts, through `before`.

**At S0 the builder reads that loop.**

- **Recommended:** the fix is present, and T-2107's F0 is taken on that tree.
- **Otherwise:** TA2's cut versions carry `#[ignore = "T-2321: …"]` with D-0184's record: seed, inputs, first divergent tick, predicate, expected −0.83538, observed −2.625 and error 1.78962 m/s². T-2107 is not offered for acceptance until TA2 passes in the ordinary suite.

**What TA2 delivers for T-2321**, once green:

- box 1's admission half (admit on the same tick);
- box 2's admission parts: seeded cuts on both sides with no extra braking event, the positive controls, and each driver's safe gap with no overtaking or overlap.

The sim-extra session ticks them.

---

## 4. Tests

Unit and scene tests live in `traffic_change_tests.rs`, a child of `traffic_change.rs`. Long runs, the measurement and rule tests extend `traffic_tests.rs`.

### 4.1 The place, the generator and the map

- **T-place-check** (road-network). Each refusal of 2.1, one per condition. A valid place's cut copy (through `cut_across_with`) and densified copy pass, with runs rewritten and `stretch` identical.
- **T-gen** (district-gen).
  - The district has exactly one place: Main road, northbound, runs of 2 pieces each, P from z = −408.25 to −493.375, lanes at x = 1.625 and 4.875.
  - The generator refuses a one-lane, a solid, a crossed and a duplicate place.
  - The order test gains `change_place`. The grid helper gives 8 places at n = 6.
- **T-map.**
  - The district figures of 2.4 to six decimals.
  - Refusals: s*_max above look_ahead, an empty window, no room to signal, a fallback with no way out, h + wd/2 above w/2, a non-whole signal (1.01 s), interacting grid places at k and k+1 and at k and k+2, the guard on synthetic figures either side of u32::MAX.
  - k and k+3 pass.

### 4.2 TA2 and TB: the dependency and the thresholds

- **TA2** (`a_lane_change_is_admitted_the_same_when_an_unchanged_limit_is_cut`), T-2321's scene as a place.
  - The scene: 200 m runs, source 45 km/h, target 36 km/h, front at 20 m, v = 11, factor 1, a = 1.8, b = 2, pending with signalled = N, nothing else on the road.
  - The place: D = 39.031237, window [4.5124, 160.0]. The decide_m clause binds.
  - Versions: uncut; both cut at 24 m; four seeds of cuts on both sides of the front, all with unchanged limits.
  - It asserts begin at tick 0 in every version, with predicted own acceleration −0.83538.
  - It also asserts that the planner's first acceleration after begin is −0.83538 within 1e-12. Without T-2321's fix the cut versions give −2.625: the dependency, proven.
- **TB** (`the_braking_check_holds_its_threshold_on_a_diagonal_place_however_it_is_cut`).
  - The scene: 200 m diagonal 50 km/h runs, v = 50/3.6, b = 1.8, factor 1. Window [4.5012, 156.5308].
  - **Curve control:** the intended path's curve speed is 3 m/s, set through `tmap.curve`. The threshold is 51.083676 m from the run end. At +1 cm it begins; at −1 cm it refuses.
  - **Lower-limit control:** a 5 m straight path into a 10 km/h lane. The threshold is 51.440329 m from that lane's start, front at 153.559671. At ±1 cm it begins and refuses.
  - **At exactly the threshold:** the uncut verdict is asserted. Any other version's verdict, if different, becomes a D-0184 row.
  - Versions: uncut, seeded cuts, densified at 1 m. Each version records |x_f(version) − x_f(uncut)|, expected under 2 mm.

### 4.3 The district: a real turn and its blocked fallback

- **T-district-turn.** A lane-1 car placed from the south with intent left at Mill, lane 0 clear.
  - It signals from the run's start and begins at the first tick both N and first_k allow.
  - It completes before x_end − e and turns left into Mill.
  - It asserts the ticks, the indicator (left through pending and active), the route after begin, the gaps at begin and the curve demand figures. The test computes the figures from the map and the handoff records them.
- **T-district-blocked.**
  - Version 1: the same car, with a placed car in lane 0 alongside at equal speed through the window. It misses at the first tick x_f > last_k, its route equals fallback[place][1], it never slows for the change, and it leaves within `leave_within_s`.
  - Version 2: the same, with the player crawling alongside in lane 0.
  - Mutants M-miss-wait and M-redraw turn it red.
- **T-district-seeded.** Two seeds × 1 h of the district. It counts intents, attempts, completions and misses at the place, and requires at least one completion and one miss on each seed. It prints turn shares at Mill and at (0,−600).

### 4.4 The grid

- **T-grid.** `measured_grid_with(6, 2)` with its 8 places, two seeds × 30 min.
  - It requires completions left-to-right and right-to-left, every check of 4.7, and every vehicle leaving.
  - It prints attempts, completions, misses, and intended against driven turn shares by seed.

### 4.5 The reviewers' counterexamples, as tests

| Test | Scene | What it asserts |
|---|---|---|
| T-tie | D-0188 round 1's equal arrival: opposing changes at 10 m/s with fronts level | Neither begins while alongside, since each is the other's target occupant. In shifted versions at most one begins. Nobody begins while a movement is active. |
| T-sibling | Round 1's leader in the source lane, its rear 10.125 m ahead at 3.1 m/s, the changer at 50 km/h | Admission refuses (condition 8 with the source leader). A version where the source leader brakes after begin: the changer keeps following it, and there is no overlap by the exact check. Mutant M-source turns it red. |
| T-corners | Plan 5 review's vans: opposite lanes, fronts 20 and 25.66 m, 3.1 m/s, factor 1, a = 1.8, b = 2, T = 0.01 s, s0 = 0.01 m | One begins. The exact separating-axis check passes at every tick. Mutant M-e (e = 0) turns it red. |
| T-simultaneous | Plan 5 review's three 4.4 m cars on clear 50 km/h runs: source fronts 30 and 60.325 m at 10 and 3.1 m/s, a target car at 69.305 m at 3.1 m/s | One begins per step and none while active. The second begins only after the first completes. Mutants M-one and M-busy turn it red. |
| T-overshoot | A 50 km/h car begins at last_k exactly | It completes before x_end − e. A version with the run cut 0.1 m before its end: path entry gives q ≥ 1 and the ordinary pose within 1 mm. |
| T-66009 | `measured_grid(2)`, seed 3393, entry 0, arrival 0, internal runs split into 11,000 collinear pieces (`cut_across_with` with a small minimum) | The 66,009-link route drives through snapshot, restore and exit. Mutant M-u16, a truncating cast, turns it red. |
| T-player-cut | The player on the target run with a cut through its footprint | The front gap and the rear gap equal the uncut world's. Mutant M-player-approach (approach() on the runs) turns it red. |
| T-player-behind | Plan 5 review's scene: the 4.5 m player at 50/3.6 m/s, nose 8 m before a 16.5 m incoming path, the changer at x = 14.9 m at 10 m/s, a cut 10 m before the path | The Euclidean bound reads within e of the true 35 m in both worlds, and the verdict is the same. Mutant M-player-euclid (dropped) turns it red. |
| T-7.2s | A follower 100 m behind at 50/3.6 (7.2 s), the changer at 3.1 m/s, the reference driver (T 1.5, s0 2, a 1.8, b 2) | s* = 62.3211 m: admitted. The follower's interaction term at first response is −0.69911 ≥ −b. At 60 m it refuses. |
| T-window-decide | A two-lane 30 km/h place, where D + e is under decide_m | The decide_m clause binds. No pending car is within decide_m of the junction. Mutant M-decide turns it red. |
| T-R9 | A changer whose target leader stops mid-movement | It stops holding both lanes and resumes when the leader moves. Leave-time failures are reported apart from waiting. |

### 4.6 Rules, snapshots, replay

- **Rule 2:** on the grid, the arrivals (tick, entry, identity, kind, driver) are identical with and without places, and with the player blocking a place.
- **Rule 3:** `the_order_of_storage_changes_no_byte_of_the_state` (:1830) adds the grid with places. A crafted scene puts two candidates at one place on one tick, under shuffled storage. Mutant M-sort turns it red.
- **Rule 6 and 23:** `change_signal_s` is read, checked and versioned, and the data refuses a > b. `the_driver_model_is_its_formula_with_the_datas_numbers` adds N, D and e from the data and the map.
- **Rule 22:** `the_players_car_and_a_vehicle_in_its_place_are_given_way_to_alike` adds a change: the player and a vehicle in its place as target follower get the same verdict.
- **Snapshots:** in every state (queued; pending at signalled 0, mid and N; active; after a miss; a waiting arrival with an intent), snapshot, restore and continue equal the continuous run byte for byte.
- **Damaged snapshots refused**, one per check of 2.11. Mutants M-restore-tail and M-restore-active turn it red.
- **Take-over:** `crates/sim-core/tests/replay.rs` gains `a_take_over_during_a_lane_change_equals_the_continuous_run`, at a tick found from T-district-seeded with one change pending and one active.

### 4.7 The checks after every step (traffic_tests.rs:287-330), extended

- An exact separating-axis check (margin 0, positive penetration counts) on every pair involving an active changer. The existing −0.01 check stays for the rest (:349).
- At most one active car per place.
- The union-band check for active changers.
- No order reversal in either lane of a place.
- Jumps at begin and completion: at most 1 mm in the district and the grid.
- Every pending front on its source run.
- At every begin, predicted acceleration equals the planner's within 1e-9, when no line or junction lies within look_ahead.

The independent geometric checks stay apart from the registration code.

---

## 5. Mutants (25)

Each mutant is applied with a copy of `mutant.py` and must turn the named test red.

| # | Mutant | Turns red |
|---:|---|---|
| 1 | M-window-hi: last_k = P.end − e | T-overshoot |
| 2 | M-window-lo: first_k = P.start | the band check in T-district-turn |
| 3 | M-signal: N = 0 | T-district-turn's begin tick |
| 4 | M-front: no front gap | T-tie, T-simultaneous |
| 5 | M-rear: no rear gap | T-7.2s at 60 m |
| 6 | M-rear-coming: no paths or `coming` in the rear search | a T-rear-junction variant of T-7.2s, with the follower on the incoming path |
| 7 | M-source: no source leader while active | T-sibling |
| 8 | M-register: no source registration | a T-source-follower variant: a follower in the source lane overlaps |
| 9 | M-e: e = 0 | T-corners |
| 10 | M-one: two begins per place per step | T-simultaneous |
| 11 | M-busy: begin while active | T-simultaneous |
| 12 | M-anticip: the old loop | TA2 |
| 13 | M-brake: no tail demands in condition 8 | TB |
| 14 | M-miss-wait: pending past last_k | T-district-blocked |
| 15 | M-redraw: a new route at a miss | T-district-blocked |
| 16 | M-u16 | T-66009 |
| 17 | M-restore-tail | the damaged-snapshot test |
| 18 | M-restore-active | the damaged-snapshot test |
| 19 | M-interact: no interaction refusal | T-map |
| 20 | M-sort: storage order | the rule 3 crafted scene |
| 21 | M-player-approach | T-player-cut |
| 22 | M-player-euclid | T-player-behind |
| 23 | M-pose-jump: the target line at begin | the jump check |
| 24 | M-fallback-load: no finiteness check | T-map |
| 25 | M-decide: no decide_m clause | T-window-decide |

---

## 6. Build steps, runs and evidence

**Evidence folder:** `.git/claude-handover-2026-12-06/sim-extra/T-2107/build/`. The builder copies T-2250's scripts there (fp.sh, runc.sh, drives.sh, longrun.sh, mutant.py, quiet.sh, game.sh, pagesize.ts) and changes every hard-coded path, `runc.sh`'s evidence path included. Before the first run, `grep -l T-2250` over the copies must be empty.

Everything runs inside `nix develop` from the repository root. Exit codes are captured to files, never read through pipes. `cargo test` runs with `--no-fail-fast` beside other lanes.

**Build steps:**

| Step | Work |
|---|---|
| S0 | Check the T-2321 precondition (section 3). Quiet check: no running verify and no other lane's edits in these crates. Take F0: fingerprint, the hashes of section 16, `baseline.py capture` of all district drives (T-2151's method), the district pack. |
| S1 | The place in road-network, cut_across, the check, pack v3, T-place-check. |
| S2 | district-gen's description, laying, the pilot entry, order, T-gen, the grid helper. |
| S3 | Data v4 and its two refusals. |
| S4 | The map: index, figures, window, coverage, fallback, interaction, guard, give-way. T-map. |
| S5 | Car record, u32, snapshot v12, route walk and split, restore. Route and snapshot tests, T-66009. |
| S6 | Movement phase, admission, registration, following, pose, indicator, `StepReport` events. TA2, TB, district, grid and the counterexample tests. |
| S7 | Checks extended; the runs below; mutants. |
| S8 | Pages, sizes, handoff. |

**Runs:**

- **R1, hermetic:** `cargo test --manifest-path driving-simulator/Cargo.toml -p road-network -p district-gen -p sim-core -p sim-server --no-fail-fast`, and the push gate's hermetic tests for these paths.
- **R2, long runs** (release, ignored):
  - `traffic_keeps_its_rules_for_hours` (5 seeds × 120 min, the district with its place);
  - a new `traffic_with_lane_changes_keeps_its_rules_for_hours_on_the_grid` (6-grid, 2 seeds × 120 min);
  - the player's full twin.
- **R3, cost with the player present:** a sibling of the ignored measurement at traffic_tests.rs:5671, same population method and seeds.
  - Sizes: n = 10, 24 and 72 for 100, 500 and 2,000 vehicles, `measured_grid_with(n, 2)` plus places.
  - The player crawls at 1 m/s along a central main-road lane and restarts, like case 7 of `players_car_among_the_traffic` (:922).
  - It prints the existing columns plus intents, attempts, begun, completed, missed and the miss share.
  - It times `Traffic::step` and the physics step separately.
  - Controls: the same two-lane grids with no places and the player present, which isolates the movement's cost; and the original reference, run unchanged.
  - D-0188 sets no bar. A median difference above 10% at 2,000 vehicles is explained in the handoff. Publication with repeats stays with [T-2305](http://127.0.0.1:4400/t/T-2305).
- **R4, drives:** capture FA and compare with F0 (`baseline.py compare`, `added.py compare`), then explain every first divergent tick. Expected: the pack fingerprint, and traffic near Mill. A scenario expectation such as `district-contact.toml`'s `expect_faults` changes only after its difference is explained in the handoff. D-0188 says scenario inputs need not be replaced. F0 and FA are both kept.
- **R5, game checks:** the game checks that draw traffic, after the data change (game.sh). The game itself does not change.
- **R6:** the 25 mutants.
- **R7, docs:** `pageSize` of every page touched, docs lint, sentences of at most 35 words. `track check` is for the sim-extra session.
- **R8:** the closing fingerprint and hashes.

---

## 7. Pages

The page budget is 20,000 (`PAGE_BUDGET`, docshape.ts:39). Sizes are by `pageSize`, measured this session.

| Page | Now | Change | Expected |
|---|---:|---|---:|
| sim-traffic/README.md | 19,828 | See below | ≤ 20,000 |
| sim-traffic/driving.md | 6,420 | A new "Lane changes" section: places, signal, window, admission, movement, pose, miss, one leader per lane while changing | ~10,000 |
| sim-traffic/routes.md | 2,072 | Change candidates, the intent, the fallback, Mill's 25% | ~3,000 |
| sim-traffic/checks.md | 15,665 | 4.7's checks, the new long run, the counterexample tests | ~16,800 |
| sim-traffic/step-cost.md | 4,980 | The variant's command and what it prints; T-2305 publishes | ~5,600 |
| sim-world/README.md | 19,788 | One sentence in "What a network holds" (~140 bytes); pack version 2 → 3 at :189 | ~19,930 |
| sim-world/generator.md | 7,251 | `[[change_place]]`, its refusals, the pilot | ~8,500 |
| sim-core/README.md | (net 0) | Snapshot format 11 → 12 at :156 | net 0 |
| modules.md | 11,823 | Front matter adds `traffic_change.rs`; "The traffic's split" names it; a contract for `sim-core/traffic_change` | ~13,300 |
| system-model.md | 19,930 | No edit | 19,930 |

**sim-traffic/README.md, line by line:**

- Rule 7 (:56) → "…moves into the lane beside only at a lane-change place the generator lays, one so far in the district". Marked T-2107.
- Rule 9 (:58) gains "while changing lane, the nearest in each lane".
- Rule 18 (:67) gains "and through a lane change from its signal".
- "One step" (:163) gains "lane changes are decided from it before any plan".
- "How a driver decides" (:186): "one leader (in each lane while changing)".
- "Where" (:285) gains `traffic_change.rs`.
- Version 3 → 4 (:113).
- The gap line at :276 is removed.
- To stay under budget, "What one step costs" (:178-182) shrinks to a pointer to step-cost.md, which already holds its figures. That frees about 200 bytes.
- If the page still measures over 20,000, the builder stops and reports. No fact is cut.

**system-model.md.** Rule 13's text is unchanged. Its "Kept by" test now runs the district with its place.

---

## 8. Sizes and modules

**New file:** `crates/sim-core/src/traffic_change.rs`, about 450 production lines. It holds the record, the movement phase, admission, the movement's registration and following, the pose and the restore checks. It is a child of `traffic.rs` (`#[path] mod change;`, `use super::*`), the same module for layering. Rust lets a child read its parent's private types, so no type moves, and modules.md's "the snapshot's types would need a module below both" (:71-73) stays true.

Production lines, before and after:

| File | Now | After | Note |
|---|---:|---:|---|
| traffic.rs | 2,031 by this session's count (the table's 2,006 is from 2026-12-10) | ~2,130 | Under the 2,500 trigger |
| traffic_map.rs | 507 | ~720 | |
| traffic_data.rs | 185 | ~200 | |
| road-network lib.rs | another lane is changing it | +~110 | |
| transform.rs | | +~30 | |
| district-gen | | +~80 | |

The figures are re-measured with `tools/module-graph.py` and handed to the sim-extra session for `project/module-sizes.yaml`. `track build` writes the table, which is tool-written. Tests go to `traffic_change_tests.rs`, which is not counted.

**The public Rust surface changes:**

- `road_network::ChangePlace`, `Network::places`, `ChangePlace::along`;
- `TrafficConfig.gaps.change_signal_s`;
- `StepReport` change events, crate-visible.

`Traffic::check`, `vehicles`, `view` and `band_excess` keep their signatures.

---

## 9. Performance, authorization and boundaries

**Performance.**

- **At load:** the index is O(run pieces). The interaction walks are local, bounded by look_ahead. The fallbacks are one walk per place side.
- **Per step:** one branch per car on its record. Admission work happens only for pending cars past the signal, inside the window, with their place free.
- **Searches are bounded:** the rear search by s*_max (99.39 m) and at least 0.5 m pieces, the front search by look_ahead, both through the existing registration.
- **x_f** is x0 + s, with no projection per tick.
- **The extra registration** is proportional to the number of active changers.
- **The bound:** R3 measures it with the player present against the no-place control.

**Authorization.** None changes. This is offline simulation state: no network surface, no account data, no personal data. The snapshot carries only the traffic's state.

**Boundaries** ([D-0098](http://127.0.0.1:4400/decisions#D-0098)).

- **Owned:**
  - road-network owns the place and its geometry check;
  - district-gen owns placing;
  - `traffic_data` owns `change_signal_s`;
  - `traffic_map` owns the index, feasibility, interaction, fallback, guard and give-way entries;
  - `traffic` and its child `traffic_change` own the record, the phase, admission, the movement and restore.
- **The seam for the widening:** the same movement and miss rule with more places, and the interaction refusal replaced by a joint admission. That is D-0188's Boundaries.
- **What migrates:** pack v3 (drives rerun and explained), snapshot v12 and data v4. Old snapshots are refused by version, as today.
- **Blast radius:**
  - road-network, district-gen, sim-core's data, map and traffic;
  - the snapshot format;
  - the traffic and world pages;
  - rule 13's test, run with a place;
  - the recorded district drives;
  - [T-2303](http://127.0.0.1:4400/t/T-2303) to T-2306.

---

## 10. T-2303, T-2304, T-2305 and T-2306: how they change (not edited here)

These are described for the sim-extra session and the owner. Nothing is filed or edited without the owner's word.

**T-2303:**

- Box 6 (:70), "each miss keeps the current lane and redraws only its legal turns from fresh per-driver counters", becomes "each miss takes the place's fallback, checked at load, with no redraw".
- Box 2's "until the front is in the new lane" (:66) becomes "until the rear clears (the movement completes)".
- Box 4's "redraw decisions" (:68) becomes "fallback decisions".
- Box 1's `change_within_m` does not exist in stage 1. The window and the braking check take its role.
- Several changes per route, bends, preparing more than one junction ahead, three lanes and joint admission at interacting places stay T-2303's.

**T-2304:**

- Its Why (:58), "continues and draws another turn", becomes "continues by the place's fallback".
- Its share's numerator and denominator become misses over attempts, both counted from `StepReport`.
- Cooperation keeps one movement per place and the rear-clearance rule.

**T-2305:** R3's variant likely delivers box 1's code. Box 2, publication with repeats, stays.

**T-2306:** it holds any numerical rows from TB's exact-threshold case and rule 13's test, in D-0184's format.

---

## 11. The next stage: widening (plan 7, not built)

District-gen places every eligible two-lane same-direction broken stretch automatically. A stretch is eligible when its windows are non-empty, it has room to signal, no crossing and uniform limits.

Plan 7 also covers:

- interacting places, either excluded as now or admitted jointly from the starting snapshot;
- places on entry runs and on runs with limit changes beyond P;
- more drives rerun;
- cost measured again;
- T-2107's full acceptance ticked once those runs hold.

---

## 12. Risks and limits

- **The district changes.** At Mill a quarter of lane-1 cars now intend left, and some miss onto the fallback. Drives near Mill differ. R4 explains each; nothing is re-recorded unexplained.
- **Nearest-exit skew.** Misses all take one fallback, which concentrates turns. The grid test, the district test and R3 report it by seed.
- **Conservative misses in dense traffic.** This is D-0188's stated cost, and T-2304 answers it.
- **Stops mid-change near the line (R9)** are accepted, like a queue.
- **Threshold flips under cuts** are possible within about 1e-4 m, and about 1 mm densified on long diagonals. Each one is a D-0184 row, never a tolerance.
- **A fast player near a place's target start but not heading into it** can hold begins: the Euclidean rule is conservative. Misses only.
- **traffic.rs grows to about 2,130 lines**, nearer the trigger. The child file is the relief.
- **Another lane** is editing road-network and sim-core's street and route files. S0 waits for it.

## 13. What is cut from stage 1

- Automatic placement: the widening.
- Interacting places: refused at load.
- Places on entries, crossings, curves, mixed limits, mixed widths, or three-lane roads (a piece in two places): refused.
- More than one change per vehicle: T-2303.
- Slowing to merge and letting in: T-2304.
- Trucks ([T-2180](http://127.0.0.1:4400/t/T-2180); none today).
- The follower's total first response: reported, not asserted.
- Lines, lights and junction decisions: outside condition 8.
- Publication of cost: T-2305.

Nothing that could not be argued simply was kept. The player behind the junction reads a Euclidean bound instead of approach(), which removes the T-2319 dependency.

## 14. Acceptance handling and the handoff draft

**Recommended:** T-2107 stays `in-progress` after stage 1, with a progress log, and the widening gets plan 7 within T-2107. Its four boxes stay unticked as the target, since D-0188 keeps the full acceptance. The alternative, filing the widening as its own task, waits for the owner's word.

**Draft for `track log T-2107 --kind progress --as claude`:**

> **What:** stage 1 of D-0188: a lane-change place type in the road network, the generator and its check; one district place (Main road northbound, Cross street to Mill lane) and places on the two-lane grid; the map's index, windows, fallback, interaction refusal, route guard and give-way entry; the movement phase, admission, the movement and the pose; snapshot v12, pack v3 and data v4.
>
> **How verified:** [hermetic suites, the long runs, R3's figures, the drive comparison with each difference explained, the game checks, 25 of 25 mutants red, page sizes — filled in from the evidence folder]. TA2 green, so T-2321's admission parts can be ticked.
>
> **What was skipped:** the widening (plan 7), interacting places, several changes per vehicle, cooperation, cost publication (T-2305), the build review by Claude (when the owner asks).

**links.code for the sim-extra session:**

- road-network: `lib.rs`, `transform.rs`, `pack.rs`, `tests.rs`;
- district-gen: `lib.rs`, `lanes.rs` (only if laying needs it), `tests.rs`;
- `data/worlds/district.toml`, `data/traffic/default.toml`, `game/tests/traffic_frames_data.toml`;
- sim-core: `traffic.rs`, `traffic_change.rs`, `traffic_change_tests.rs`, `traffic_map.rs`, `traffic_data.rs`, `snapshot.rs`, `traffic_tests.rs`, `route.rs`, `street_tests.rs`, `tests/replay.rs`.

## 15. Questions for the plan reviewer

1. Is the interaction refusal's reach, look_ahead forward to a path's start, enough for both the front search and `coming`?
2. Is the Euclidean bound for the player behind the junction acceptable as cut-independent and conservative?
3. Is the a ≤ b data premise acceptable as the follower bound's ground?

## 16. Hashes (first 16 hex of SHA-256)

**Tree fingerprint:** `96495454a5e2e999` at 04:34Z. It was `c317271ad6f08556` at 04:03Z.

road-network `lib.rs` changed twice during this session, by another lane: 745 → 756 → 759 lines. As of 04:34Z it hashes `e5bbf93fa799f993`. Re-pinned lines:

- `Line` :43, `Side` :51, `Beyond` :57, `Network` :262, `check` :284, `check_owners` :518;
- the crossing check :650, `beside` :697, `BESIDE_M` :721, `JOIN_M` :725, `gap` :728, `crosses` :742.

At 04:34Z the other lane had also touched `locate.rs` and `tests.rs` in road-network, and `street.rs`, `route.rs` and `street_tests.rs` in sim-core.

**At 04:03Z:**

| Hash | File |
|---|---|
| efb62af4562dd571 | traffic.rs (2,235 lines; same at 04:34Z) |
| 08add5d6c9eb6553 | traffic_tests.rs (same at 04:34Z) |
| 0cd281d787479010 | traffic_map.rs (same at 04:34Z) |
| abba2de95440fb9b | traffic_data.rs |
| b230bcb72349bcbf | snapshot.rs |
| 9acdea7c0f9824ff | sim-core lib.rs |
| 8803f3c8afe3674d | replay.rs |
| 9288b77252541b96 | data/traffic/default.toml |
| df7cd3ffe1646455 | traffic_frames_data.toml |
| b2143cf3cb958361 | district.toml |
| 1799a9fe48018329 | district-gen lib.rs |
| 3d57a63ee21dd9b2 | lanes.rs |
| ad986e32166f69d1 | junctions.rs |
| 284db918bdb4f430 | pack.rs |
| b58b53b5b10b741d | transform.rs |
| 3debccfbcee361cf | D-0188.md |
| 16e80cd5373bec15 | D-0188 round-1.answer.json |
| baaa97dc6b7146b1 | D-0188 round-2.answer.json |
| 29a3f8431c74cc35 | plan-5.md |
| 5676512dfd00e9ea | plan-5.answer.json |
| a901735cd59ca00a | T-2321 plan-3.md |
| dc62bb71c92031f8 | T-2107.md |
| cd66d317590a3d4e | T-2303.md |
| 9063d5d15ba623d9 | T-2304.md |
| 7771fd8e10da09d5 | T-2305.md |
| d3fffc31374a684b | T-2321.md |
| c057e80e458f7fe4 | D-0184.md |
| 8ddd71bad2211663 | sim-traffic/README.md |
| 63f01d3a2f581c33 | driving.md |
| 1fb7d03e9afd63e8 | routes.md |
| 3ea34c62521a114c | checks.md |
| 5b4b3e2f4425c50e | step-cost.md |
| e77c2de1861617c9 | sim-world/README.md |
| 8c6a6e70b3179ac0 | generator.md |
| 8d340d15bfc1dc7e | modules.md |
| d423c6f88957012a | system-model.md |
| 242ab00a56b22326 | module-sizes.yaml |

**At 04:34Z:**

| Hash | File |
|---|---|
| 920b73d3be74123b | tests/traffic_map_alone.rs |
| 8219596ab3cc7311 | tests/traffic_modules.rs |
| 19f7c6aeaffca12e | tests/replay.rs |
| 21b924c48b78e2d0 | road-network tests.rs |
| 473b08e14688bc74 | district-gen tests.rs |
| ff7b276aebb2736a | sim-core route.rs |
| a1a02302e9f454ab | street_tests.rs |
| 8f4cb072d3c2b7c8 | district-contact.toml |
| 173fa9ca2b591be2 | T-2151 baseline README.md |
| 45d360bf3a92faf1 | docshape.ts |
| 5c22d85f56ac9457 | sim-core/README.md |
| 704ef2a7acc5c899 | sim-traffic/messages.md |
| 187c7a7f01ae0981 | T-2319.md |
