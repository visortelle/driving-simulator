# T-2107 plan 8: stage 1a, lane-change places with no change in how anyone drives

This plan is for [T-2107](http://127.0.0.1:4400/t/T-2107). Claude Opus 5.5 wrote it on 2026-12-13, at max effort. It works under [D-0188](http://127.0.0.1:4400/decisions#D-0188) and answers the plan-7 review (`project/reviews/T-2107/plan-7.answer.json`, verdict revise).

- **Tree fingerprint:** `0ce76742d8f7818b` at 05:41Z, over 170 files. It changed from `96495454a5e2e999` only through `traffic.rs` and `traffic_tests.rs`, which belong to [T-2321](http://127.0.0.1:4400/t/T-2321). They are the only files under `crates/` and `data/` newer than 05:00Z.
- **How it was written:** read only, no edits, no builds, no advisor.

## What changed from plan 7

- **H1, the partition (2.1, 2.2 P6).** Each run is now one ordered partition of P = [0, L] in the place's one coordinate, `Frame::along`.
  - Piece k owns [s_k, s_{k+1}), so every boundary has exactly one owner.
  - The run's own geometry must cover both ends of P exactly: lo ≤ 0 and hi ≥ L, with no slack.
  - The run must also not overhang either end by more than `JOIN_M`. Together with the junction-to-junction chain, this enforces "whole segment only" on every loaded place.
  - The physical join tolerance stays where it is, in `check_owners`.
  - The reviewer's two cases: +1/32 m puts 40.015625 in piece 0; −1/32 m puts 39.984375 in piece 1.
- **H2, pairing (2.2 P7, 2.3).** Pairing no longer uses piece ordinals.
  - Each piece's facing neighbour must name a piece of the other run whose owned interval overlaps its own by a positive length.
  - Reciprocity stays the network's own check (lib.rs:332-359). With overlap, it forces equal piece counts paired in order, while the boundaries may differ.
  - Seed 5863 (boundaries 39.2531 and 39.3547) is accepted.
  - Seed 94811 is refused today by the network's own reciprocity check, with or without places. The place adds no refusal.
  - `cut_across`'s cutting is unchanged.
- **H3, the crossing envelope (2.2 P10).** The envelope is now conservative.
  - It is built from each run's actual lateral coordinate and actual ends, plus `CLEAR_M` = 1/16 m.
  - Every test is inclusive and done in f64. Neither `locate::inside` nor `crosses` is used.
  - Three new tests: the 6.515625 case, an exact touch at 6.5625 and a just-clear control at 6.578125.
- **H4, the transforms (2.3).**
  - `cut_across` now copies each lane's authored first and last points instead of rebuilding them.
  - The plain answer: a tolerance check that stays the same under every equivalent cut of arbitrary geometry needs provenance, which is [T-2308](http://127.0.0.1:4400/t/T-2308)'s work.
  - The choice: a check whose quantity interpolation cannot change. 1a's places run along x or z, with one lateral value per run. The facts that decide it are in 2.3.
- **The mediums.**
  - M-x0 gets a decisive assertion, and its test first checks that the fixture tells the mutant apart.
  - M-gap is redefined around a gap below `JOIN_M`.
  - New capture and compare scripts: all builds, the pack generation and all 38 `--check` runs must succeed, and only the final state-hash value is normalised.
  - The game check must print DISTRICT OK, and its pack is compared with FA's.
  - The evidence folder moves to a place Codex can write (section 5).
- **The missing items.**
  - Pack tests.
  - The full validator matrix.
  - Generator tests, with the original order test kept.
  - A fallible `index_places` returning `Result<PlaceIndex, String>`, with its visibility added to the contract.
  - A mutation procedure that checks the exact assertion and restores files safely.
  - Manifests.
  - Page numbering, with knock-on citations fixed.
  - The non-guarantees (2.7).
- **Corrections from the review.**
  - district-gen `lib.rs` has 269 production lines, not 271.
  - The training ground has no world of its own.
  - The district fingerprint appears in a sim-protocol test fixture.
  - `canonical` is at :208 and `RoadMap::new` at :198.
  - No edit goes inside `check_values`.
  - The provenance date sentence is updated.

## 0. Level, roles, order and window

Plan 7's section 0 holds unchanged. The copies it names are made as section 5 says. [T-2321](http://127.0.0.1:4400/t/T-2321) is building now: its two files changed since 05:02Z. F0 still waits for its build to be in the tree.

## 1. Scope (replaced)

**Still needed.** No place type exists today. [D-0188](http://127.0.0.1:4400/decisions#D-0188)'s first stage needs one before any movement. Stage 1a builds the structure and leaves behaviour untouched: no driver reads a place.

**In this stage:**

- road-network: `ChangePlace`, its frame along x or z, its partition and its check; `cut_across` keeping authored lane ends and rewriting runs; pack v3;
- district-gen: the description, its canonical order and placing; the pilot entry and its provenance in `data/worlds/district.toml`;
- sim-core: the fallible TrafficMap index;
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
    /// The left and the right run: one lane's pieces each, joined end to end, in travel order, junction to junction.
    pub runs: [Vec<LaneId>; 2],
}

pub struct Frame { /* axis: 0 or 1, sign: ±1.0, origin: [f64; 2], length: f64 */ }

impl ChangePlace {
    pub fn frame(&self) -> Result<Frame, String>;
    /// The run's piece starts over P = [0, L]: 0, each later piece's first `along`, then L.
    pub fn partition(&self, network: &Network, side: usize) -> Result<Vec<f64>, String>;
}
impl Frame {
    pub fn along(&self, q: Point) -> f64;
    pub fn offset(&self, q: Point) -> f64; // positive to the left of travel
    pub fn length(&self) -> f64;           // L
}
```

**The frame.** Take a = stretch[0] and b = stretch[1], in f64.

- The frame runs along axis k when a and b share the other coordinate as values (−0 and +0 count alike) and differ in coordinate k.
- Let sign = sign(b[k] − a[k]). Then along(q) = sign·(q[k] − a[k]) and L = |b[k] − a[k]|.
- The left normal of travel (u_x, u_z) is (u_z, −u_x), with x east and z south. So:
  - for a frame along z, offset(q) = sign·(q_x − a_x);
  - for a frame along x, offset(q) = −sign·(q_z − a_z).
- No division and no square root are involved.

**The partition.** Take a run with pieces p_0 … p_{m−1}.

- s_0 = 0. For 1 ≤ k < m, s_k = along(first point of p_k). s_m = L.
- Piece k owns [s_k, s_{k+1}), and the last piece also owns L. So every point of P has exactly one owner.
- The run's actual ends are lo = along(first point of p_0) and hi = along(last point of p_{m−1}). The check tests them against P (P6), but they are not partition boundaries.
- `Frame::along` and `ChangePlace::partition` are the one coordinate. The validator and the index read it now, and stage 1b will too.

**The network.** `Network` (lib.rs:262-277) gains `pub places: Vec<ChangePlace>` after `routes`. `lib.rs` gets three edits:

- the field;
- `mod place;` with `pub use place::{ChangePlace, Frame, CLEAR_M};`;
- in `check` (:284-287), `self.check_values()?; self.check_owners()?; place::check(self)`.

Nothing changes inside `check_values`: `place::check` range-checks its own lane ids before it indexes anything.

### 2.2 The validator (replaced)

Every refusal reads `place {p}: {condition}: {detail}`. The condition is one of: frame, lanes, ownership, chain, straight, order, cover, whole, pairing, lines, domain, crossing.

The validator runs after `check_values` and `check_owners`. So it may rely on three things already holding:

- every lane reference is in range;
- every side reference is named back;
- every lane-to-lane join is within `JOIN_M` = 0.05 m (lib.rs:725).

All arithmetic is in f64 from the f32 points.

1. **P1, frame.** All four coordinates are finite. The frame runs along x or z (2.1), and L > `JOIN_M`. A slanted frame is refused with "not along x or z"; 2.3 says why.
2. **P2, lanes.** Both runs are non-empty. Every id is checked with `get` before any indexing.
3. **P3, ownership.** No lane is in two runs, whether in one place or across places. One pass over a `Vec<Option<(place, side)>>` sized by the lane count does it.
4. **P4, chain.** Plan 7's V3, unchanged:
   - links inside a run are exactly `[Lane(k+1)]` and `[Lane(k)]`;
   - the first piece is entered only from junction paths, and the last piece leads only into junction paths;
   - both runs come from one junction and lead into one junction, by the paths' `junction` field;
   - a run listed out of order fails here.
5. **P5, straight.** Every point of every piece of run r has the same lateral coordinate, compared as values. That is x for a frame along z, and z for one along x. Call it c_r. Its offset must be within `JOIN_M` of +w_r/2 for the left run, or −w_r/2 for the right. This is tested once per run.
6. **P6, order, cover and whole.**
   - **Order:** inside every piece, `along` strictly increases from point to point. s_1 … s_{m−1} strictly increase and lie strictly inside (0, L).
   - **Cover:** lo_r ≤ 0 and hi_r ≥ L, with no tolerance.
   - **Whole:** lo_r ≥ −`JOIN_M` and hi_r ≤ L + `JOIN_M`. With P4, this limits every loaded place to whole segments, not only generated ones.
   - **Joins:** they are not tested here. `check_owners` holds every join within `JOIN_M` (lib.rs:555-584), and a difference in `along` can never exceed that distance. A gap or overlap below `JOIN_M` is allowed, and the partition gives its points one owner.
   - **The reviewer's cases:** with a +1/32 m gap, piece 0 owns [0, 40.03125), so 40.015625 is piece 0's. With a −1/32 m overlap, piece 1 starts at 39.96875 and owns 39.984375.
7. **P7, pairing.**
   - Each left piece's `right.beyond` is `Lane{x, same_direction: true}`, where x is a piece of the right run whose owned interval overlaps the left piece's by a positive length.
   - Each right piece's `left.beyond` must name an overlapping left piece in the same way.
   - Neither ordinals nor boundary agreement are used. `check_values` already requires the named piece to name it back.
   - So the pairs form a bijection that keeps order: two pairs crossed in order cannot both overlap. The runs then have equal piece counts, paired in order, and their boundaries may differ.
8. **P8, lines.** `Line::Broken` is on the left run's right side and the right run's left side, on every piece. In 1a, a line that may be crossed from one side only is refused.
9. **P9, domain.**
   - The left run's `left.beyond` and the right run's `right.beyond` are not same-direction lanes.
   - Every piece of both runs is on the same street.
   - Within a run, `width` (bit for bit), `kind` and `speed_limit_kmh` (bit for bit) are uniform. The two runs may differ in these: T-2321's regression needs distinct limits (verified 11).
10. **P10, crossing.**
    - **The envelope.** E_r is a closed rectangle:
      - laterally from c_r − w_r/2 − `CLEAR_M` to c_r + w_r/2 + `CLEAR_M`;
      - along the frame from lo_r − `CLEAR_M` to hi_r + `CLEAR_M`, mapped back to world coordinates exactly.
      - `CLEAR_M` = 1/16 m, which binary represents exactly.
    - **What "meets" means.** No crossing area may meet E_r. Every test is inclusive. An area meets E_r when any of these holds:
      - one of its four vertices lies in the closed rectangle;
      - one of its edges is not separated from the rectangle on x, on z, or on the edge's own normal (a touch is not a separation);
      - a rectangle corner lies inside or on the quadrilateral, found by a crossing number using exact orientation signs.
    - **Order of work:** bounding boxes reject first.
    - **Why it is conservative.** By P5 and P6, lane r's real band is exactly [c_r ± w_r/2] × [lo_r, hi_r]:
      - locate's band is closed (locate.rs:400);
      - the band ends at the run's ends, because they have no plain neighbour (locate.rs:414-420).
      - E_r contains the band with 1/16 m to spare.
      - E_r uses the actual c_r, lo_r and hi_r, so offset and end deviations are inside it.
    - **Precision.** An orientation sign is the sign of a difference of two products. f64 gives that sign exactly whenever both products are exact. Where an input makes them inexact, f64's error at district scale is far below 1/16 m, so E_r still contains the band.

**Restore and every load** are covered as in plan 7 (verified 13). A map is built only from a checked network: whenever a pack is read, and on restore.

### 2.3 Transforms, and why the check does not depend on cuts (replaced)

**`cut_across_with` (transform.rs:46).** Two changes:

1. **Authored ends are copied.** Piece 0 starts with `lane.centre[0]`, and the last piece ends with `*lane.centre.last()`.
   - Today `point_at` rebuilds the end as a + (b − a)·1 in f32 (:80, :86), which can differ from b.
   - The reviewer's 2 m diagonal goes from 100.00000001192092 to 99.99999923706055 this way.
   - Cut points are made as they are today.
2. **Runs are rewritten.** Each run becomes the concatenation, in order, of its original lanes' `pieces` lists. `stretch` is copied.

Nothing else in `cut_across` changes: where a line cuts each lane, the 0.5 m retention per lane, the naming of neighbours by middle point, and routes all stay as they are.

**`densify`** needs no code change. It clones the network, keeps every original point and adds points a + (b − a)·t.

**The plain answer on provenance.** Yes: for arbitrary geometry, a tolerance check that stays the same under every equivalent cut must know which points were authored. That is [T-2308](http://127.0.0.1:4400/t/T-2308)'s provenance. [D-0184](http://127.0.0.1:4400/decisions#D-0184) set it as the target.

- Without provenance, any fixed threshold applied to stored points can be crossed by an added point's f32 rounding.
- That happens when an authored point sits within about two f32 ulps of the threshold.
- The reviewer's case: endpoint errors of 0.049999523 and 0.049998474 m, and an added point at 0.050001526 m.

**The choice: a check whose quantity interpolation cannot change.** 1a's places run along x or z (P1), and each run has one lateral value (P5).

- Between two points that share a coordinate, f32 interpolation a + (b − a)·t returns that coordinate unchanged. b − a is zero, zero times a finite t is zero, and adding zero changes no value.
- So no cut and no added point moves c_r, and the lateral tolerance is tested once, on c_r.

**The facts that decide it:**

- district-gen refuses any street not along x or z (lanes.rs:84-91). It writes each lane as two points sharing one lateral coordinate (lanes.rs:321). So every network the project can make today meets P1 and P5.
- [T-2308](http://127.0.0.1:4400/t/T-2308) is todo, size l, with no plan. Waiting would stop 1a with no date.
- Diagonal and curved roads arrive with the hand-drawn district ([T-2114](http://127.0.0.1:4400/t/T-2114)) and the city's roads ([T-2234](http://127.0.0.1:4400/t/T-2234)). Both fall under [D-0184](http://127.0.0.1:4400/decisions#D-0184)'s target series anyway.
- The rule refuses rather than relaxes. The reviewer's diagonal densify fixture is refused before and after densifying, by the same "frame" condition.
- **Its cost:** diagonal places wait for T-2308, in 1a, in 1b and at the widening (9a).

**Why every test in 2.2 gives the same answer after an equivalent cut.** An equivalent cut is one that `Network::check` still accepts.

- The frame, stretch, widths, kinds, limits, streets, lines and crossings are cloned unchanged.
- lo_r and hi_r come from the run's first and last points, which both transforms now copy exactly.
- c_r cannot move under interpolation.
- So P5, cover, whole and P10 take bit-identical inputs.
- **Chain:** `cut_across` links pieces exactly (transform.rs:94-118). Entry and exit paths stay on the run's first and last pieces.
- **Ownership:** new pieces get new ids, each in one run.
- **Order:**
  - New boundaries are cut stations, at least 0.5 m apart and at least 0.5 m from lane ends (`MIN_PIECE_M`, :341).
  - A kept original point lies more than 1e-4 m from a cut (:82).
  - A cut point rounds by at most half an f32 ulp per coordinate: 3.05e-5 m below 1,024 m from the origin, and 6.1e-5 m below 2,048 m.
  - So order holds within 2,048 m of the origin. The district stays within about 625 m.
- **Pairing:**
  - `cut_across` names each piece's neighbour as the neighbour's piece beside its middle point (:161-188).
  - That piece contains the middle's projection, and every piece is at least 0.5 m long, so the overlap is positive.
  - Reciprocity is `check_values`' job.

So every cut the network accepts keeps the place valid, with the same frame, P, sides and original boundaries.

**What stays the network's.** Under seed 94811, a slanted cut is kept on one pilot lane and dropped on the other.

- `check_values` then refuses the network, because a side reference is not named back (verified 16). It refuses the same network with its places cleared.
- Sharing the retention decision across neighbouring lanes would change `cut_across`'s contract (transform.rs:39-40). That is outside 1a, and nothing is filed.

### 2.4 The pack (replaced)

`pack::FORMAT_VERSION` goes from 2 to 3 (pack.rs:12), with a comment line naming lane-change places.

- **Every network's bytes change,** even with no place, because an empty list adds a byte. The district's fingerprint changes.
- **The training ground** has no world (verified 27), so no other network is generated.
- **A sim-protocol round-trip fixture** holds the district's current fingerprint as a literal (verified 27). It never compares that literal with a generated pack, so it stays valid. No production code pins a fingerprint.
- **Packs are generated** (`run.sh` and the drives script), and none is committed.
- **Old local recordings** are refused on the new pack by design (rule 5).
- **Snapshot 11, replay 6 and traffic data 3** do not change (verified 28).
- `unpack` runs `Network::check` through `RoadMap::new` (pack.rs:66). So a malformed place inside a valid v3 pack is refused as `Damaged`, naming the place.

### 2.5 The generator (replaced)

**The description.** `Description` (district-gen lib.rs:26-46) gains `#[serde(default)] pub change_place: Vec<ChangePlaceSpec>`:

```rust
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangePlaceSpec { pub street: String, pub between: [String; 2], pub forward: bool }
```

**Canonical order.** `canonical` (lib.rs:208) does three things:

- it sorts each entry's `between` pair;
- it sorts the entries by street, pair and `forward`;
- it refuses two entries with the same street, pair and direction.

So names given in reverse produce the same bytes, and rule 16 holds. Its doc comment and the generator page's order sentence name the new entries.

**The new module `places.rs`** (about 100 lines). `generate` (lib.rs:188-200) calls it after `extras::furnish` and before `RoadMap::new` (:198). For each entry it:

- finds the street, and refuses an unknown one;
- finds the junction on the street with an arm of each named street. It refuses an unknown name, a name met at more than one junction, and any junction between the two;
- takes `layout.stretches` (lanes.rs:56) for that street and direction between the two boxes, in travel order. It refuses an empty list ("no lanes go that way") and any stretch that does not have exactly two lanes;
- builds the runs from those lanes. The left run is the lane whose right side names the other, so the driving side does not matter;
- sets `stretch` to the midpoint of the two runs' first points and the midpoint of their last points. One expression makes both runs' ends (lanes.rs:321), so they share their `along` exactly and the midpoints sit on P's ends.

Geometric refusals then come from `Network::check` through `RoadMap::new`, naming the place.

**The pilot.** Plan 7's TOML entry is unchanged, and its geometry holds (verified 19).

- Its envelope runs over x from −0.0625 to 6.5625 and z from −493.4375 to −408.1875.
- The district's two crossings, at (0, −300) and (75, −400), are far from it (district.toml:127-131).

**Provenance** (district.toml:20-28). "Date: 2026-11-16, every value" becomes "every value but the lane-change place, 2026-12-13 (T-2107)". The D list gains the lane-change place.

### 2.6 The TrafficMap index (replaced)

```rust
/// Each lane-change place's runs as partitions of its P, and each run lane's slot. Stage 1b reads them.
pub(crate) struct PlaceIndex { slots: Vec<Option<Slot>>, runs: Vec<[Run; 2]> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slot { pub place: u32, pub side: u8, pub x0: f64 }
struct Run { pieces: Vec<LaneId>, starts: Vec<f64> } // starts: ChangePlace::partition
pub(crate) fn index_places(network: &Network) -> Result<PlaceIndex, String>;
impl PlaceIndex {
    pub(crate) fn slot(&self, lane: LaneId) -> Option<Slot>;
    pub(crate) fn piece_at(&self, place: u32, side: u8, x: f64) -> Option<LaneId>;
}
```

- **x0** is where the part of P the piece owns starts: 0 for a run's first piece, otherwise s_k.
- **`piece_at`** is a binary search over the starts. It returns `None` for x outside [0, L], for a non-finite x, and for a place or side out of range.
- **`index_places`** refuses, naming the place:
  - a place count beyond u32;
  - a run lane out of range;
  - a lane in two runs.

  It checks every one with `get` before indexing, and passes on any refusal from `partition`. The index and the validator therefore share one coordinate.
- **`TrafficMap::new`** (traffic_map.rs:241-245) already returns `Result`.
  - It calls `index_places(network)?` once and keeps the result in a private field `places`.
  - The field is read through `pub(crate) fn places(&self) -> &PlaceIndex`.
  - Restore builds two maps (verified 24), so "once" means once per `TrafficMap::new`.
- **`#[allow(dead_code)]`** sits only on `places()`, `slot` and `piece_at`, with a comment naming stage 1b. Tests read them, and the allowance goes when 1b does.
- **Isolation.** The index uses only road_network items, as `traffic_map_alone.rs` requires (:36-47). Its tests sit in `traffic_map_tests.rs`, declared in sim-core `lib.rs`, so that test's list of files stays the same.
- **The contract** (modules.md:126-142) changes in three places:
  - **Owns** gains the places' index.
  - **Exposes to the crate** gains `PlaceIndex` (`slot`, `piece_at`), `Slot`, `index_places` and `TrafficMap::places`.
  - **How it is replaced** adds "the same partitions, and refuses the same networks".

### 2.7 What 1a does not guarantee (new)

1a's index is geometry only. It does not establish:

- **signal room:** that a driver can signal for the required time before P;
- **movement feasibility:** that a car can finish a change inside P at the speeds it may have;
- **conflict exclusion:** that a change never meets another driver, a junction grant or a crossing user;
- **finite fallback:** that a driver who cannot change has a bounded way to carry on its route.

1a also does not accept:

- diagonal or curved places;
- places over part of a segment;
- a line that may be crossed from one side only;
- more than two lanes going one way.

Its cut argument holds within 2,048 m of the origin, for densify steps of 1 mm or more. These load and restore obligations stay with stage 1b, under its own reviewed plan (9a).

## 3. Tests (replaced)

**Every refusal test asserts two things.** First, the network with its places cleared passes `Network::check`. Second, with the place, the network is refused with "place 0: {condition}". So each mutation provably reaches the condition it targets.

### road-network: the new `place_tests.rs`

It sits beside `place.rs`, declared with `#[cfg(test)] #[path] mod tests;`. [T-2307](http://127.0.0.1:4400/t/T-2307)'s `tests.rs` is left alone.

**The fixture** mirrors the pilot:

- two same-direction lanes at x = 1.625 and 4.875, width 3.25;
- each in two pieces joined at z = −40;
- a junction and paths at each end;
- an opposing lane on the left and the kerb on the right;
- stretch [(3.25, 0), (3.25, −85.125)].

Variants add a third lane, crossings or a diagonal copy.

| Condition | Refused | Accepted |
|---|---|---|
| frame | NaN; zero length; the reviewer's diagonal frame (15,0)→(95,60) with its two lanes, before and after `densify(1.0)`, with the same refusal | the fixture |
| lanes | an empty run; an id out of range | |
| ownership | a piece in both runs; a piece in two places | |
| chain | an interior branch; a first piece entered from a lane; a last piece leading into a lane; different entry junctions; a run listed out of order | |
| straight | points inserted at x = 4.90625, z = −20 and −30 in the right run; an offset error of 1/16 | an offset error of 3/64, also after `densify(1.0)` and seeded cuts, with c_r identical bit for bit |
| order | 0, 60, 40, 85 inside one piece; the frame reversed | |
| cover | the frame's start 1/32 behind the runs; its end 1/32 beyond them | |
| whole | the frame's start 1/16 inside the runs; a frame ending 10 m early | the frame's start 1/32 inside the runs |
| partition | | a join gap of +1/32: 40.015625 is piece 0's. A join overlap of −1/32: 39.96875 and 39.984375 are piece 1's. A 1/32 m piece, with its own interval |
| pairing | crossed reciprocal names; a pair that is not adjacent, across three lanes | boundaries at 39.25 and 39.375, named by middle point |
| lines | Solid on either facing side (two tests) | |
| domain | a third same-direction lane; a mixed width, kind or limit within a run; two streets | |
| crossing | a crossing over the centre line; one in a band's outer half, missing the centre line; one starting at 6.515625 beside a straight band ending at 6.5; an exact touch at 6.5625; an area inside the band (only the vertex part catches it); the band inside an area (only the corner part); an edge through the band with both ends outside and no band corner inside (only the edge part) | just clear at 6.578125 |

**Transforms:**

- `cut_across` keeps a lane's authored ends. The fixture is the reviewer's diagonal from (−80,−60) to (0,0), a 2 m lane shifted by (0.6, −0.8), under seeded cuts. Its last point stays bit-identical; this test fails today.
- The fixture's place under seeded cuts, under `densify(1.0)`, and under both:
  - the frame, L, c_r, lo_r and hi_r are identical bit for bit;
  - each run equals its original lanes' pieces, in order;
  - every original boundary is still a boundary.
- **M-x0's decisive test.** The fixture is moved 0.1 m north and cut across at z = −33.3 and −61.7.
  - The test first asserts that the fixture tells the mutant apart: at least one new piece's f32 sum of piece lengths differs from its `along`.
  - This session's f32 emulation gives 33.20000076293945 against 33.19999923557043 for the first cut.
  - It then asserts that every piece's partition start equals `along` of its first point, computed by the test itself.

**Pack:**

- a round trip with a non-empty place;
- v2 refused: a v3 pack re-encoded with version 2 gives `FormatVersion{2, 3}`;
- fingerprints that differ only by places;
- malformed v3 places with valid checksums, refused through `unpack` as `Damaged`, naming the place: an id out of range, an empty run, a NaN frame, a diagonal frame.

### district-gen: `tests.rs`

- **The district holds exactly one place.** It is checked by geometry, as plan 7 listed, plus x0 values of 0 and 40.
- **The generator's refusals:**
  - an unknown street; an unknown cross street;
  - names that do not bound one segment;
  - a direction with one lane;
  - a missing direction on a one-way street;
  - duplicates given with the names in opposite orders;
  - the southbound counterpart, Mill lane to Cross street. Its inner line turns solid for Cross's left-turn approach, so it is refused as "place 0: lines".
- **Reversed `between` names** give the same pack bytes.
- **The original order test** (tests.rs:652) is kept unchanged.
- **A new two-direction order test** uses a separate two-way street, with two broken-line lanes each way between two unsignalled junctions. Both directions have entries. Twelve seeded shuffles of every list and of each `between` give identical bytes.
- **Cuts.** The district under its rule-13 seeds and `densify(1.0)` still passes, with the same frame, P and c_r.
- **H2.** The fixture is the district with (−1.59375, −447.25) inserted into the opposing inner lane that spans that point, found by geometry.
  - With seed 5863 and count 3, `Network::check` passes.
  - The run boundaries, read from the stored points, differ by more than `JOIN_M`. The reviewer gives them as 39.253143310546875 and 39.354705810546875. The place stays.
  - With seed 94811, the network is refused with "does not have it beside itself", and the same happens with places cleared.

### sim-core: the new `traffic_map_tests.rs`

It is declared in sim-core `lib.rs`.

- **The district.** The four pieces' slots are (0, side, 0.0) and (0, side, 40.0). Every other lane, and an id out of range, gives `None`. `piece_at` is tested at 0, 39.999, 40 and 85.125, and outside P.
- **Cut, densified, and both.** L and each original piece's x0 are identical bit for bit. x0 strictly increases along each run, and every slot's x0 equals the partition start.
- **The seed-5863 network.** `piece_at` answers each run from its own partition.
- **`index_places` on unchecked networks:** a run lane out of range and a lane in two runs. Each gives an `Err` naming the place, and nothing panics.

### Existing tests that now carry a place

- rule 13's three: district-gen :516; sim-core `traffic_tests.rs:859`, which is T-2321's file, run but not edited; and sim-server's;
- rule 16's: district-gen :652.

They must pass unchanged in what they assert.

## 4. Mutants (24) (replaced)

| # | Mutant | The test that fails |
|---:|---|---|
| 1 | M-order: `along` need not increase inside a piece | the 0, 60, 40, 85 reversal |
| 2 | M-gap: a point's owner taken from each piece's own geometric extent | the +1/32 gap: 40.015625 has no owner |
| 3 | M-boundary: a boundary owned by the earlier piece | the −1/32 overlap: 39.96875 belongs to piece 1 |
| 4 | M-cover: the ends may fall short by up to `JOIN_M` | the 1/32 shortfalls at both ends |
| 5 | M-whole: no limit on overhang at the ends | the 1/16 overhang and the frame ending early |
| 6 | M-list: pieces sorted by `along` before the checks | the run listed out of order |
| 7 | M-immediate: `beside` instead of the facing reference | the pair that is not adjacent, across three lanes |
| 8 | M-ordinal: k-th pieces paired, with boundaries within `JOIN_M` | boundaries at 39.25 and 39.375; seed 5863 |
| 9 | M-overlap: no overlap test | the crossed reciprocal names |
| 10 | M-axis: any frame accepted, along the larger difference | the diagonal frame, before and after densifying |
| 11 | M-straight: no single-value check | the points inserted at x = 4.90625 |
| 12 | M-centre: `crosses` on the centre line instead of the envelope | the crossing in a band's outer half |
| 13 | M-margin: the envelope without `CLEAR_M` | the crossing at 6.515625 |
| 14 | M-inclusive: strict comparisons in the envelope test | the exact touch at 6.5625 |
| 15 | M-frame: no finiteness or length check | the NaN and zero-length frames |
| 16 | M-branch: no check of the chain inside a run | the interior branch |
| 17 | M-domain: no two-lane check | the third same-direction lane |
| 18 | M-uniform: no limit check | the mixed limit |
| 19 | M-shared: no shared-piece check | the piece in both runs |
| 20 | M-cut-runs: `cut_across` leaves runs alone | the fixture's cut place, and rule 13's three tests |
| 21 | M-endpoint: `cut_across` rebuilds lane ends with `point_at` | the diagonal lane's ends |
| 22 | M-canonical: places kept in description order | the two-direction order test |
| 23 | M-x0: the partition from summed f32 piece lengths | the decisive x0 test, with its check that the fixture tells it apart |
| 24 | M-bounds: `index_places` indexes without `get` | an out-of-range run lane gives `Err`, not a panic |

**The procedure.** The script `$S/mutant.py` is rewritten from scratch. For each mutant:

1. Before applying it, the target file's hash must equal its copy in `$B/built`. That copy is taken after the build and before R4.
2. Apply the mutant's stored patch. `diff -u` between the built copy and the file must equal the patch's hunks exactly.
3. Build the crate's tests. A mutant that does not compile is reported as not run, never as killed.
4. Run only the named test, with `--exact`. It must exit non-zero, and the output must contain the stored assertion text.
5. Restore the file from `$B/built` under a trap on EXIT, INT and TERM.
   - Before restoring, check that the file still differs from the built copy only by the patch. If it does not, stop and report, overwriting nothing.
   - After restoring, check the hash.

Results go to `$H/mutants/<name>/`: the patch, `build.log`, `test.log` and `result`.

## 5. Runs and evidence (replaced)

**Folders.** Codex's sandbox cannot write under `.git`, so evidence follows the per-task convention under `~/.local/state`:

- `H = /Users/visortelle/.local/state/awsmdb-sim-extra/codex/T-2107-1a`
- `S = $H/scripts`
- `B = $H/build`, holding `$B/orig` (the files before the first edit) and `$B/built` (the files after the build)
- `$H/F0`, `$H/FA`, `$H/packs`, `$H/mutants`
- the report in `$H/last.md`

The builder reads T-2250's scripts under `.git` (reading is allowed), copies what it uses into S, and rewrites what the review found weak. Before the first run, `grep -l 'T-2250\|claude-handover' $S/*` must find nothing.

**Every script:**

- is bash with `set -euo pipefail`;
- writes each command's exit code to a file and checks it;
- exits non-zero if any child failed;
- runs inside `nix develop` from the repository root.

**The manifest** (`$S/manifest.sh`) records:

- `fp.sh`'s 170-file list plus the new files;
- `rustc -vV`, `cargo -V`, and the version of Godot that the game script uses;
- every TOML under `driving-simulator/data` and `driving-simulator/game`;
- every script in S, and the packs.

It is taken before and after each capture. Between F0 and FA, only the files declared in section 11 may differ. Any other difference voids FA, and F0 is taken again.

**R0, after T-2321's build is in the tree:**

1. the quiet check;
2. save the originals to `$B/orig`, then take the manifest;
3. build `sim-headless` and generate the v2 district pack into `$H/packs/v2`;
4. capture F0 with `$S/capture-1a.py`. It runs each of the 38 `target/debug/sim-headless data/scenarios/<name>.toml --check` itself and keeps stdout, stderr and the exit code. It exits non-zero unless there are exactly 38 runs and all exit 0.

**R1:** `cargo test` for road-network, district-gen, sim-core and sim-server with `--no-fail-fast`, and clippy for the same crates. Every exit code is checked.

**R2:**

1. rebuild, and generate the v3 pack into `$H/packs/v3`;
2. capture FA, then take the manifest;
3. run `$S/compare-1a.py F0 FA`. For each scenario:
   - both exit codes are 0;
   - the full stdout is byte-equal once one thing is replaced: the hex value after `state_hash=` on the `# final_tick` line (sim-headless.rs:176);
   - selectors, faults, finish lines, final ticks and every path row are compared exactly as they are.

   Any other difference fails the run. The builder stops and reports, and adds no further normalisation.

**Expected differences, explained in `last.md`:**

- **Every state hash changes,** because it includes the snapshot header's build ID, and that ID changes with road-network and sim-core (verified 30).
- **The pack changes** from v2 to v3, in its bytes and its fingerprint.

**R3, the game.** `$S/game-1a.sh` does three things:

1. it regenerates the pack the way the game does and runs the district check;
2. it requires exit 0 and a line starting "DISTRICT OK" (`game/tests/district.gd:231`);
3. it compares the game's pack with `$H/packs/v3` byte for byte.

**R4:** the 24 mutants of section 4.

**R5, the pages:**

- `pageSize` of each touched page;
- docs lint, with sentences of at most 35 words;
- a grep confirming that generator.md and README:249 cite the new numbers 21 to 26.

`track check` is for the sim-extra session.

**R6:** the closing manifest, the fingerprint, and the hashes of every touched file.

There are no long runs and no measurements, because no driver reads a place.

## 6. Pages (replaced)

| Page | Now | Change | Expected |
|---|---:|---|---:|
| sim-world/README.md | 19,788 | New item 14 under "What a network must be", with its marker. Items 14 to 30 renumbered 15 to 31, and README:249's "rules 20 to 25" becomes "21 to 26" (0 characters). Pack "format version 2" becomes 3 at :189 (0). The holds list stays, since the item names the place. | ≈ 19,959 |
| sim-world/generator.md | 7,251 | Lane-change places added to the description list (:27-29), the order sentence with its refusal (:31-34) and the lay-out list (:36-45). A new "Lane-change places" section: the entry and the pilot, the refusals, 2.2 in prose, why along x or z, the partition, the envelope, what cuts and densify do, and 2.7. The citations at :90 and :95-102 renumbered from 20–25 to 21–26 | ~10,500 |
| modules.md | 11,823 | The traffic_map contract, as in 2.6 | ~12,100 |
| sim-traffic/README.md | | No change. The gap "No lane changes" (:276) stays until movement ships. | |
| system-model.md | 19,930 | No change | |

**The new item** measures about 171 characters. pageSize leaves the link's path out:

> 14. A [lane-change place](generator.md#lane-change-places) is refused unless its two lanes run straight, side by side, one way, broken between and clear of crossings. <!-- T-2107 -->

That leaves about 41 characters spare. If sim-world/README.md would pass 20,000, the builder stops and reports. No fact is cut.

## 7. Sizes and modules (replaced)

Production lines are counted as the size rule counts them:

| File | Now | After |
|---|---:|---:|
| road-network `lib.rs` | 757 | ~765 |
| road-network `place.rs` (new) | — | ~250 |
| road-network `transform.rs` | 401 | ~415 |
| road-network `pack.rs` | 75 | ~76 |
| district-gen `lib.rs` | 269 | ~295 |
| district-gen `places.rs` (new) | — | ~100 |
| district-gen `extras.rs` | 747 | untouched |
| sim-core `traffic_map.rs` | 507 | ~590 |

- **No file nears the 1,500 guide,** so no split plan or exception is needed.
- The two new files are single-file modules with their tests beside them, which modules.md allows (:186-188).
- road-network `lib.rs` will appear in the next size table.
- The builder measures at handoff, for the sim-extra session's `project/module-sizes.yaml`.

**The public API gains:**

- `road_network::{ChangePlace, Frame, CLEAR_M}`, with `ChangePlace::{frame, partition}` and `Frame::{along, offset, length}`;
- `Network::places`;
- `pack::FORMAT_VERSION = 3`;
- `district_gen::Description::change_place` and `ChangePlaceSpec`.

**In sim-core, to the crate only:** `PlaceIndex`, `Slot`, `index_places` and `TrafficMap::places`.

## 8. Performance, authorization and boundaries (replaced)

**Performance.**

- **The validator** is linear in the places' run points, plus one ownership array over the lanes. It also scans places × crossings × four edges, with bounding boxes rejecting first: 1 × 2 in the district.
- That last term is an all-pairs scan, which [D-0184](http://127.0.0.1:4400/decisions#D-0184)'s target rules out at scale. Before places widen, an interval or grid index over crossings replaces it, measured on a large network.
- **The index** costs one pass over run pieces per `TrafficMap::new`.
- **Nothing runs per tick.**

**Authorization.** Nothing changes: this is offline geometry with no client surface and no personal data. The pack loader stays an input boundary, so a malformed place in a pack is refused by name.

**Boundaries** ([D-0098](http://127.0.0.1:4400/decisions#D-0098)).

- **Ownership:**
  - road-network owns the place, its frame, its partition and its check (`place.rs`), and keeps authored ends through cuts (`transform.rs`);
  - district-gen owns the description and the placing (`places.rs`);
  - `traffic_map` owns the index.
- **The seam:** another maker supplies `Network::places` and passes the same check. Stage 1b reads the index.
- **What migrates:** every pack, regenerated at v3.
- **Blast radius:** as in plan 7, plus every cut network's lane ends, which are now exact.

## 9. Stage 1b: next, not planned here

Plan 7's section 9 holds unchanged.

## 9a. What 1a adds to stage 1b (new)

- 1b gets its own plan review and build verdict before the first movement edit. 1a's verdict does not cover it.
- 1b uses `Frame::along` and the index's partitions as its one coordinate, for progress, piece changes, extents, braking and completion (D4).
- **The axis rule binds 1b.** D4's diagonal test becomes a long place along x or z, under cuts and densifying. Diagonal places wait for [T-2308](http://127.0.0.1:4400/t/T-2308).
- 2.7's four obligations become 1b's load and restore checks: signal room, feasibility, conflict exclusion and finite fallback.
- 2.6's dead-code allowance is removed when 1b reads the index.

## 10. Risks (replaced)

- **The axis rule postpones diagonal places** to [T-2308](http://127.0.0.1:4400/t/T-2308). Every network made today passes it; a hand-drawn one may not.
- **The endpoint copy changes every cut network's lane ends** to the authored ones. That brings cut networks closer to the original. R1 shows any test that relied on the rebuilt ends.
- **Cuts like seed 94811 stay refused** by the network's own check. The place adds no refusal. Sharing the retention decision would change `cut_across`'s contract, a separate question for the owner.
- **`CLEAR_M` refuses any crossing within 1/16 m** of a run's band, ends included. No district crossing is near one. A future crossing at a lane end would be refused, by name.
- **The crossing scan** grows as places × crossings (section 8).
- **Other sessions are changing simulator inputs.** The manifests, not a quiet check, decide whether F0 and FA can be compared.
- **The world README** keeps only about 41 characters spare after the edit.
- **A stage-1a build verdict** could silence the tracker's plan warning for the whole task. So the verdict names stage 1a only, and all four acceptance items stay open (section 11).

## 11. Handoff draft and acceptance (replaced)

[T-2107](http://127.0.0.1:4400/t/T-2107) stays `in-progress`, with all four boxes open. The sim-extra session logs the build verdict before the first edit, worded: "stage 1a only (D-0188 places, no movement); stage 1b needs its own plan review and verdict."

The progress-entry draft, for `track log T-2107 --kind progress --as claude`:

> **What:** stage 1a of [D-0188](http://127.0.0.1:4400/decisions#D-0188).
> - A lane-change place in the road network, along x or z.
> - Its check covers the frame, the lanes, the chain, one lateral value per run, and one partition of P with exact ends over the whole segment. It also covers pairing by overlap, the broken line, the two-lane domain and a crossing envelope.
> - `cut_across` keeps authored lane ends and rewrites the runs.
> - The pack is now v3.
> - The generator's description, canonical order and pilot place, with its provenance.
> - The traffic map's fallible index.
>
> No driver reads a place.
>
> **How verified:** [R0 to R6 from `$H`: suites and clippy; 24 of 24 mutants with their assertions; the 38 drives equal except the final state hash; the game check and its pack; page sizes; manifests].
>
> **What was skipped:** stage 1b (sections 9 and 9a); diagonal places ([T-2308](http://127.0.0.1:4400/t/T-2308)); the build review by Claude, when the owner asks.

**Links for the sim-extra session:**

- **Code:**
  - road-network `src/lib.rs`, `src/place.rs`, `src/transform.rs`, `src/pack.rs`;
  - district-gen `src/lib.rs`, `src/places.rs`;
  - sim-core `src/traffic_map.rs`, and `src/lib.rs` for one declaration;
  - `data/worlds/district.toml`.
- **Tests:** road-network `src/place_tests.rs`; district-gen `src/tests.rs`; sim-core `src/traffic_map_tests.rs`.
- **Pages to touch:** sim-world/README.md, sim-world/generator.md, modules.md.

**Questions for the plan reviewer:**

1. Is the axis rule, with diagonal places waiting for [T-2308](http://127.0.0.1:4400/t/T-2308), an acceptable answer to H4?
2. Is pairing by overlap, with seed 94811's refusal staying the network's, an acceptable answer to H2?
3. Is `CLEAR_M` = 1/16 m, ends included, the right margin?

## 12. Hashes (replaced: first 16 hex of SHA-256, at 05:41Z)

**Tree fingerprint:** `0ce76742d8f7818b`, over 170 files. It changed from `96495454a5e2e999` through T-2321's `traffic.rs` and `traffic_tests.rs` only.

| Hash | File |
|---|---|
| e5bbf93fa799f993 | road-network `lib.rs` (759 lines) |
| b58b53b5b10b741d | `transform.rs` |
| 284db918bdb4f430 | `pack.rs` |
| cb07876ff8351980 | `locate.rs` |
| 21b924c48b78e2d0 | road-network `tests.rs` (T-2307's; not touched) |
| 1799a9fe48018329 | district-gen `lib.rs` |
| 3d57a63ee21dd9b2 | `lanes.rs` |
| 473b08e14688bc74 | district-gen `tests.rs` |
| 0cd281d787479010 | `traffic_map.rs` |
| 9acdea7c0f9824ff | sim-core `lib.rs` |
| 0b15d670526b4b1e | `traffic.rs` (T-2321's, being built; not touched) |
| 89d1d449803860ed | `traffic_tests.rs` (T-2321's, being built; not touched) |
| 920b73d3be74123b | `tests/traffic_map_alone.rs` |
| 8219596ab3cc7311 | `tests/traffic_modules.rs` |
| bfef682dd824b23e | `sim-headless.rs` |
| 9b2cb095e90f9418 | `game/tests/district.gd` |
| b2143cf3cb958361 | `data/worlds/district.toml` |
| a3f86a18d713b11c | sim-world/README.md |
| 8c6a6e70b3179ac0 | generator.md |
| 8d340d15bfc1dc7e | modules.md |
| d423c6f88957012a | system-model.md |
| 8ddd71bad2211663 | sim-traffic/README.md |
| ec33f8d8a95c7dcf | plan-7.md |
| 7d3f31f6f074894c | plan-7.answer.json |
| 3debccfbcee361cf | D-0188.md |
| c057e80e458f7fe4 | D-0184.md |
| dc62bb71c92031f8 | T-2107.md |
| b0f9dc0445f52ff3 | T-2308.md |
| d45133b703adc734 | T-2151 `baseline.py` |
| b8aa2a0961e3c843 | `codex/T-2321-prompt.md` (the evidence-folder convention) |
| 45d360bf3a92faf1 | `docshape.ts` |

**Cited lines, re-pinned at 05:41Z:**

- **road-network `lib.rs`:** `Side` :51, `Beyond` :57, `Lane` :74, `Network` :262-277, `check` :284-287, `check_values` :289, reciprocity :332-359, `check_owners` :518, joins :555-584, crossings :646-653, `beside` :697, `JOIN_M` :725, `crosses` :742.
- **`transform.rs`:** `densify` :11-33, the contract :35-40, `cut_across_with` :46, ends rebuilt :80 and :86, points kept away from cuts :82, chaining :94-118, neighbour naming :161-188, `seeded_cuts` :241, `MIN_PIECE_M` :341, `point_at` :355-363.
- **`locate.rs`:** the band :214, the closed half width :400, run ends :414-420, `inside` :560.
- **`pack.rs`:** `FORMAT_VERSION` :12, `unpack` :48-67.
- **district-gen `lib.rs`:** `Description` :26, `generate` :188-200, `RoadMap::new` :198, `canonical` :208.
- **`lanes.rs`:** the axis rule :84-91, `Stretch` :56, lane centre lines :321.
- **`traffic_map.rs`:** `TrafficMap` :216, `new` :241-245.
- **`traffic_map_alone.rs`:** the list of files read, :36-47.
- **`sim-headless.rs`:** the final line :176.
- **`district.gd`:** DISTRICT OK :231.
- **`district.toml`:** provenance :20-28, crossings :127-131.
- **sim-world/README.md:** items :37-78, the check :170-185, the pack :189, the rule citation :249.
- **generator.md:** :27-45 and :90-102.
- **modules.md:** :126-142 and :186-188.
- **sim-traffic/README.md:** :276.

---

# Appendix: plan 7 sections cited unchanged (copied verbatim from plan-7.md)

## Plan 7 section 0. Level, roles, order and window

- **Level:** key ([D-0160](http://127.0.0.1:4400/decisions#D-0160)).
- **Plan:** Claude Opus 5.5 at max.
- **Plan review and build:** Codex gpt-6.3-astra at max.
- **Build review:** Claude, when the owner asks ([D-0154](http://127.0.0.1:4400/decisions#D-0154)).
- **Registry writes:** the sim-extra session's, including the stage-1a build verdict before the first edit. Nobody approves or commits. If Codex runs out, go on and mark the task not reviewed.

**The window.**

- **T-2321.** It is building on `traffic.rs` and `traffic_tests.rs` now. Stage 1a touches neither file. Its "before" capture (F0) is taken only after T-2321's build is in the tree. Two drives run with traffic (`district-contact`, `district-route-traffic-clean`), and T-2321's fix may change them. So no comparison may straddle it.
- **[T-2307](http://127.0.0.1:4400/t/T-2307)**, in review, changed road-network's `lib.rs`, `locate.rs` and `tests.rs`, and sim-core's `street.rs` and `route.rs`.
  - Stage 1a edits `lib.rs` in three small places and never touches the other four files. Its tests go in new files.
  - The builder takes a copy of `lib.rs` and `transform.rs` before editing, so stage 1a's diff can be told apart from T-2307's.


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

