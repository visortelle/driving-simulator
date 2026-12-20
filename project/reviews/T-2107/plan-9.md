# T-2107 plan 9: stage 1a, lane-change places on the narrower domain

This plan is for [T-2107](http://127.0.0.1:4400/t/T-2107). Claude Opus 5.5 wrote it on 2026-12-13, at max effort. It works under [D-0188](http://127.0.0.1:4400/decisions#D-0188) and answers the plan-8 review (`project/reviews/T-2107/plan-8.answer.json`, verdict revise). It follows the owner's choice logged at 06:49Z on T-2107's work log: narrow what a place accepts so the pilot can go ahead now, with [T-2308](http://127.0.0.1:4400/t/T-2308) later for diagonal streets.

- **Tree fingerprint:** `e3437ad9f631e86c` at 07:35Z, over 170 files. Since `0ce76742d8f7818b` (05:41Z), seven files changed, all of them traffic work:
  - sim-core `traffic.rs`, `traffic_tests.rs`, `traffic_map.rs`, `traffic_data.rs`, `lib.rs` and `tests/traffic_setup.rs`;
  - sim-server `tests/scenarios.rs`.
- **Re-read:** stage 1a edits `traffic_map.rs` and sim-core `lib.rs`, so I re-read both at 07:35Z.
- **How it was written:** read only, no edits, no builds, no advisor. Some f32 arithmetic was checked with a Python emulation (scratch scripts, not evidence).

## What changed from plan 8

**The domain.** A run's pieces now join exactly, and a run's ends sit exactly on the frame's ends.

- **Joins:** piece k's last point equals piece k+1's first point, bit for bit.
- **Ends:** the run's first and last points have the stretch's axis coordinates, compared as values.
- **What follows:** the partition's boundaries are the shared points. Each piece's owned interval is its own extent, and s_0 = 0 and s_m = L hold exactly.
- **What stays:** `check_owners`' 5 cm tolerance stays where it is for every other join.

**The owner's second part, and where it lives.** "No cut shorter than the join tolerance" lives in the transform (2.3, rule 6).

- `cut_across_with` refuses (panics) when a kept cut would leave a piece of a place's run shorter than `JOIN_M`.
- A place check that refused short pieces would refuse cut networks that pass with places cleared, which breaks equivalence.
- A refusal by parameter would break tests whose short cuts never touch a place, such as street_tests.rs:1291 and route.rs:540.
- Its role in the proof: it keeps every cut-made run piece above the new order floor of 1/128 m (2.3). The pairing and envelope arguments no longer need it.

**H1, the partition.**

- With exact joins and order inside pieces, the starts strictly increase from 0 to L. No overhang exists.
- The reviewer's network has a 1/32 m join overlap, so it is refused as "place 0: joins" before any cut, while its cleared network passes.
- Its cut, with a 0.005 m minimum, would leave a 0.03125 m run piece, so the transform refuses it.
- Equivalence is now defined against the network with places cleared, checked on its own (2.3).

**H2, pairing.** The reviewer offered "a consistent pairing rule using the owned intervals". This plan takes it.

- `cut_across` names a run piece's facing neighbour by the place's frame: the piece of the original neighbour lane whose interval holds the piece's frame midpoint.
- Outside that lane, the name is its first or last piece, exactly as `beside` (transform.rs:126-135) does with stations.
- Positive overlap is then exact, with no rounding argument (2.3).
- The reviewer's H2 network is refused as "joins", and its cut by the transform (pieces of 0.0390625 and 0.0234375 m).

**H3, the envelope.** E_r is now [c_r ± (w_r/2 + `CLEAR_M`)] × [−(w_r/2 + `CLEAR_M`), L + w_r/2 + `CLEAR_M`].

- locate claims a point only within half a width of a lane's centre line (locate.rs:400).
- Every run point lies in {c_r} × [0, L].
- So E_r holds everything locate can give a run lane, whatever locate.rs:414-440 decides at ends and short pieces.
- The reviewer's H3 network is refused as "joins". Its crossing, at s 85.25 to 85.375, now meets E_r.

**The f32 argument.** Plan 8's half-ulp claim is withdrawn.

- **Exact, with no rounding argument:** frame, lanes, ownership, chain, straight, joins, ends, pairing, lines, domain and crossing all carry over under every equivalent transform.
- **Bounded:** only the order floor carries an error budget. It covers `crossing`, `cumulative`, the t division, `point_at` and densify's interpolation.
- **The envelope's slack:** below 1e-3 m against `CLEAR_M` = 1/16 m.
- **Enforced:** the budgets hold inside limits the place check enforces: frame within 2,048 m of the origin, run points at least 1/128 m apart. The transforms enforce the cut minimum and a densify step of at least 1/32 m on networks with places.

**Kept from plan 8:** the axis rule; pairing by overlap of owned intervals, with reciprocity left to `check_values`; authored ends copied by `cut_across`; `CLEAR_M` = 1/16; the index; pack v3.

**What got simpler:**

- cover, whole and the overhang tolerance merge into one exact "ends" condition;
- x0 is the piece's first `along` for every piece;
- the envelope reads only the frame, c_r and w_r, which no transform changes, and no longer depends on locate's end logic;
- M-gap, M-cover and M-whole retire;
- the constants stay private;
- the index is a `pub(crate)` field, like the rest of `TrafficMap`.

**What was added:**

- the order floor (1/128 m) and the frame bound (2,048 m);
- in `cut_across_with`: one shared point per cut; run pieces kept as their two ends; facing names by the frame; the short-piece refusal;
- in `densify`: a refusal of steps below 1/32 m on networks with places.

**The mediums.**

- **M4:** every capture reads its own pack through an absolute `--worlds` folder (sim-server/tests/scenarios.rs:57-64).
- **M5:** source manifests are kept apart from output records. Each pack is generated before its capture's opening manifest, and the v2-to-v3 change is recorded as allowed. A new F0 is made only from the original sources, by a hash-checked swap.
- **M6:** the cleared-network precondition applies only to place-validator refusals. The reversed-order case swaps the runs, so it reaches "order". A lane in two places is asserted at "place 1". M-boundary and M-end run through sim-core's `piece_at`.

**The missing items.**

- the seeded transform class;
- envelope tests through `RoadMap::locate_lane` on both axes and both directions;
- Debug on `PlaceIndex` and `Run`;
- bounds-first `partition`;
- the full `piece_at` matrix;
- M-x0 checked against the Slot;
- the costs corrected;
- wrappers kept apart from programs, and expected nonzero statuses handled;
- game inputs added to the manifest;
- the README inventory;
- the diagonal admission regression explicit in 1b's acceptance dependencies (9a).

**Corrections:**

- The minimum is caller-supplied (verified false 14).
- Midpoint naming does not imply owned overlap under a join overlap (15). That case is now out of the domain.
- The traffic page's gap is at sim-traffic/README.md:280.
- `traffic_map.rs` changed at 06:49Z; the builder re-measures it.

## 0. Level, roles, order and window (replaced)

- **Level:** key ([D-0160](http://127.0.0.1:4400/decisions#D-0160)).
- **Plan:** Claude Opus 5.5 at max.
- **Plan review and build:** Codex gpt-6.3-astra at max.
- **Build review:** Claude, when the owner asks ([D-0154](http://127.0.0.1:4400/decisions#D-0154)).
- **Registry writes:** the sim-extra session's, including the stage-1a build verdict before the first edit. Nobody approves or commits. If Codex runs out, go on and mark the task not reviewed.

**The window.**

- **[T-2321](http://127.0.0.1:4400/t/T-2321) and [T-2322](http://127.0.0.1:4400/t/T-2322)** are in review. Their edits since 05:41Z include `traffic_map.rs` and sim-core `lib.rs`, which 1a also edits.
- **[T-2088](http://127.0.0.1:4400/t/T-2088)'s Codex review** is running and may edit traffic code.
- **What the builder does:** it copies every file it will touch before the first edit (`$B/orig`). It takes F0 only after T-2088's review has ended and a quiet check finds no cargo, rustc or Codex process on the tree. No comparison may straddle a traffic change; the manifests decide (section 5).
- **[T-2307](http://127.0.0.1:4400/t/T-2307)** is in review on road-network `lib.rs`, `locate.rs`, `tests.rs` and sim-core `street.rs`, `route.rs`. Stage 1a touches only `lib.rs` of these, in three small places.

## 1. Scope (replaced)

**Still needed.** No place type exists today. [D-0188](http://127.0.0.1:4400/decisions#D-0188)'s first stage needs one before any movement. Stage 1a builds the structure on the narrower domain and leaves behaviour untouched: no driver reads a place.

**In this stage:**

- road-network: `ChangePlace`, its frame along x or z, its partition and its check;
- road-network transforms: `cut_across_with` keeps authored ends, shares each cut point, keeps run pieces as their two ends, rewrites runs, names facing neighbours by the frame and refuses run pieces below `JOIN_M`; `densify` refuses steps below 1/32 m on networks with places;
- pack v3;
- district-gen: the description, its canonical order and placing, the pilot entry and its provenance;
- sim-core: the fallible TrafficMap index;
- one line in one existing sim-core test (3);
- tests, mutants, the 38 drives run again, pages.

**Not in this stage:** section 9, section 9a and the non-guarantees in 2.7.

## 2. Design

### 2.1 The place (replaced)

```rust
/// A lane-change place: two runs of lanes side by side going one way, and the line between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChangePlace {
    /// The two ends of the line between the runs, in travel order: the place's frame.
    pub stretch: [Point; 2],
    /// The left and the right run: one lane's pieces each, joined exactly end to end, in travel order,
    /// junction to junction.
    pub runs: [Vec<LaneId>; 2],
}

pub struct Frame { /* axis: 0 or 1, sign: ±1.0, origin: [f64; 2], length: f64 */ }

impl ChangePlace {
    pub fn frame(&self) -> Result<Frame, String>;
    /// The run's piece starts over P = [0, L]: each piece's first `along`, then L.
    pub fn partition(&self, network: &Network, side: usize) -> Result<Vec<f64>, String>;
}
impl Frame {
    pub fn along(&self, q: Point) -> f64;
    pub fn offset(&self, q: Point) -> f64; // positive to the left of travel
    pub fn length(&self) -> f64;           // L
}
```

**The frame.** Unchanged from plan 8. Take a = stretch[0] and b = stretch[1], in f64.

- The frame runs along axis k when a and b share the other coordinate as values and differ in coordinate k.
- along(q) = sign·(q[k] − a[k]), and L = |b[k] − a[k]|.
- The left normal of travel (u_x, u_z) is (u_z, −u_x). So:
  - for a frame along z, offset(q) = sign·(q_x − a_x);
  - for a frame along x, offset(q) = −sign·(q_z − a_z).

**The partition.**

- s_k = along(first point of p_k) for 0 ≤ k < m, and s_m = L.
- The check (P6) makes s_0 = 0 exactly and every s_{k+1} = along(last point of p_k).
- Piece k owns [s_k, s_{k+1}), which is its own extent. The last piece also owns L.

**`partition` is bounds-first.** It returns `Err` naming the condition, before any indexing, for:

- a side above 1;
- an empty run;
- a lane id out of range;
- a frame that fails.

`Frame::along` and `partition` are the one coordinate. The validator, `cut_across`, the index and stage 1b all read it.

**The network.** `Network` (lib.rs:262-277) gains `pub places: Vec<ChangePlace>` after `routes`. `lib.rs` gets three edits:

- the field;
- `mod place;` with `pub use place::{ChangePlace, Frame};`;
- in `check` (:284-287), `self.check_values()?; self.check_owners()?; place::check(self)`.

Nothing changes inside `check_values`.

### 2.2 The validator (replaced)

Every refusal reads `place {p}: {condition}: {detail}`, where p is the place at which the condition is found. The condition is one of: frame, lanes, ownership, chain, straight, order, joins, ends, pairing, lines, domain, crossing.

**What it can rely on.** It runs after `check_values` and `check_owners`, so it may rely on three things:

- every existing reference is in range;
- every side reference is named back;
- consecutive centre-line points are distinct (lib.rs:299-302).

**The constants.** All arithmetic is in f64, from the f32 points. The private constants in `place.rs` are:

- `CLEAR_M` = 1/16 m;
- `MIN_STEP_M` = 1/128 m;
- `FRAME_BOUND_M` = 2,048 m.

1. **P1, frame.**
   - All four stretch coordinates are finite and within ±`FRAME_BOUND_M`.
   - The frame runs along x or z, and L > `JOIN_M`.
   - A slanted frame is refused as "not along x or z".
2. **P2, lanes.** Both runs are non-empty. Every id is checked with `get` before any indexing.
3. **P3, ownership.** No lane is in two runs. One pass fills `owner: Vec<Option<(place, side, k)>>`, sized by the lane count. A repeat is refused at the place where it is met.
4. **P4, chain.** Plan 7's V3, unchanged:
   - links inside a run are exactly `[Lane(k+1)]` and `[Lane(k)]`;
   - the first piece is entered only from junction paths, and the last piece leads only into junction paths;
   - both runs come from one junction and lead into one junction;
   - a run listed out of order fails here.

   It reads each run piece's `previous` and `next` lists once.
5. **P5, straight.**
   - Every point of every piece of run r has the same lateral coordinate c_r, compared as values.
   - offset(c_r) is within `JOIN_M` of +w_r/2 for the left run, or −w_r/2 for the right.
6. **P6, order, joins and ends**, checked in that order:
   - **order:** inside every piece, `along` increases by at least `MIN_STEP_M` from each point to the next;
   - **joins:** piece k's last point equals piece k+1's first point, bit for bit in both coordinates (`to_bits`);
   - **ends:** the run's first point has stretch[0]'s axis coordinate, and its last point has stretch[1]'s, compared as values.

   Together they give 0 = s_0 < s_1 < … < s_m = L. Every point of the run lies in {c_r} × [0, L].
7. **P7, pairing.**
   - Each left piece's `right.beyond` is `Lane{x, same_direction: true}`, with x in the right run.
   - x's owned interval must overlap the left piece's by a positive length. Each right piece's `left.beyond` is checked the same way.
   - `owner[x]` gives x's run and k in constant time, and the run's partition gives x's interval.
   - Reciprocity stays `check_values`' job. The pairs then form an order-keeping bijection.
8. **P8, lines.** `Line::Broken` sits on the left run's right side and the right run's left side, on every piece.
9. **P9, domain.**
   - The outer sides are not same-direction lanes.
   - All pieces are on one street.
   - `width` (bit for bit), `kind` and `speed_limit_kmh` (bit for bit) are uniform within a run.
10. **P10, crossing.**
    - **The envelope.** E_r is the closed rectangle laterally from c_r − w_r/2 − `CLEAR_M` to c_r + w_r/2 + `CLEAR_M`. Along the frame it runs from −(w_r/2 + `CLEAR_M`) to L + w_r/2 + `CLEAR_M`.
    - **The test.** No crossing area may meet E_r. Every test is inclusive. An area meets E_r when:
      - one of its vertices lies in E_r; or
      - one of its edges is not separated from E_r on x, on z, or on its own normal; or
      - a corner of E_r lies inside or on the area.

      Bounding boxes reject first.
    - **Why it is conservative.**
      - locate keeps a lane's candidate only when `distance ≤ width/2` (locate.rs:400). `distance` is the gap to a point q that `nearest` (:455-512) finds on one segment [a, b] of the lane.
      - For a run lane, a and b lie in {c_r} × [0, L] (P5, P6).
      - The segment direction's lateral component is (b_x − a_x)/length = 0, so q's lateral coordinate is exactly c_r.
      - q's along coordinate lies between a's and b's, give or take 6.3e-4 m. That is 2.6e-4 for the division, 2.4e-4 for the product and 1.2e-4 for the sum, at coordinates below 4,096 m.
      - The gap's own rounding is below 2e-6 m at widths below 10 m. Both differences are exact by Sterbenz, since p and q lie within a few metres of each other.
      - So every point locate gives a run lane lies within w_r/2 + 1e-3 of {c_r} × [0, L], inside E_r.
      - Segment lengths are positive in station terms (2.3), so locate never computes a NaN distance on a run lane.
      - locate.rs:414-440 can only withhold a claim, never add one. Short terminal pieces and the bisector do not matter.
    - **Precision.** Orientation signs in f64 are exact or off by far less than `CLEAR_M` (plan 8).

**Restore and every load** are covered as in plan 7: a map is built only from a checked network.

### 2.3 Transforms, and why the check does not depend on cuts (replaced)

**Equivalence.** Take a network N that passes `Network::check` with its places. Let T be `cut_across_with(·, cuts, min)`, `densify(·, step)`, or a composition.

- T(N) is **equivalent** when T(N) with its places cleared passes `Network::check`. That check runs on its own, and the place part never enters it (review risk 1).
- **The claim:** if T does not refuse and T(N) is equivalent, then T(N) passes the place check, and every place keeps:
  - its frame and L;
  - c_r and w_r;
  - its sides;
  - its entry and exit junctions;
  - every original boundary.

**What the transforms do.** Rules 1 to 6 are for `cut_across_with` (transform.rs:46), rule 7 for `densify`.

1. **One point per cut.** For each kept station s, one value `point_at(s)` ends one piece and starts the next. Today the same call is made twice with equal inputs (:80, :86), so the values already agree; the change makes it one value.
2. **Authored ends.** Piece 0 starts with `lane.centre[0]`, and the last piece ends with `*lane.centre.last()` (plan 8).
3. **A run lane's pieces are their two ends.** No interior point is kept on a lane listed in a place. P5 and P6 make that lane one straight line, so the line drawn is the same. Other lanes keep their points, as today (:81-85).
4. **Runs rewritten.** Each run becomes its original lanes' piece lists, concatenated in order. `stretch` is copied.
5. **Facing names by the frame.** For a run piece X on its facing side, the original neighbour l_B is read from the cloned side (:168-173). X names the piece of l_B whose frame start is the last one ≤ mid(X).
   - mid(X) = (along(first) + along(last))/2, in f64.
   - If no start qualifies, X names l_B's first piece. This is `beside` (:126-135) in the frame's coordinate.
   - Other sides keep `beside`.
   - When no cut is kept, the names are unchanged, since every lane is its only piece.
6. **No run piece below `JOIN_M`.** It panics, naming the lane and the place, when a kept cut would leave a piece of a run lane shorter than `JOIN_M`.
   - It uses the same f32 station differences as the retention test (:66).
   - `cut_across`'s 0.5 m never triggers it.
   - A place that fails its own frame or lane checks is copied unchanged and names nothing.
7. **`densify`** panics when the network carries a place and `step` is below 1/32 m.

Nothing else changes: where lines cut, retention, routes, signs, bays, crossings and other lanes.

**Exact carry-over: no rounding argument.**

- **frame, lines, domain:** stretch, widths, kinds, limits, streets and lines are cloned. Renamed outer neighbours keep `same_direction` false.
- **lanes and ownership:** new pieces get new ids, each in one rewritten run.
- **chain:**
  - links inside a run are exact (:94-118);
  - the first piece keeps the original id, so entry paths still reach it;
  - exit paths are moved to the last piece (:119-121).
- **straight:** a cut or added point's lateral coordinate is c + 0·t = c, since b_x − a_x = 0 and t is finite. A −0 may become +0, which values compare alike. So c_r and its offset do not change.
- **joins:** a cut join is one shared value (rule 1). A join between original lanes keeps both authored values (rule 2). `densify` keeps every line's first and last points (:13, :21).
- **ends:** a run's first and last points are copied.
- **crossing:** E_r reads only the frame, c_r and w_r. Crossing areas are cloned, so the answer is identical.
- **pairing, exact.** Let X be a piece of l_A, named Y on its facing side, so Y is a piece of l_B. l_A and l_B overlap in N (P7 on N).
  - mid(X) lies strictly inside X: x0 < x1 by order, and the f64 midpoint of two distinct f32-derived values lies strictly between them.
  - If mid(X) lies in l_B's extent, Y owns it. The overlap contains [mid(X), min(x1, y1)), which is positive.
  - If mid(X) lies at or beyond l_B's end λ1, Y is l_B's last piece. Either X starts before λ1, and they overlap, or x0 ≥ λ1.
  - If x0 ≥ λ1, mid(Y) < λ1 ≤ x0. So Y names a piece of l_A before X, or l_A's first piece.
  - In the first case X is not named back, so `check_values` refuses T(N) with places cleared (lib.rs:332-359), and T(N) is not equivalent.
  - In the second case X would be l_A's first piece starting at or after λ1. That contradicts the overlap of l_A and l_B in N.
  - The case before λ0 is symmetric. Every comparison is between `along` values from the one function the validator uses.

**Bounded carry-over: the order floor.** The budgets hold inside limits the check enforces.

- P1 bounds the frame to ±2,048 m. With P5 and P6, every run coordinate stays within 2,053.05 m and every run lane is at most 4,096 m long.
- `cumulative` (:347-353) puts each station step within 4.9e-4 m of its segment's length. That is one rounding of the sum below 8,192 m, one of the axis difference, and the square root's relative 1.5·2^-24.
- With segments of at least 1/128 m in N, a station step is within 7% of its segment. Stations stay below 4,400 m, and no station step is zero.

- **A cut-made run piece is at least 0.043 m long.**
  - Rule 6 gives a station difference of at least `JOIN_M`.
  - Between stations, `point_at` (:355-363) maps station to position segment by segment, so the geometric length is at least 0.93 × 0.05.
  - Each cut point is off by at most 1.4e-3 m. That is 7.3e-4 from the t division at segment lengths up to 4,096 m, 2.4e-4 from the axis difference, 2.4e-4 from the product and 1.2e-4 from the sum.
  - So the piece is at least 0.0465 − 0.0028 > 1/128 m. By rule 3 it is that one segment.
- **A densified run piece keeps steps of at least 0.0139 m.**
  - n = ⌈d/step⌉ (:16) gives exact spacing of at least step/2 ≥ 1/64 m.
  - Each added point is off by at most 8.5e-4 m: the axis difference, the t division `k/n`, the product and the sum.
  - Against its neighbours and the kept ends, the spacing stays above 1/64 − 1.7e-3 > 1/128 m.
- **Without the transform's limits:** pieces of 0.005 m, or steps of 2 mm, would fall below the floor, and the place check would refuse an equivalent network. That is why rules 6 and 7 exist.

**The reviewer's constructions.**

- **H1.** Lane 22's first point is moved to (1.625, −448.21875), a 1/32 m overlap.
  - With places, the network is refused as "place 0: joins"; with places cleared, it passes.
  - The cut at z = −448.21875 crosses lanes 20 and 21 at station 39.96875, leaving 0.03125 m pieces, so rule 6 refuses it.
  - Under every accepted cut, the overlapping join keeps both authored values, and the answer stays "joins".
- **H2.** Same network, same refusal. The skew cut crosses lane 20 at 39.9609375 and lane 21 at 39.9765625, leaving 0.0390625 and 0.0234375 m. Rule 6 refuses it.
- **H3.** The network has a 1/32 m overlap at lane 20's end and lane 22's start. It is refused as "joins" with no cut, and passes with places cleared.
- **The same cuts on the unmodified district** are refused by rule 6, at the same stations. Cuts at `JOIN_M` or more, and skew cuts, give valid places. Section 3's seeded class covers them.
- **The failure classes cannot recur on this domain.**
  - Starts are shared points, so they strictly increase.
  - Named intervals overlap exactly.
  - E_r holds every point within half a width of the run's line, ends included.

**What stays the network's.** Seed 94811 keeps a cut on one pilot lane and drops it on the other. The piece counts differ, so `check_values` refuses the network with and without places, under any naming.

**The plain answer on provenance** stands from plan 8. Diagonal places wait for [T-2308](http://127.0.0.1:4400/t/T-2308), under [D-0184](http://127.0.0.1:4400/decisions#D-0184)'s target.

### 2.4 The pack

Unchanged: plan 8's section "### 2.4 The pack (replaced)".

### 2.5 The generator (replaced)

**The description.** `Description` (district-gen lib.rs:26) gains `#[serde(default)] pub change_place: Vec<ChangePlaceSpec>`:

```rust
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangePlaceSpec { pub street: String, pub between: [String; 2], pub forward: bool }
```

**Canonical order.** `canonical` (lib.rs:208) does three things:

- it sorts each `between` pair;
- it sorts the entries by street, pair and `forward`;
- it refuses duplicates.

So names given in reverse give the same bytes (rule 16). Its doc comment and the generator page name the new entries.

**`places.rs`** (about 100 lines) runs after `extras::furnish` and before `RoadMap::new` (:198). For each entry it:

- finds the street;
- finds the junction with an arm of each named street, refusing unknown names, a name met twice, and any junction between;
- takes `layout.stretches` (lanes.rs:56) for that direction between the two boxes, in travel order. It refuses an empty list and any stretch without exactly two lanes;
- builds the runs, the left run being the lane whose right side names the other;
- sets `stretch` to the midpoints of the two runs' first points and of their last points.

**Exact joins and ends by construction:**

- A stretch's ends are `start + pair[0]` and `start + pair[1]`, or `end − pair[·]` (lanes.rs:296-299). Consecutive stretches use the same cut value, so the shared end is the same f32 expression.
- Each lane's points are `add(axis_point(u), shift)` (lanes.rs:291, 304, 321). `d` is an exact unit axis (lanes.rs:84-91) and `shift` has a zero along component.
- So:
  - piece k's last point and piece k+1's first point are bit-identical;
  - both runs share their axis coordinate at each u;
  - the midpoint's axis coordinate is (z + z)·0.5 = z.

Geometric refusals come from `Network::check` through `RoadMap::new`, naming the place.

**The pilot.** Plan 7's entry is unchanged: the Main road northbound between Cross street and Mill lane.

- Lanes 20→22 and 21→23 sit at x = 1.625 and 4.875, from z = −408.25 to −493.375.
- L = 85.125, with the join at 40.
- The union of the envelopes covers x from −0.0625 to 6.5625 and z from −495.0625 to −406.5625.
- The crossings at (0, −300) and (75, −400) are far from it (district.toml:127-131).

**Provenance** (district.toml:20-28) follows plan 8: "every value but the lane-change place, 2026-12-13 (T-2107)". The D list gains the place.

### 2.6 The TrafficMap index (replaced)

```rust
/// Each lane-change place's runs as partitions of its P, and each run lane's slot. Stage 1b reads them.
#[derive(Debug)]
pub(crate) struct PlaceIndex { slots: Vec<Option<Slot>>, runs: Vec<[Run; 2]> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slot { pub place: u32, pub side: u8, pub x0: f64 }
#[derive(Debug)]
struct Run { pieces: Vec<LaneId>, starts: Vec<f64> } // starts: ChangePlace::partition
pub(crate) fn index_places(network: &Network) -> Result<PlaceIndex, String>;
impl PlaceIndex {
    pub(crate) fn slot(&self, lane: LaneId) -> Option<Slot>;
    pub(crate) fn piece_at(&self, place: u32, side: u8, x: f64) -> Option<LaneId>;
}
```

- **x0** is the piece's partition start, `along` of its first point.
- **`piece_at`** is a binary search over the starts. Each piece owns [s_k, s_{k+1}), and the last piece also owns L. It returns `None` for:
  - non-finite x;
  - x < 0 or x > L;
  - a place out of range or a side above 1.
- **`index_places`** refuses, naming the place:
  - a place count beyond u32;
  - a run lane out of range;
  - a lane in two runs;
  - any `partition` refusal.

  It checks every id with `get` before indexing.
- **`TrafficMap::new`** (traffic_map.rs:241-245) already returns `Result`. It calls `index_places(network)?` once.
  - The result goes into a new field `pub(crate) places: PlaceIndex`, documented like the struct's other fields (:216-237).
  - `TrafficMap` derives Debug (:215), so `PlaceIndex` and `Run` derive it too.
- **`#[allow(dead_code)]`** sits only on the field, `slot` and `piece_at`, with a comment naming stage 1b.
- **Isolation:** the index uses only road_network items. Its tests sit in `traffic_map_tests.rs`, declared in sim-core `lib.rs`, so `traffic_map_alone.rs`'s list (:36-47) stays.
- **Cost:** O(lanes + run pieces), in time and memory, once per `TrafficMap::new`. Restore builds two maps.
- **The contract** (modules.md:126-142):
  - **Owns** gains the places' index;
  - **Exposes to the crate** gains `PlaceIndex` (`slot`, `piece_at`), `Slot`, `index_places` and the `places` field;
  - **How it is replaced** adds "the same partitions, and refuses the same networks".

### 2.7 What 1a does not guarantee (replaced)

1a's index is geometry only. It does not establish:

- **signal room:** that a driver can signal for the required time before P;
- **movement feasibility:** that a car can finish a change inside P;
- **conflict exclusion:** that a change never meets another driver, a junction grant or a crossing user;
- **finite fallback:** that a driver who cannot change has a bounded way on.

1a refuses:

- diagonal or curved places;
- places over part of a segment;
- a line crossable from one side only;
- more than two lanes going one way;
- joins or ends off by any amount;
- a frame beyond 2,048 m from the origin;
- run points closer than 1/128 m.

The transforms refuse:

- a cut that would leave a run piece below `JOIN_M`;
- `densify` below 1/32 m on networks with places.

Every limit the arguments use is enforced by the place check or by a transform refusal. None is assumed. The four obligations stay with stage 1b, under its own plan (9a).

## 3. Tests (replaced)

**The refusal-test rule (M6).** Each place-validator refusal test asserts two things:

- the network with its places cleared passes `Network::check`;
- with the place, it is refused with "place {p}: {condition}", where p is the place at which the condition is found.

It is not used for:

- seed 94811, refused both ways;
- `index_places` on unchecked networks;
- generator refusals;
- transform panics.

### road-network: `place_tests.rs`

It sits beside `place.rs`, declared with `#[cfg(test)] #[path] mod tests;`. [T-2307](http://127.0.0.1:4400/t/T-2307)'s `tests.rs` is left alone.

**The fixture** is plan 8's:

- lanes at x = 1.625 and 4.875, width 3.25, travel −z;
- two pieces each, joined exactly at z = −40;
- junction paths at both ends;
- an opposing lane left and the kerb right;
- stretch [(3.25, 0), (3.25, −85.125)].

| Condition | Refused | Accepted |
|---|---|---|
| frame | NaN; zero length; the diagonal (15,0)→(95,60) before and after `densify(1.0)`, same refusal; the fixture moved so the stretch reaches z = −2,100 | the fixture moved to z ≈ −2,000 |
| lanes | an empty run; an id out of range | |
| ownership | a piece in both runs; a piece in two places, asserted as "place 1: ownership" | |
| chain | interior branch; first piece entered from a lane; last piece into a lane; different entry junctions; a run out of order | |
| straight | points at x = 4.90625, z = −20 and −30, in the right run; offset error 1/16 | offset error 3/64, also after `densify(1.0)` and seeded cuts, c_r bit-identical |
| order | 0, 60, 40, 85 inside one piece; two points 1/256 m apart; the frame reversed with the runs swapped, so P5 passes | two points exactly 1/128 m apart |
| joins | the right run's second piece starting 1/32 m before, and 1/32 m after, the first piece's end | |
| ends | the run's first point 1/32 m behind the stretch start; its last point 1/32 m beyond the end; a frame ending 10 m early | |
| pairing | crossed reciprocal names; a pair that is not adjacent, across three lanes | right-run join at 39.375 with left at 39.25 (each run exact), named by midpoint |
| lines | Solid on either facing side (two tests) | |
| domain | a third same-direction lane; mixed width, kind or limit within a run; two streets | |
| crossing | over the centre line; in a band's outer half; starting at 6.515625; exact touch at 6.5625; an area inside the band; the band inside an area; an edge through the band with both ends outside; an area over x 1.5 to 1.75 at along 85.25 to 85.375 (H3's crossing); exact touch at along 86.8125 | just clear at x 6.578125; just clear at along 86.828125 |

**Bounds-first `partition`:** side 2, an empty run and an id out of range each give `Err`, with no panic.

**Envelope against the map** (missing item 1):

- **Fixtures:** the fixture in four orientations (along z and x, each way), each with a 1/64 m and a 0.05 m terminal piece.
- **Sampling:** points on a 1/64 m grid over E_r grown by 1 m are passed to `RoadMap::locate_lane`.
- **Containment:** every point given to a run piece lies in E_r, computed by the test in f64.
- **Non-vacuity:** points 1/64 m inside the band's lateral edge at mid-run are given to a run piece.

**Transforms:**

- **Authored ends:** `cut_across` keeps a lane's authored ends. The fixture is the reviewer's 2 m diagonal lane under seeded cuts; it fails today.
- **Shapes:** every join inside a run of a cut fixture is bit-identical. Every run piece has exactly two points, uncut run lanes included. Non-run lanes keep their interior points.
- **Facing names:** in a cut fixture with skewed cuts, each facing name is the original neighbour's piece holding the piece's frame midpoint. The case includes one where the piece's start and midpoint lie in different pieces.
- **Rule 6 panics** (`should_panic` with its message) for a cut leaving a 0.03125 m run piece. The same cut on the fixture with places cleared works as today. A 0.005 m cut on a non-run lane of the fixture works.
- **Rule 7:** `densify(…, 1/64)` on the fixture panics; `densify(…, 1/32)` keeps the place valid.
- **M-x0, decisive.** The fixture is moved 0.1 m north and cut at z = −33.3 and −61.7.
  - The test first asserts that the summed f32 length (33.20000076293945) differs from `along` (33.19999923557043).
  - It then asserts each partition start equals `along` of the piece's first point, and equals the Slot's x0 (in sim-core's copy).

**The seeded transform class** (missing item 0).

- **Shapes:** seeds × these cut shapes on the fixture:
  - perpendicular cuts at seeded stations;
  - pairs exactly `JOIN_M` apart;
  - cuts `JOIN_M` before and after the join at 40, on both runs;
  - cuts at the join itself, which are dropped;
  - skew cuts of 1/8 m and 1 m over 26 m;
  - cuts `JOIN_M` from the run's ends;
  - the default minimum and `min = JOIN_M`.
- **Each case:** compute T(N), then run `Network::check` on T(N) with places cleared, on its own. If that passes, assert:
  - the place check passes;
  - frame, L, c_r and w_r are bit-identical;
  - every original boundary is a boundary;
  - starts strictly increase from 0 to L;
  - joins are bit-exact;
  - each facing name holds the piece's midpoint and overlaps it;
  - `piece_at` at seeded x matches the stored extents.
- **No vacuous pass:** at least 20 accepted cases per shape. Base-refused cases are counted and printed.

**Pack** (plan 8's, plus two):

- a round trip with a place;
- v2 refused as `FormatVersion{2, 3}`;
- fingerprints differing only by places;
- malformed v3 places refused through `unpack` as `Damaged`, naming the place: an id out of range, an empty run, a NaN frame, a diagonal frame, a stretch at z = −2,100.

### district-gen: `tests.rs`

- **One place.** The district holds exactly one place, checked by geometry, with x0 values 0 and 40.
- **Generator refusals,** as plan 8:
  - an unknown street; an unknown cross street;
  - names that do not bound one segment;
  - a direction with one lane;
  - a missing direction;
  - duplicates in either order;
  - the southbound counterpart, refused as "place 0: lines".
- **Order:** reversed `between` gives the same bytes. The order test (:652) is kept, and a new two-direction order test runs 12 shuffles.
- **Rule 13** (:516) passes unchanged with the place.
- **The reviewer's three networks** are refused as "place 0: joins", and their cleared networks pass:
  - lane 22's first point moved to (1.625, −448.21875);
  - lane 20's end at z = −493.390625 with lane 22's start at −493.359375.
- **The H1 and H2 cuts with minimum 0.005** on the unmodified district panic (rule 6).
- **Seeded class:** on the district, at least 10 accepted cases per shape.
- **Seed 5863** with (−1.59375, −447.25) inserted into the opposing inner lane: the network passes, and the run boundaries differ by more than `JOIN_M`.
- **Seed 94811** is refused with and without places.

### sim-core: `traffic_map_tests.rs`

- **The district's slots** are (0, side, 0.0) and (0, side, 40.0). Other lanes, and an id out of range, give `None`.
- **`piece_at`:**
  - 0 → first piece; 39.999 → first piece;
  - 40.0 → second piece (M-boundary);
  - 85.125 → last piece (M-end);
  - −1e-9 and 85.125 + 1e-6 → `None`;
  - NaN, +∞ and −∞ → `None`;
  - place 1 and side 2 → `None`.
- **Cut, densified, and both:** L and each original piece's x0 are bit-identical, and x0 strictly increases. Each Slot's x0 equals the partition start, including M-x0's fixture.
- **The seed-5863 network:** `piece_at` answers each run from its own partition.
- **`index_places` on unchecked networks:** a lane out of range, a lane in two runs and an empty run each give `Err` naming the place, with no panic.

### Existing tests

- **One line changes.** `every_line_at_the_end_of_a_short_piece_is_still_judged` (street_tests.rs:1327) now clears the district's places before cutting. Its assertions are unchanged.
  - Its cuts at the Cross junction's southbound lines span x from about −13.6 to 10.4.
  - They reach the pilot's first pieces 1 to 60 cm from their start, and rule 6 refuses pieces below 5 cm.
- **These run unchanged:**
  - `a_line_at_the_end_of_a_very_short_piece_is_still_judged` (:1291): its cut at z ≈ −391.8 is south of the pilot;
  - route.rs:540: the tour turns left at Cross and never drives the pilot;
  - street_tests.rs:1122: a generated network with no place.
- **Rule 13's and rule 16's tests** must pass unchanged in what they assert:
  - district-gen :516 and :652;
  - sim-core `traffic_tests.rs:859` and :2108, which are T-2321's file, run but not edited;
  - sim-server `scenarios.rs:457`.

## 4. Mutants (32) (replaced)

| # | Mutant | The test that fails |
|---:|---|---|
| 1 | M-order: `along` need not increase inside a piece | 0, 60, 40, 85 |
| 2 | M-step: order strict, with no 1/128 floor | two points 1/256 m apart |
| 3 | M-joins: joins within `JOIN_M` | the 1/32 overlap and gap; the reviewer's networks |
| 4 | M-ends: ends within `JOIN_M` | the 1/32 shortfall and overhang |
| 5 | M-boundary (sim-core): a boundary owned by the earlier piece | `piece_at(40.0)` |
| 6 | M-end (sim-core): L not owned | `piece_at(85.125)` |
| 7 | M-list: pieces sorted by `along` first | the run out of order |
| 8 | M-immediate: `beside` instead of the facing reference | the non-adjacent pair |
| 9 | M-ordinal: k-th pieces paired, boundaries within `JOIN_M` | boundaries 39.25 and 39.375; seed 5863 |
| 10 | M-overlap: no overlap test | crossed reciprocal names |
| 11 | M-axis: any frame, along the larger difference | the diagonal frame |
| 12 | M-bound: no frame bound | the stretch at z = −2,100 (place and pack tests) |
| 13 | M-straight: no single-value check | points at x = 4.90625 |
| 14 | M-centre: `crosses` on the centre line | the band's outer half |
| 15 | M-margin: no `CLEAR_M` | 6.515625 |
| 16 | M-inclusive: strict comparisons | the touch at 6.5625 |
| 17 | M-disc: along extent only [0, L] ± `CLEAR_M` | H3's crossing at 85.25 to 85.375 |
| 18 | M-frame: no finiteness or length check | NaN and zero-length frames |
| 19 | M-branch: no chain check inside a run | the interior branch |
| 20 | M-two: no two-lane check | the third lane |
| 21 | M-uniform: no limit check | the mixed limit |
| 22 | M-shared: no shared-piece check | the piece in both runs |
| 23 | M-cut-runs: runs left alone by `cut_across` | the cut fixture's place; rule 13's tests |
| 24 | M-endpoint: lane ends rebuilt with `point_at` | the diagonal lane's ends |
| 25 | M-run-points: run lanes keep interior points | the two-point shape test; `densify(1.0)` then a cut 2 mm before a vertex, refused as "order" |
| 26 | M-name: facing name by the piece holding X's start | the facing-names test |
| 27 | M-min: no rule-6 check | the rule-6 `should_panic` tests |
| 28 | M-densify: no rule-7 check | the rule-7 `should_panic` test |
| 29 | M-canonical: description order kept | the two-direction order test |
| 30 | M-x0: partition from summed f32 lengths | the decisive x0 test and its Slot check |
| 31 | M-bounds: `index_places` without `get` | `Err`, not a panic |
| 32 | M-partition: `partition` without `get` | the bounds-first `partition` tests |

**No mutant for two changes:**

- **The shared cut point (rule 1):** today's two calls already agree.
- **Frame naming against projection naming:** they differ only within f32 error of a boundary, and no constructed fixture reached that. The facing-names test checks the rule itself.

**The procedure** is plan 8's, with the reviewer's additions. `$S/mutant.sh` is a bash wrapper. For each mutant:

1. **Before.** The target's hash must equal its `$B/built` copy.
2. **Apply.** The stored patch is applied. `diff -u` against `$B/built` must reproduce the patch's hunks. Status 1 is expected; 0 or 2 stops the run.
3. **Build.** A mutant that does not compile is "not run", never killed.
4. **Run.** Only the named test runs, with `--exact`. Its status is captured with `set +e` and must be non-zero. Its output must contain the stored assertion text, such as "place 0: order".
5. **Restore.** The file is restored from `$B/built` under a trap. If the file differs from the built copy by anything other than the patch, the run stops and overwrites nothing.

Results go to `$H/mutants/<name>/`.

## 5. Runs and evidence (replaced)

**Folders:**

- `H = /Users/visortelle/.local/state/awsmdb-sim-extra/codex/T-2107-1a`
- `S = $H/scripts`
- `B = $H/build`, holding `$B/orig` and `$B/built`
- `$H/F0`, `$H/FA`, `$H/packs/v2`, `$H/packs/v3`, `$H/mutants`
- the report in `$H/last.md`

The builder copies what it uses from T-2250's scripts. `grep -l 'T-2250\|claude-handover' $S/*` must find nothing.

**Programs and wrappers:**

- **Python programs,** run as `python3 -I`: `capture-1a.py` and `compare-1a.py`.
- **Bash wrappers,** each with `set -euo pipefail`: `manifest.sh`, `game-1a.sh`, `mutant.sh` and `run-1a.sh`. They run inside `nix develop`.
- **Statuses:**
  - every command's status is written to a file and checked;
  - the expected non-zero statuses (a mutant's test, `diff`'s 1, a `grep -q` with no match) are captured with `set +e … st=$?; set -e` and judged first;
  - any other non-zero status fails the run.

**Two kinds of record:**

- **Source manifest** (`manifest.sh`), as sha256 per file:
  - fp.sh's list plus 1a's new files;
  - every `.gd` and `.tscn` file, and `project.godot`, under `game/`, plus `run.sh`;
  - every TOML under `data/` and `game/`;
  - `rustc -vV`, `cargo -V` and the Godot version `game-1a.sh` uses;
  - the scripts in S.
- **Output record, per capture:** the pack's sha256 and size. It is taken right after generation, before that capture's opening manifest, and checked again at its close.

**Comparability.** F0's and FA's source manifests may differ only in the files section 11 declares. The packs differ by design (v2 to v3); that is recorded, not voiding.

**R0** runs after T-2088's review and a quiet check.

1. Copy every file section 11 names into `$B/orig`.
2. Build `sim-headless` and `district-gen`. From `driving-simulator/`, run `target/debug/district-gen data/worlds/district.toml $H/packs/v2/district.network`, and record the pack.
3. Take the F0-open manifest.
4. `capture-1a.py` runs, from `driving-simulator/`, each `target/debug/sim-headless data/scenarios/<name>.toml --check --worlds $H/packs/v2` (sim-headless.rs:8-13, 33-45). It keeps stdout, stderr and status, and requires exactly 38 runs, all status 0.
5. Take the F0-close manifest, which must equal F0-open, and check the pack again.

**R1:** `cargo test` for road-network, district-gen, sim-core and sim-server, with `--no-fail-fast`, then clippy.

**R2:**

1. Build, then generate `$H/packs/v3/district.network` and record it.
2. Take FA-open, capture FA with `--worlds $H/packs/v3`, and take FA-close.
3. Run `compare-1a.py F0 FA`:
   - statuses must be 0;
   - stdout must be byte-equal, except the hex after `state_hash=` on the `# final_tick` line (sim-headless.rs:176);
   - any other difference stops the run.

**Drift.** If FA-open differs from F0-close outside section 11's files, FA is void.

- `$H/F0` stays untouched, and a new F0 goes to `$H/F0-2`.
- It is taken from the original sources: after a quiet check, each of 1a's files is swapped back from `$B/orig`.
- Before each swap, the tree file must equal its `$B/built` copy, or the run stops with nothing overwritten.
- Then the builder rebuilds, regenerates v2 and captures F0-2. It restores 1a's files from `$B/built` and checks them by hash.
- It never captures from the edited tree as F0.

**R3, the game.** `game-1a.sh` does three things:

1. it regenerates `local/worlds/district.network` as `run.sh` does (:20-23) and runs the district check;
2. it requires status 0 and a line starting "DISTRICT OK" (district.gd:231);
3. it compares that file byte for byte with `$H/packs/v3/district.network`.

**R4:** the 32 mutants.

**R5:** `pageSize`, the docs lint at 35 words a sentence, and the citation grep for rules 21 to 26.

**R6:** the closing source manifest, the fingerprint and the hashes of touched files.

**Expected differences:**

- every final state hash changes, through the build ID;
- the pack changes from v2 to v3.

## 6. Pages (replaced)

| Page | Now | Change | Expected |
|---|---:|---|---:|
| sim-world/README.md | 19,788 | See below. | ≈ 19,980 |
| sim-world/generator.md | 7,251 | See below. | ~11,000 |
| modules.md | 11,823 | The traffic_map contract (2.6) | ~12,100 |
| sim-traffic/README.md | | No change; the gap at :280 stays until movement ships | |
| system-model.md | 19,930 | No change | |

**sim-world/README.md:**

- new item 14, as below, with items 14 to 30 renumbered 15 to 31;
- :249's "rules 20 to 25" becomes "21 to 26";
- "format version 2" becomes 3 (:189);
- the inventory at :123-124 gains ", lane-change places" before ", areas and routes" (20 characters).

**sim-world/generator.md:**

- lane-change places are added to the lists at :27-45;
- a new "Lane-change places" section: the entry and pilot, the refusals, 2.2 in prose, why along x or z, the exact joins and ends, the order floor and frame bound, the envelope, what each transform does and refuses, and 2.7;
- the citations at :90 and :95-102 move to 21–26.

**The new item** is plan 8's, about 171 characters:

> 14. A [lane-change place](generator.md#lane-change-places) is refused unless its two lanes run straight, side by side, one way, broken between and clear of crossings. <!-- T-2107 -->

**The budget.** The reviewer measured 19,960 with the item. The inventory adds 20, leaving about 20 spare. If the page would pass 20,000, the builder stops and reports, and cuts no fact.

## 7. Sizes and modules (replaced)

| File | Now | After |
|---|---:|---:|
| road-network `lib.rs` | 757 | ~765 |
| road-network `place.rs` (new) | — | ~280 |
| road-network `transform.rs` | 401 | ~455 |
| road-network `pack.rs` | 75 | ~76 |
| district-gen `lib.rs` | 269 | ~295 |
| district-gen `places.rs` (new) | — | ~100 |
| sim-core `traffic_map.rs` | 507 at 05:41Z; changed since, re-measured | +~85 |

- No file nears 1,500. The new files are single-file modules with tests beside them (modules.md:186-188).
- **The public API gains:**
  - `road_network::{ChangePlace, Frame}`, with `ChangePlace::{frame, partition}` and `Frame::{along, offset, length}`;
  - `Network::places`;
  - `pack::FORMAT_VERSION = 3`;
  - `district_gen::Description::change_place` and `ChangePlaceSpec`.
- **Transform documentation:** rules 6 and 7 add "Panics" sections to `cut_across_with` and `densify`.
- **Crate-only, in sim-core:** `PlaceIndex`, `Slot`, `index_places` and `TrafficMap::places`.

## 8. Performance, authorization and boundaries (replaced)

**Performance.**

- **The validator:**
  - O(run points + the incident links P4 reads + lanes), for `owner`;
  - plus places × crossings × edges, with bounding boxes first: 1 × 2 in the district.
- **The crossing scan is quadratic.** [D-0184](http://127.0.0.1:4400/decisions#D-0184)'s target rules it out at scale. An interval or grid index over crossings replaces it before places widen, measured on the large grid.
- **The index:** O(lanes + run pieces) in time and memory, per `TrafficMap::new`.
- **`cut_across`:** gains O(run pieces × log) for frame naming.
- **Nothing runs per tick.**

**Authorization.** Nothing changes: offline geometry, no client surface, no personal data. The pack loader stays an input boundary, so a malformed place is refused by name.

**Boundaries** ([D-0098](http://127.0.0.1:4400/decisions#D-0098)).

- **Ownership:**
  - road-network owns the place, its frame, partition and check (`place.rs`);
  - road-network also owns how its transforms treat places: ends, shared points, run shapes, facing names and the two refusals (`transform.rs`);
  - district-gen owns the description and placing;
  - `traffic_map` owns the index.
- **The seam:** another maker supplies `Network::places` and passes the same check.
- **What migrates:** every pack, regenerated at v3.
- **Blast radius:**
  - every cut network's lane ends (now exact);
  - run lanes' interior points under a cut;
  - tests that cut a place's runs below 5 cm, or densify a place network below 1/32 m.

## 9. Stage 1b

Unchanged: plan 8's section "## 9. Stage 1b: next, not planned here". It refers to plan 8's appendix "Plan 7 section 9. Stage 1b: next, not planned here".

## 9a. What 1a adds to stage 1b (replaced)

- **Its own verdict.** 1b gets its own plan review and build verdict before the first movement edit. 1a's verdict does not cover it.
- **One coordinate.** 1b uses `Frame::along` and the index's partitions for progress, piece changes, extents, braking and completion (D4).
- **The axis rule binds 1b.** D4's completion test becomes a long axial place under cuts and densifying.
- **The diagonal admission regression stays an explicit acceptance dependency.** [D-0188](http://127.0.0.1:4400/decisions#D-0188) and [D-0184](http://127.0.0.1:4400/decisions#D-0184) require it: the 51.083676 m braking threshold, both sides, with identical admission ticks.
  - The axial completion fixture does not discharge it.
  - If diagonal admission waits for [T-2308](http://127.0.0.1:4400/t/T-2308), T-2107's full acceptance stays open until that evidence exists.
- **Load and restore checks.** 2.7's four obligations become 1b's checks.
- **Allowances.** 2.6's dead-code allowances go when 1b reads the index.
- **Short pieces.** Stage 1b may meet run pieces as short as 1/128 m authored, or about 0.043 m cut. Its per-piece logic must not assume more.

## 10. Risks (replaced)

- **Diagonal places** wait for [T-2308](http://127.0.0.1:4400/t/T-2308).
  - Every network made today is axial with exact joins.
  - A hand-drawn one may not be, and it would be refused by name.
- **The transforms gain place awareness and two refusals.**
  - A test that cuts a place's runs below `JOIN_M`, or densifies a place network below 1/32 m, now panics with a message.
  - R1 shows any test this reaches. Section 3 names the one known case.
- **The endpoint copy** changes every cut network's lane ends, with or without places. R1 must keep every existing network, scenario and traffic assertion. Any changed discrete outcome is investigated before the build is accepted.
- **Run lanes lose interior points under a cut.**
  - The drawn line is the same.
  - Stations inside a piece can move by f32 drift, which is sub-millimetre.
  - No existing test cuts a densified network; all cut first, then densify.
- **Frame naming** differs from projection naming only within f32 error of a boundary. Rule 13's seeded cuts are square to the lanes, so both runs are cut alike.
- **The envelope** now reaches w/2 + 1/16 m (1.6875 m in the pilot) beyond each run end, into junction mouths. A future crossing there would be refused by name; none in the district is near.
- **The order floor and frame bound** refuse run points closer than 1/128 m and frames beyond 2,048 m. The generator writes two-point lanes inside 625 m.
- **The crossing scan** grows as places × crossings (section 8).
- **Other sessions are editing traffic files**, including two that 1a edits. The manifests, `$B/orig`, the hash-checked swaps and restores, and the quiet check decide what is comparable. Nothing is overwritten unexpectedly.
- **The world README** keeps about 20 characters spare.
- **The build verdict** names stage 1a only; all four acceptance items stay open.

## 11. Handoff draft and acceptance (replaced)

[T-2107](http://127.0.0.1:4400/t/T-2107) stays `in-progress`, with all four boxes open. The sim-extra session logs the build verdict before the first edit: "stage 1a only (D-0188 places on the narrower domain, no movement); stage 1b needs its own plan review and verdict."

**The progress-entry draft**, for `track log T-2107 --kind progress --as claude`:

> **What:** stage 1a of [D-0188](http://127.0.0.1:4400/decisions#D-0188), on the narrower domain the owner chose on 2026-12-13.
> - A lane-change place in the road network, along x or z, within 2,048 m.
> - Its check: frame, lanes, chain, one lateral value per run, steps of at least 1/128 m, exact joins and ends, pairing by overlap, the broken line, the two-lane domain, and a crossing envelope that holds every point locate can give a run lane.
> - `cut_across` keeps authored ends and shares cut points. It keeps run pieces as their two ends, rewrites runs, names facing neighbours by the frame, and refuses run pieces below `JOIN_M`.
> - `densify` refuses steps below 1/32 m with places.
> - Pack v3.
> - The generator's description, order, pilot and provenance.
> - The traffic map's fallible index.
>
> No driver reads a place.
>
> **How verified:** [R0 to R6 from `$H`: suites and clippy; 32 of 32 mutants with their assertions; the seeded class's counts; the 38 drives equal except the final state hash; the game check and its pack; page sizes; manifests].
>
> **What was skipped:** stage 1b (sections 9 and 9a); diagonal places ([T-2308](http://127.0.0.1:4400/t/T-2308)); the build review by Claude, when the owner asks.

**Links for the sim-extra session:**

- **Code:**
  - road-network `src/lib.rs`, `src/place.rs`, `src/transform.rs`, `src/pack.rs`;
  - district-gen `src/lib.rs`, `src/places.rs`;
  - sim-core `src/traffic_map.rs`, and `src/lib.rs` for one declaration;
  - `data/worlds/district.toml`.
- **Tests:**
  - road-network `src/place_tests.rs`;
  - district-gen `src/tests.rs`;
  - sim-core `src/traffic_map_tests.rs`, and `src/street_tests.rs` (one line).
- **Pages to touch:** sim-world/README.md, sim-world/generator.md, modules.md.

**Questions for the plan reviewer:**

1. Is the exact-join and exact-end domain, with the 1/128 m floor and the 2,048 m bound, a sound closure under cuts and densifying, with equivalence judged by the cleared network?
2. Is naming facing neighbours by the frame, inside the original neighbour lane, an acceptable change to `cut_across`?
3. Is it acceptable to extend the envelope by half a width beyond each run end, so it no longer depends on locate's end logic?

## 12. Hashes (replaced: first 16 hex of SHA-256, at 07:35Z)

**Tree fingerprint:** `e3437ad9f631e86c`, over 170 files. The seven files that changed since 05:41Z are listed at the top.

| Hash | File |
|---|---|
| e5bbf93fa799f993 | road-network `lib.rs` (759 lines) |
| b58b53b5b10b741d | `transform.rs` (401) |
| 284db918bdb4f430 | `pack.rs` |
| cb07876ff8351980 | `locate.rs` (574) |
| 21b924c48b78e2d0 | road-network `tests.rs` (T-2307's; not touched) |
| 1799a9fe48018329 | district-gen `lib.rs` (271) |
| 3d57a63ee21dd9b2 | `lanes.rs` |
| 473b08e14688bc74 | district-gen `tests.rs` |
| 3a1024f5cec735cd | district-gen `main.rs` |
| 6d0c3ca2260b1b9e | `traffic_map.rs` (511; changed 06:49Z) |
| 05ee9e4c31b0b1de | sim-core `lib.rs` (changed 07:06Z) |
| c73a0eb6b1001d95 | `traffic.rs` (traffic tasks'; not touched) |
| f6871bf261b0033a | `traffic_tests.rs` (T-2321's; run, not edited) |
| a1a02302e9f454ab | `street_tests.rs` |
| ff7b276aebb2736a | `route.rs` (T-2307's; not touched) |
| 920b73d3be74123b | `tests/traffic_map_alone.rs` |
| 8219596ab3cc7311 | `tests/traffic_modules.rs` |
| bfef682dd824b23e | `sim-headless.rs` |
| e7d807ffc522ac51 | sim-server `tests/scenarios.rs` (changed 06:29Z) |
| 73d6cdf27ebd06dc | sim-server `scenario.rs` |
| 9b2cb095e90f9418 | `game/tests/district.gd` |
| b2143cf3cb958361 | `data/worlds/district.toml` |
| ebfb3de7fd235d0c | `run.sh` |
| a3f86a18d713b11c | sim-world/README.md |
| 8c6a6e70b3179ac0 | generator.md |
| 8d340d15bfc1dc7e | modules.md |
| d423c6f88957012a | system-model.md |
| 0b9e3667ebe33fee | sim-traffic/README.md (changed) |
| 8a06564ba15ab2d0 | plan-8.md |
| c4c3e1849bff2fca | plan-8.answer.json |
| 3debccfbcee361cf | D-0188.md |
| c057e80e458f7fe4 | D-0184.md |
| dc62bb71c92031f8 | T-2107.md |
| b0f9dc0445f52ff3 | T-2308.md |
| e7edc745c4d60ed6 | work/T-2107.md |
| d45133b703adc734 | T-2151 `baseline.py` |
| b8aa2a0961e3c843 | `codex/T-2321-prompt.md` |
| 45d360bf3a92faf1 | `docshape.ts` |

**Cited lines, re-pinned at 07:35Z:**

- **road-network `lib.rs`:** `Network` :262-277, `check` :284-287, distinct points :299-302, reciprocity :332-359, `check_owners` :518, joins :555-584, `JOIN_M` :725.
- **`transform.rs`:**
  - `densify` :11-33 (ends kept :13, :21; n :16);
  - the contract :35-40; `cut_across_with` :46; retention :66;
  - pieces :70-88 (`point_at` :80, :86; interior points :81-85);
  - chaining :94-118; exit paths :119-121;
  - `beside` :126-135; naming :161-188 (sides read :168-173);
  - `cumulative` :347-353; `point_at` :355-363.
- **`locate.rs`:** `locate_lane` :216-218, `locate` :373-411, the band test :400, `not_its_own` :414-440, `nearest` :455-512, `plain` :547-552.
- **`lanes.rs`:** the axis rule :84-91, `axis_point` :291, stretch ends :296-299, `shift` :304, centre lines :321.
- **district-gen `lib.rs`:** `Description` :26, `generate` :188-200, `RoadMap::new` :198, `canonical` :208.
- **`traffic_map.rs`:** derive :215, `TrafficMap` :216-237, `new` :241-245.
- **`street_tests.rs`:** :1122, :1291, :1308, :1327, :1348.
- **`route.rs`:** :540.
- **`traffic_tests.rs`:** :859, :2108.
- **`scenarios.rs`:** :57-64, :457.
- **`sim-headless.rs`:** :8-13, :33-45, :176.
- **`run.sh`:** :20-23.
- **`district.gd`:** :231.
- **`district.toml`:** provenance :20-28, crossings :127-131.
- **sim-world/README.md:** inventory :123-124, pack :189, the rule citation :249.
- **generator.md:** :27-45, :90-102.
- **modules.md:** :126-142, :186-188.
- **sim-traffic/README.md:** :280.

---

**For the coordinator: plan 8 sections to append unchanged, by their exact headings:**

- "### 2.4 The pack (replaced)" from plan 8;
- "## 9. Stage 1b: next, not planned here" from plan 8;
- plan 8's appendix section "## Plan 7 section 9. Stage 1b: next, not planned here".

Section 0 is replaced in full here, so plan 7's section 0 is no longer needed.

---

# Appendix: plan 8 sections cited unchanged (copied verbatim from plan-8.md)

### Plan 8 section 2.4 The pack (replaced)

`pack::FORMAT_VERSION` goes from 2 to 3 (pack.rs:12), with a comment line naming lane-change places.

- **Every network's bytes change,** even with no place, because an empty list adds a byte. The district's fingerprint changes.
- **The training ground** has no world (verified 27), so no other network is generated.
- **A sim-protocol round-trip fixture** holds the district's current fingerprint as a literal (verified 27). It never compares that literal with a generated pack, so it stays valid. No production code pins a fingerprint.
- **Packs are generated** (`run.sh` and the drives script), and none is committed.
- **Old local recordings** are refused on the new pack by design (rule 5).
- **Snapshot 11, replay 6 and traffic data 3** do not change (verified 28).
- `unpack` runs `Network::check` through `RoadMap::new` (pack.rs:66). So a malformed place inside a valid v3 pack is refused as `Damaged`, naming the place.


## Plan 8 section 9. Stage 1b: next, not planned here

Plan 7's section 9 holds unchanged.


## Plan 7 section 9. Stage 1b: next, not planned here

Stage 1b covers:

- the movement, admission, the route rewrite and restore;
- the grid places;
- the cost with the player present;
- the T-2321 dependency for acceptance, through its build-reviewed plan 5.

**Round 6's findings, to become its tests:**

- **D1:** the rear gap at a merge. Check every approach on its own, the player, and the source-lane followers affected. Refuse overlapping extents, equal fronts included.
- **D2:** the search horizon assumes v_top. Bound every approach's speed, or refuse when coverage cannot be shown. Compare distances directly in `waits_for` (verified 27).
- **D3:** the route rewrite breaks the connected chain at connector 34 → lane 20. Drop or rebase the history, and test snapshot, restore and take-over through active, completion and after.
- **D4:** completion under densification (the 4709.7392578125 m diagonal). Use one longitudinal coordinate for progress, piece transitions, extents, braking and completion.
- **D5:** a junction grant during an active movement, at Mill on path 16. Either validate it as a grant for the coming junction or prevent it without a standstill.
- **D6:** the route guard is not cut-invariant (4,000,000,051 against 5,000,000,060). Use a cut-preserving bound, and also cover the walk limit `4 × lanes`. Add the 66,009-link drive.
- **D8 to D11:**
  - the first counted signal tick and whole representable ticks;
  - the inclusive `decide_m` boundary and amber decisions out to look-ahead;
  - arbitration scenes where both candidates pass;
  - completion at P.end − e;
  - the size of traffic plus traffic_change as one module (about 2,580: a split plan or exception);
  - T-2321's plan 5 pinned as the prerequisite.
- **M1 to M9 and the risks:**
  - change events and intended tails in rule 13's test;
  - the 948.918932984 m diagonal kept;
  - bounds-first restore checks;
  - every cursor and grant conversion widened (traffic.rs:1369, 1569, 1930, 2065, 2225; traffic_tests.rs:3696);
  - phases observed in the recorded simulation;
  - R3's definitions and records;
  - the centre-line and single-leader statements at README:89-93;
  - the cost of cloning a tail per tick;
  - independent geometric checks;
  - turn shares reported.

