# T-2309 plan 1

> Session note (2026-12-13): the planner's scripts named below (f32.py, f32b.py, highs.py, verify.sh) are also kept durably in .git/claude-handover-2026-12-06/sim-extra/T-2309/scripts/, byte-identical copies of the scratchpad files.

**Task.** [T-2309](http://127.0.0.1:4400/t/T-2309), "Design how road-network maps each piece to its original line". It is the first child of [T-2308](http://127.0.0.1:4400/t/T-2308). The series runs T-2309 (design), then [T-2310](http://127.0.0.1:4400/t/T-2310) (pack), then [T-2311](http://127.0.0.1:4400/t/T-2311) (RoadMap queries and traffic), then [T-2312](http://127.0.0.1:4400/t/T-2312) (painter through the bridge).

**How it was made.** Claude Opus 5.5 planned it on 2026-12-13 and changed nothing in the repository. I read every file:line cited below myself in this session; the SHA-256 prefixes are at the end. The numbers marked f32 come from a script that rounds every operation to f32. Double rounding is harmless for +, −, ×, ÷ and √ because 53 ≥ 2·24+2. The scripts are `/private/tmp/claude-501/s/506285036372/scratchpad/t2309/f32.py` and `/private/tmp/claude-501/s/506285036372/scratchpad/t2309/f32b.py`. The build copies them to `project/reviews/T-2309/` with their output.

**Path shorthands.**
- RN = `driving-simulator/crates/road-network/src`
- SC = `driving-simulator/crates/sim-core/src`
- DG = `driving-simulator/crates/district-gen/src`
- GB = `driving-simulator/crates/godot-bridge/src`
- SM = `docs/driving-simulator/system-model.md`
- WR = `docs/driving-simulator/sim-world/README.md`

## 0. In short

**The design.**
- A stored network holds each lane's authored centre line once, in a new `lines` table.
- A stored lane becomes a *piece*: a pair of stations `[from, to]` on one line.
- When it loads, RoadMap checks the pieces by comparing stored numbers and ids only.
- It then *folds* the pieces back into one lane per line. The result is today's `Network` type, with lane k being line k.
- RoadMap builds itself on that fold exactly as it does today.
- Every query, every sim-core consumer and the bridge read only the fold.

**Why that makes it exact.** Any two validated subdivisions of the same lines fold to the same bytes, so every answer is the same bits. The generated district has one piece per line, and its fold equals today's network, so nothing changes there.

**Properties.**
- **Exact, not tolerant.** `fold(cut(S)) == fold(S)` byte for byte, and the tolerance is zero inside the guarantee.
- **Cuts and added points become subdivisions.** Each adds station boundaries computed from the line alone. So cut and densify commute, repeated cuts are idempotent, and no vertex is ever moved or dropped.
- **Acceptance does not depend on how a line is cut.** No check compares a piece boundary with geometry. So every subdivision of a valid network is valid, and no subdivision of an invalid one is.
- **Linear cost.** There is one pass over points, pieces, links, references and route steps. There is no sort, no pairwise loop and nothing in the 60 Hz step.
- **Small blast radius.** road-network and district-gen's pack call change. sim-core, the bridge and the game keep today's `Network` type and API, because the fold is that type.
- **No production code in T-2309.** It records this design, once reviewed, and its numeric evidence.

## 1. Is it still worth doing?

**Still needed; nothing has delivered part of it.**
- `Lane` has no line or station field (RN/lib.rs:73-90).
- The cutter still does four things that make answers depend on the cut:
  - it skips cuts that would leave a short piece (RN/transform.rs:63-69);
  - it drops authored vertices within 1e-4 m of a cut (RN/transform.rs:82);
  - it rebuilds piece ends by f32 interpolation (RN/transform.rs:80, 86);
  - it rewrites route ends as local distances (RN/transform.rs:224, 227).
- `densify` splits each segment into equal parts and adds vertices (RN/transform.rs:11-33). So densify-then-cut differs from cut-then-densify.
- The expected failure `t_2306_distance_round_trip_at_a_cut_bend` is still pinned with `should_panic` (RN/tests.rs:821-837).
- [T-2107](http://127.0.0.1:4400/t/T-2107) waits for T-2308 (project/work/T-2107.md:39).
- [D-0184](http://127.0.0.1:4400/decisions#D-0184) sets the target (project/decisions/D-0184.md:30) and the seam (38-40).

**One fact has changed since the task was written.** The `Link` fallback in `locate` is gone: `match_key` is now offset, side, direction (RN/locate.rs:32-34). A full tie still keeps the first candidate in grid-cell order, because the comparison is a strict `<` (RN/locate.rs:403). So an id still decides full ties, and [T-2315](http://127.0.0.1:4400/t/T-2315) stands as written.

## 2. The design

### 2.1 Two forms of one network

- **Stored form, `Stored`** (new, in `RN/lines.rs`). Packs, district-gen and the transforms carry it. It holds lines, pieces and the other records.
- **Whole-line form, `Network`** (today's type, unchanged). RoadMap is built on it and every consumer reads it. Lane k of the fold is line k. Its `centre` is the authored line.

### 2.2 Types road-network owns

```rust
// RN/lines.rs (new module, about 350 lines expected)
pub type LineId = u32;

/// One stored lane: the stretch [from, to] of line `line`, in metres along it (stations).
pub struct Piece { pub line: LineId, pub from: f32, pub to: f32 }

/// A network as stored: the authored lane centre lines, the pieces that cover them, the other records.
pub struct Stored {
    pub lines: Vec<Vec<Point>>, // direction of travel, at least 2 points; never cut or edited
    pub pieces: Vec<Piece>,     // pieces[k] is lane k of `network`
    pub network: Network,       // today's records; every network.lanes[k].centre is empty (one geometry only)
}

pub fn stations(line: &[Point]) -> Vec<f32>;  // §2.3: the only length function
pub enum Owner { Start, End }

impl Stored {
    pub fn check(&self) -> Result<(), String>;                     // §2.4
    pub fn fold(self) -> Network;                                  // §2.5 (consumes; lines are moved, not copied)
    pub fn piece_at(&self, line: LineId, s: f32, who: Owner) -> u32; // §2.10
}

impl From<Network> for Stored { /* one piece [0, len] per lane; line k = lane k; centres moved into lines */ }
```

**Junction paths.** Connectors stay as today: each is its own line, never subdivided, and `Connector.centre` is unchanged.

**Every lane reference in the stored records names a piece.** There are two kinds:
- **End references** must name the piece that owns that end:
  - `Connector.from` names the owner of the line's end; `Connector.to` the owner of its start.
  - The real links: `next` on a line's last piece and `previous` on its first piece.
  - `StopLine.lane` names the last piece.
  - A route's first and last steps name the owners of `start_s` and `end_s`.
- **Line references** may name any piece of the line: `Beyond::Lane { lane }` in a `Side`, `Sign.lane`, `ParkingBay.lane` and `Crossing.lanes`.

**Routes.** `Route.start_s` and `end_s` become stations on the line of the first and last step, not local distances. Today they are local after a cut (RN/transform.rs:224, 227).

**API changes.**
- `pack(&Stored)`; `unpack` decodes a `Stored` and returns a RoadMap (RN/pack.rs:46-68).
- New `RoadMap::from_stored(Stored)`.
- `RoadMap::new(Network)` stays for fixtures, as `from_stored(Stored::from(network))`. Today's callers, such as the recorder example, keep working.
- `Network::check` stays the whole-line check, run on the fold.

### 2.3 The fixed accumulation order

- `stations(line)`: s₀ = 0.0f32, and s_{i+1} = s_i + √(dx·dx + dz·dz), with dx = b.x − a.x and dz = b.z − a.z.
- All in f32, folded in ascending vertex order, with no fused multiply-add.
- `len(line)` is the last station.
- This is exactly how RoadMap computes lengths today (RN/locate.rs:61-67, with `distance` at 554-557).

One function serves RoadMap, `Stored::check`, the transforms and `From<Network>`. The cutter's own distance uses `powi(2)` (RN/transform.rs:343-344). That is an intrinsic whose lowering is not specified, so it is removed.

Sums across lines keep their current order: walks, route distances, and `link_length` in f64 (SC/traffic.rs:1043). They run on the fold, so they come out the same for every subdivision.

### 2.4 Validation (`Stored::check`)

Each rule compares stored numbers or ids. None compares a piece boundary with geometry.

- **V1 Values.**
  - Every line has at least 2 finite points and no two consecutive equal ones (today's `line_ok`, RN/lib.rs:300-304).
  - Every `piece.line` is in range; `from` and `to` are finite; `from < to`.
  - Every stored lane's `centre` is empty.
- **V2 First pieces.**
  - One pass over the pieces sets `first[line]` to the piece with `from == 0.0`.
  - A second such piece on one line is an overlap; a line with none is not covered.
- **V3 Chains.** Start at `first[line]`. While `p.to < len(line)`:
  - `p.next` must be exactly `[Lane(q)]`;
  - `q.line == line` and `q.from == p.to`, bitwise;
  - `q.previous == [Lane(p)]`, and `q` has not been visited.

  The walk must end at a piece with `to == len(line)`, bitwise. Visits are counted, and a piece never visited is an orphan or an overlap. Stations strictly increase along a chain, so a walk cannot loop.
- **V4 Facts.** All pieces of one line must agree on:
  - `width`, `kind`, `speed_limit_kmh`, `street` and `no_entry`;
  - both sides' line markings;
  - the neighbour on each side: each `Beyond::Lane` must name a piece of the same line, with the same `same_direction`.

  So a real change is always a line boundary.
- **V5 End ownership.**
  - In a line's last piece's `next`: `Lane(q)` needs `q.from == 0`, and `Connector(c)` needs `c.from` to be this piece.
  - In a line's first piece's `previous`: `Lane(p)` needs `p.to == len(line(p))`, and `Connector(c)` needs `c.to` to be this piece.
  - Every `Connector.from` is a last piece, every `Connector.to` a first piece, and every `StopLine.lane` a last piece.
- **V6 Line references.** They must be in range. Any piece of the line is accepted.
- **V7 Routes.**
  - (a) Steps translate to lines. Two consecutive steps on one line must be chain-adjacent, in chain order. The one exception is a lap of a ring: p is the line's last piece, q its first, and `p.next` holds `Lane(q)`.
  - (b) A line entered by a link or a connector starts at its first piece. A line left by a link or a connector ends at its last piece. A sideways entry or exit may be at any piece.
  - (c) The first step owns `start_s` by `[from, to)`, and the last piece also owns `len`. The last step owns `end_s` by `(from, to]`, and the first piece also owns 0.
  - (d) A new whole-line rule: a route of one step after folding must end after it starts (`end_s > start_s`).

  Without (d), acceptance would depend on cuts. Take a one-step route with `end_s ≤ start_s` and a cut between the two points: it would be accepted uncut and refused cut.

**Then the fold, then today's `Network::check` on the fold** (RN/lib.rs:285-288):
- JOIN_M meetings (556-585);
- stop lines, and the crossing rule (649);
- signs and bays within BESIDE_M of the whole line (671-689);
- route steps follow each other (690-708);
- side reciprocity.

These geometric checks see whole lines only, never pieces.

**Acceptance does not depend on cuts.** Let S be valid. Add any interior stations 0 < s < len, with the reference rules of §2.8, to get S′.
- V1–V7 hold on S′ by construction, and fold(S′) == fold(S).
- So the whole-line checks see the same bytes and give the same verdict.
- Conversely, two stored networks with equal folds are both accepted or both refused by the whole-line checks.

### 2.5 The fold (`Stored::fold`, consumes `self`)

For each line k:
- `lanes[k]` takes the facts its pieces share (equal by V4).
- `centre = lines[k]`, moved rather than copied.
- `next` comes from the last piece, `previous` from the first.
- Every piece id in every reference becomes its line id. The piece-to-line table (P × 4 bytes) is dropped after loading.
- In `Crossing.lanes`, the first occurrence of each line is kept.
- A route path's chain-adjacent steps on one line collapse into one step. `start_s` and `end_s` are copied.
- Connectors, junctions, signal groups, plans, heads, signs, zones, bays, areas and streets are copied, with references translated.

**On the generator's output** (one piece per line, line k = lane k), `fold(Stored::from(N)) == N` byte for byte, as long as no crossing lists a lane twice. T-2310 asserts this on the district and on every fixture before anything else.

### 2.6 RoadMap at load, once

`RoadMap::from_stored(s)` runs these steps:
1. Fingerprint: FNV-1a over the stored body, the same rule as today (RN/pack.rs:36-39).
2. `s.check()`.
3. `network = s.fold()`.
4. `network.check()`.
5. Today's `RoadMap::new` body, on `network`:
   - `lane_s` and `connector_s` by `stations()` (RN/locate.rs:61-73);
   - the grid;
   - `line_at_end` (120-129);
   - `plan_of_group`.

RoadMap keeps the fold and the fingerprint, as it does today (RN/locate.rs:37-41, 140-151, 154-161), and drops the stored form. RoadMap is immutable, and nothing is rebuilt per tick.

### 2.7 What district-gen writes

District-gen keeps building today's `Network`. Every stretch it lays is one line, and that does not change:
- it cuts at marking changes;
- it cuts both directions at every cut (DG/lanes.rs:208-251, 293).

Its pack call becomes `pack(&Stored::from(network))`, and its fingerprint print follows (DG/main.rs:25-34). Route starts are already stations, since each line is one piece.

[Rule 16](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) still holds (SM:213-217): the description order is made canonical before the conversion, and `From` is deterministic.

### 2.8 Transforms as subdivisions (T-2310)

- **`densify(s, step)`.** For each line it adds boundaries at `k as f32 * step`, for k = 1, 2, … while below `len`. Connectors are untouched.
- **`cut_across(s, cuts)`.** For each line and each cut, it adds a station wherever the cut crosses the line's own segments. The formula is today's (RN/transform.rs:58; `crossing` at 390-401). What goes:
  - the minimum piece (63-69, and `MIN_PIECE_M` at 341);
  - the vertex drop (82);
  - the endpoints rebuilt by interpolation (80, 86).
- **Rules for both.**
  - The new boundary set is the existing boundaries plus the new interior stations, with exact duplicates merged and 0 and `len` excluded.
  - Pieces are rebuilt per line from the sorted set.
  - A split piece keeps its id for its first part; new parts are appended in (line, from) order.
  - End references move to the owning piece; line references keep their id.
  - Route steps expand to the chain they cover (V7); `start_s` and `end_s` are unchanged.

Every new station is a function of the line and the cut or step alone. So densify and cut commute, repeated cuts are idempotent, and any order gives the same set.

### 2.9 What sim-core, the bridge and the game read

**sim-core** reads only RoadMap and its `Network`, which is the fold. It does so through `map.network()`, about 142 reads counted by grep this session.
- `Location { on, s, offset, direction }` (RN/locate.rs:16-27) names a line or a junction path, and a station.
- Snapshots keep Locations in `RoadState` (SC/road.rs:10-17).
- The TrafficMap is built once from RoadMap.
- No sim-core type names a piece, and `Stored` cannot be reached from RoadMap.

**The bridge** reads only RoadMap:
- `lane_centre` (GB/lib.rs:692-696) now gets the fold's line;
- `side` (GB/streets.rs:48), `street_label` (91-108), `route_points` (112), `instruction` (118).

**T-2312** adds read-only drawing facts, computed in Rust from the fold:
- stations at the vertices;
- one owner per shared marking;
- one phase origin per cycle.

**The game** draws what the bridge gives. Rust decides driving and faults.

### 2.10 Station and local distance, both ways

- **Station to piece.** `piece_at(line, s, Start)` is the piece with `from ≤ s < to`, or the last piece if `s == len`. `piece_at(line, s, End)` is the piece with `from < s ≤ to`, or the first piece if `s == 0`.
- **Local distance.** ℓ = s − from, in f32.
  - It is exact when `from == 0` or `s ≤ 2·from` (Sterbenz); otherwise it rounds by at most half an ulp of ℓ.
  - The way back is s′ = from + ℓ, and s′ == s whenever ℓ was exact.
  - **Counterexample** (f32): from = 6.224050521850586, s = 49.78693771362305 gives ℓ = 43.562889099121094 and s′ = 49.78694152832031, one ulp off.

So no stored or decided quantity is a local distance: pieces store stations, routes store stations, and queries run on lines. Local distance exists only for display and tests.

## 3. Worked examples

All numbers are f32.

**The network W.**

| Item | Points | Stations | Notes |
|---|---|---|---|
| Line A | (0,0) → (800,600) | [0, 1000] | limit 50 |
| Line B | (800,600) → (800,700) | [0, 100] | limit 30: a real change, so a line boundary; `A.next = [Lane(B)]` |
| Junction path J | (800,700) → (800,703) → (804,706) | [0, 3, 8] | from B to C; a turn |
| Line C | (804,706) → (904,706) | [0, 100] | |
| Route R | [A, B, J, C] | start_s 20 on A, end_s 50 on C | |

Stored uncut, W has lines [A, B, C] and pieces a = (A, 0, 1000), b = (B, 0, 100), c = (C, 0, 100).

**3.1 A lane, cut once.**
- A cut across A at (296, 222), perpendicular to it, ±12 m, gives station **370.0** exactly.
- Pieces: a1 = (A, 0, 370), keeping id a, and a2 = (A, 370, 1000), new.
- Links: `a1.next = [a2]`, `a2.previous = [a1]`; `a2.next = [b]` is the real link, `b.previous = [a2]`.
- R's path becomes [a1, a2, b, J, c], with start_s 20 owned by a1 and end_s 50 owned by c.
- The fold gives [A, B, J, C], 20, 50: the uncut route.
- A cut through `point_at(370.25)` = (296.19998, 222.14999) lands at **370.2500305175781**. Only ownership reads that number.

**3.2 Densify at 1 m.** A gets boundaries {1, …, 999}; B and C get {1, …, 99}; J is untouched. A keeps its two vertices.

**3.3 Both orders.**
- Densify then cut: {1..999} ∪ {370} = {1..999}, since 370 coincides and is merged. Cut then densify gives the same set.
- With the 370.25003 cut, both orders give {1..999} plus 370.25003. The cut meets the line, not a densified polyline, and densify counts from the line's start, not from a piece's.
- Today the two orders differ: densify adds vertices to every segment of every piece (RN/transform.rs:16-19), and a later cut meets the densified polyline.

**3.4 Repeated cuts.** The same cut twice merges to one station. Cutting at 370 and then 370.25003 equals the reverse order.

**3.5 Endpoint ownership.**
- With the boundary at 370, a route starting at station 370 starts on a2, and one ending at 370 ends on a1.
- A route starting at A's end (1000) starts on the last piece.
- J.from is the owner of B's end; J.to is the owner of C's start (c's first part after a densify).

**3.6 Projections both ways.**
- Station 370.5 is owned by a2: ℓ = 0.5, and the way back gives 370.5 exactly (370.5 ≤ 740).
- **T-2316's tour.** The route starts 20 m along (SC/route.rs:404-413). A cut at 19.875 makes [19.875, …) the owner, with ℓ = 0.125 and the way back 20 exactly. The stored start stays 20.
- After a piece starting at 0.1, s = 1000.3 gives ℓ = 1000.2000122. That is inexact: the exact difference is 1000.1999878…. The way back still gives s in this case, but that is not guaranteed (§2.10).

**3.7 Turns, real limits, markings and neighbours.**
- **Turn.** J is its own line. The distance to the turn is `to_end` over the fold's [A, B], then J.
- **Real limit.** A limit change inside A (a1 at 50, a2 at 30) is refused (V4; R9 below). The generator writes it as the line boundary A|B.
- **Markings.** Markings work the same way: the generator already cuts at marking changes (DG/lanes.rs:208-251).
- **Neighbours.** Let A′ run beside A the same way, cut at 500. a1.left and a2.left each name a′1 or a′2 (V6). The fold gives A.left = A′ and A′.right = A, and reciprocity is checked on the fold.

**3.8 Braking** ([T-2306](http://127.0.0.1:4400/t/T-2306) case, project/tasks/T-2306.md:82).
- On the fold, len(A) = 1000 for every subdivision.
- At progress 948.918932984 (f32 948.9189453125), with v = 50/3.6 and a curve speed of 3, the remaining distance is 51.0810546875.
- The demand is **1.8000924587** m/s² (f64 from the same inputs: 1.8000919451). That is at least 1.8, so the driver brakes, the same for every subdivision.
- Today, densifying gives 1000.0054321289062 m (1,001 vertices), which matches T-2306's figure, and a demand of 1.79990054. Cutting at 370 then densifying gives 999.999786377 and 1.80009947. The two straddle 1.8.
- The critical remaining distance is 51.0836762689 m.

**3.9 A cycle with a repeated vertex.** This is the ring from D-0184 round 1 (project/reviews/decisions/D-0184/round-1.answer.json:91) and T-2312's acceptance (project/tasks/T-2312.md:69).

| Line | Points | Stations |
|---|---|---|
| L1 | (0,0), (15,−8), (15,0) | [0, 17, 25] |
| L2 | (15,0), (0,0), (15,8) | [0, 15, 32] |
| L3 | (15,8), (0,8), (0,0) | [0, 15, 23] |

The cycle runs L1 → L2 → L3 → L1 and is 80 m long. The point (0,0) is L1's start, L2's vertex at station 15, and L3's end.

- **The cut** is at x = 0.00005, from z = −1 to 1.
  - It crosses L1 at 5.6666667660465464e-05.
  - It crosses L2 twice: at 14.999950408935547 and at 15.000056266784668.
  - It does not cross L3: L3's last segment lies on x = 0, parallel to the cut, and `crossing` returns None (RN/transform.rs:394).
- **Pieces in this design.**
  - L1: [0, 5.67e-5] and [5.67e-5, 25].
  - L2: [0, 14.99995], [14.99995, 15.0000563] and [15.0000563, 32].
  - L3: one piece.

  L2's middle piece is 1.06e-4 m long and spans the repeated vertex, which stays in L2. It is valid, since there is no minimum. The fold is the uncut ring.
- **Today** that middle piece is rebuilt from (4.9591064e-05, 0) to (4.9647162e-05, 2.6478487e-05). The visit to (0,0) is dropped because 15 − 14.99995 < 1e-4 (RN/transform.rs:82). This is the reviewer's "the transform drops the middle visit to (0,0)" (round-1.answer.json:91).
- **The point (1.5, 0.8).**
  - It lies on L2 at station 16.700000762939453, with offset 1.19e-8. That is 1.7 m past the repeated vertex, and 41.7 m round the cycle from L1's start.
  - After the cut its owner is [15.0000563, 32], with ℓ = 1.6999445, exact by Sterbenz, and the way back gives 16.7000008 exactly.
  - The earlier painter plan's phase there moved from 1.7 m to 5.69991 m (round-1.answer.json:91).
  - In this design the painter reads the fold, which is the uncut ring, so the answer is the same before and after the cut, whatever origin rule T-2312 picks.
  - A cut creates no vertex, so it cannot add an occurrence of the cycle's least vertex. The cycle passes (0,0) twice (L1's start, which is L3's end, and L2's middle). Choosing exactly one origin occurrence is T-2312's rule, evaluated on lines.
- **Route laps.**
  - [L1, L2, L3, L1], stored after the cut as [L1a, L1b, L2a, L2b, L2c, L3, L1a, L1b], folds to [L1, L2, L3, L1].
  - A one-line ring R with `R.next = [R]`: the route [R, R] stays two steps. Cut, it is stored as [R1, R2, R1, R2] and folds back to [R, R], because R2 → R1 is a lap (V7a), not a chain step.

## 4. Equivalent subdivisions

**Definition.** S₁ ≡ S₂ when both pass `Stored::check`, their folds pass `Network::check`, and `pack(fold(S₁)) == pack(fold(S₂))` byte for byte.

In other words they have:
- the same lines, byte for byte;
- the same facts per line;
- the same links and references at line level;
- the same route stations and the same paths at line level.

Piece count, piece ids, piece boundaries, and which piece a line reference names do not matter.

**Accepted.** Each is equivalent to uncut W unless stated.

| # | Example |
|---|---|
| A1 | W uncut. |
| A2 | W cut at 370 (§3.1). |
| A3 | W densified at 1 m. |
| A4 | A3 with its pieces renumbered: stored lanes shuffled and references renamed. |
| A5 | A boundary exactly at a vertex (L2 at station 15); the vertex stays. |
| A6 | A 1.06e-4 m piece, or a piece one ulp long. |
| A7 | Two lines with identical points in opposite orders, neighbours of each other. Identical geometry alone is never a reason to refuse. |
| A8 | Overlapping authored lines, as in T-2315: A from x = 0 to 10, B from 4 to 20, queried at (8,0). This is a genuine tie on lines, decided the same way for every subdivision. |
| A9 | A ring lap with a cut (§3.9). |
| A10 | A sign, bay, crossing or neighbour naming a1 where another copy names a2. |

**Refused**, each by name. T-2310 tests each with a correct fingerprint.

| # | Class | Examples |
|---|---|---|
| R1 | gap | a1 = (A, 0, 370), a2 = (A, 370.5, 1000) |
| R2 | overlap | a2 = (A, 369, 1000); or two pieces with from 0; or a doubled (A, 370, 1000) |
| R3 | reversed | (A, 400, 370) |
| R4 | non-finite | from NaN; to +∞ |
| R5 | out of range | last `to` of 999.9999 or 1000.5, which is not len(A); from < 0; a line id ≥ `lines.len()` |
| R6 | not covered | no piece of C |
| R7 | orphan | a piece of A outside A's chain |
| R8 | wrong owner | J.from = b1 when B is cut into b1 and b2; a stop line naming a middle piece; a real link into a2, which is not a first piece |
| R9 | facts differ | a1 limit 50 and a2 limit 30; a1 street 0 and a2 street 1 |
| R10 | connectivity | a1.next = [b], skipping a2; a1.next = [a2, X], a branch mid-line; a2.previous ≠ [a1]; a1.left on line A′ but a2.left on line D |
| R11 | route | path [a2, …] with start_s 20; [a2, a1, b]; entering B by a link at b2; [a1, J], which skips a2; a one-step route with end_s ≤ start_s |
| R12 | second geometry | a stored lane with a non-empty centre |
| R13 | whole-line checks | JOIN_M, BESIDE_M, crossing, stop line and route-step refusals: identical for every subdivision |

**Outside the guarantee.**
- **S1.** WR:277's 60 m street, written as sixty separately authored one-metre lines joined end to end. That is another network. Written as sixty pieces of one line, it is A3.
- **S2.** An authored densified line.
  - The 1000 m diagonal with 1,001 vertices is 1000.0054321289062 m long.
  - The line (0,0)→(998,63) is 999.9865112 m as two points and 999.9987183 m with a vertex every metre (T-2306.md:81).
  - Such lines carry no equivalence guarantee (project/tasks/T-2309.md:66).

**Genuine ambiguity.** Full ties between lines are not refused: A8, identical lines going the same way, a point at a repeated vertex. They are decided on lines, so identically for every subdivision. Ties under renumbering of lines belong to:
- [T-2314](http://127.0.0.1:4400/t/T-2314): the order of the ahead list;
- T-2315: `locate`;
- [T-2320](http://127.0.0.1:4400/t/T-2320): the street label;
- T-2312: the marking owner.

## 5. Pack version, fingerprint and regeneration

- **Version.** `FORMAT_VERSION` goes from 2 to 3 (RN/pack.rs:10-12), with the comment "3: authored lines and the pieces that cover them". The body is `Stored` in postcard.
- **Fingerprint.**
  - FNV-1a 64 over the stored body, the same rule as today (36-39, 71). A change of the subdivision alone changes it (T-2310.md:66).
  - A fingerprint of the fold is rejected. World identity stays strict, so a snapshot of a cut pack never restores on the uncut one.
- **Refusals.**
  - old format (RN/pack.rs:54-58);
  - damaged data (fingerprint mismatch);
  - `Stored::check` errors, by name;
  - `Network::check` errors, by name.
- **Regeneration.**
  - The district pack is a build product in `local/`, written by `run.sh` (driving-simulator/run.sh:21-23). No committed file changes.
  - Recorded scenarios carry inputs and a world name, with no geometry or fingerprint (driving-simulator/data/scenarios/district-route-clean.toml:6-16), so they keep running.
  - Older snapshots and replays are refused twice over, and T-2310 tests each refusal separately (T-2310.md:67):
    - by the build ([rule 5](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), SM:111);
    - by the world fingerprint (SC/lib.rs:235-240, 327-340; SC/replay.rs:283-287).
- **Deterministic bytes.** The rule-16 test (DG/tests.rs:652) is extended to the stored pack bytes.
- **Size.**
  - Lines hold the points the lanes held before.
  - Each piece adds a varint line id and two f32, about 9-10 bytes.
  - Each stored lane carries an empty centre, 1 byte.

## 6. Tolerances

- **Inside equivalent subdivisions the tolerance is zero.** Every comparison is bitwise: `to_bits`, or pack bytes of the fold. Two things go:
  - the 1e-3 tolerance in `same_answers` (DG/tests.rs:575);
  - the `< 149.0` horizon filter (DG/tests.rs:635).
- **The domain is §4's definition, enforced by `Stored::check`.** That is the documented, tested domain T-2309.md:67 asks for.
- **Outside it nothing is promised.** That covers S1, S2 and renumbered lines with full ties. Tie cases stay expected failures linked to T-2314, T-2315, T-2320 and T-2312, under D-0184's interim rule.
- **If a child needs a continuous tolerance**, for example against an f64 reference, it must state the domain and test both sides of it. The bound is |s_f32 − s_exact| ≤ (n+2)·u·len, with u = 2⁻²⁴ and n vertices; that is about 0.06 m for 1,001 vertices over 1 km.
- **Discrete decisions are always exact.**

## 7. Tests per consuming query

| Consumer and query | Test | Child |
|---|---|---|
| RoadMap: `length` (RN/locate.rs:170), `point_at` (197), `locate_lane` (216), `project` (228), `locate_on` (237), `locate_along` (249) | Seeded points on the district and the measurement grid. Location (`on`, `s`, `offset`, `direction`) compared bitwise across every equivalent subdivision. Extends DG/tests.rs:516 and RN tests. | T-2311 |
| `locate`, full tie (RN/locate.rs:396-408) | The A8 fixture gives the same winner under cuts. Line renumbering is an expected failure linked to T-2315. | T-2311 |
| `run_around` (RN/locate.rs:271) | Reach sets compared as sets of lines. The branch case belongs to [T-2313](http://127.0.0.1:4400/t/T-2313). | T-2311 |
| `stop_lines_ahead` (298), `paths_ahead` (314), `ahead` (330) | Bitwise lists with their distances. T-2306's horizon: the stop line at 150 m is included. Extends RN/tests.rs:965. | T-2311 |
| Route: `RoutePlan` `advance` (SC/route.rs:113-130), `past_end` (134), `to_end` (182), `overlay` (261) | Every tick of both recorded route drives, on cut, densified and renumbered packs: same step, same instruction, same distance bits. Fixtures for T-2316 and T-2317. | T-2311 |
| Street: `lane_under` (SC/street.rs:757), `approach_lines` (770), amber, stop zone | SC/street_tests.rs:995, seeded; verdicts and ticks bitwise. | T-2311 |
| Traffic: `approach` (SC/traffic.rs:1391), `plan` (1592), `room_to_enter` (1988), `along_route` (1050), `link_length` (1043) | SC/traffic_tests.rs:859, states compared bitwise per tick. Fixtures for T-2318, T-2319, T-2321 and T-2306's braking case. | T-2311 |
| TrafficMap: entries (SC/traffic_map.rs:255-266), footprint, priority, `paths_ahead` | Built maps compared field by field. | T-2311 |
| Faults and finish ticks | driving-simulator/crates/sim-server/tests/scenarios.rs:457 on cut packs: same faults, same ticks, same trace bits. | T-2311 |
| Snapshot, replay, take-over | Same build and world: equal. Another world or build: refused. | T-2310 (safeguards), T-2311 (same-world runs) |
| Bridge: `side`, `street_label`, `route_points`, `instruction` (GB/streets.rs:48, 91, 112, 118); `lane_centre` (GB/lib.rs:692) | Bitwise over every lane, street and route on equivalent packs. The label tie under renumbering belongs to T-2320. | T-2311 |
| The 116 painted samples | Rendered `street_drawing` checks. | T-2312 |
| `Stored::check`, fold, pack and unpack | A1–A10, R1–R13; `fold(from(N)) == N`; linear operation counts. | T-2310 |

## 8. Costs

- **`Stored::check`** is O(V + P + L + R + F) in time:
  - V points: computing stations;
  - P pieces: visited once each, by the V2 pass and the V3 walk;
  - L link entries: each compared once;
  - R route steps;
  - F references.

  Memory: stations per line (kept, as `lane_s`), `first[]` with one entry per line, a P-bit visited set, and a P × u32 piece-to-line table during load. There is no sort, no nested loop over pieces or lines, and no geometry query on a piece.
- **The fold** is O(P + L + R + F), with lines moved, not copied.
- **`RoadMap::new` on the fold** costs what it costs today, on as many lanes as there are lines.
- **Per tick: nothing new.** The walk cost of [T-2236](http://127.0.0.1:4400/t/T-2236) is separate, measured on lines. A cut network no longer adds walk work.
- **T-2310's counters.**
  - It counts piece visits, link comparisons and vertex visits at 1×, 2×, 4× and 8× subdivision.
  - It does so on the district and the measurement grid (SC/traffic_tests.rs:5663, 5707; the 72 × 72 streets of docs/driving-simulator/sim-traffic/step-cost.md:48), and shows the counts grow linearly.
  - The 66,009-step route (T-2107's T-66009: `measured_grid(2)` with internal runs split into 11,000 collinear pieces) is checked in one pass and folds to the uncut route.

## 9. Each known failing case, and who carries it

"Exact" means bitwise equal for every equivalent subdivision, by the fold. "Consistent" means the cut half is exact, while a defect that does not depend on cuts stays with its task.

| Case | Source | Under this design | Carried by |
|---|---|---|---|
| Horizon: 149.999969482 vs 150.000015259 | T-2306.md:79 | Exact. The line is 150.0 as two points; the old densified line is 149.99996948. | T-2310 (fold); T-2311 (regression) |
| Projection: 1.625000119 vs 1.624999881 | T-2306.md:80 | Exact. (3,4) becomes a boundary at station 5; the offset is always 1.6250001192. | T-2310 / T-2311 |
| Lines 3.75 m wide: 1.874999762 vs 1.875 | T-2306.md:80 | Exact. L1 wins at 1.874999762 in every subdivision. | T-2311 |
| Accumulation: 14.618 mm | T-2306.md:81 | Exact. Every subdivision gives 999.9865112. | T-2311 |
| Braking: 1.79990054 vs 1.80009947 | T-2306.md:82 | Exact (§3.8). | T-2311 |
| `t_2306_distance_round_trip_at_a_cut_bend` | RN/tests.rs:821-837 | Exact. Promoted in T-2310's commit: `should_panic` removed and the seeded point re-pinned, since `seeded_points` now run on the fold. | T-2310 |
| First visit (branches of 10 m and 6 m, 12 m reach) | T-2313 | Consistent; the branch fix stays with T-2313. | T-2311 / T-2313 |
| Equal distances in index order (RN/locate.rs:369) | T-2314 | Exact under cuts; renumbering stays with T-2314. | T-2311 / T-2314 |
| Full tie in grid-cell order (RN/locate.rs:403) | T-2315 | Exact under cuts; renumbering stays with T-2315. | T-2311 / T-2315 |
| Tour cut at 19.875 m | T-2316 | Exact: `start_s` is a station. | T-2311 |
| 60 m route reversed across a cut at 25 m (`advance` searches forward, SC/route.rs:113-130) | T-2317 | Exact: the fold has no boundary there. | T-2311 |
| 300 m entry (looks over the whole first lane, SC/traffic.rs:1988-2000) | T-2318 | Consistent; the horizon fix stays with T-2318. | T-2311 / T-2318 |
| Player front 32 vs 34 m, 6.4 vs 6.8 s (corners projected onto the piece under the centre, SC/traffic.rs:1395-1404) | T-2319 | Exact. | T-2311 |
| Label −76.625 vs 76.625 (longest single lane; a tie keeps the first, GB/streets.rs:91-108, 99) | T-2320 | Exact under cuts; the renumbering tie stays with T-2320. | T-2311 / T-2320 |
| Braking event at a cut: −2.625 vs −0.83538 | T-2321 (SC/traffic.rs:1621-1622) | Exact by the fold too. T-2321's code stays correct for real changes. | T-2311 |
| Ring phase 1.7 vs 5.69991 | D-0184 round 1:91; T-2179 | Exact before and after the cut. The origin rule and the rhythm across lines belong to T-2312. | T-2312 |
| The dash rhythm restarts at each lane end | game/streets.gd:178-203, 193; WR:277; SM:197-198 | Ends made by cuts vanish in the fold. Real line ends are T-2312's. | T-2312 |
| A shared line is drawn by the lower-numbered lane | game/streets.gd:81 | Exact under cuts; a geometric owner under renumbering. | T-2312 |
| T-2107 H6.4: the place axis is mixed with an accumulated length (4709.7392578125 on (0,0)–(4698,336) densified) | plan-6.answer.json:1 | Exact. Places become station intervals on lines, so there is one coordinate. | T-2311 provides; T-2107 uses |
| H6.6: the route guard B, 4,000,000,051 vs 5,000,000,060 | plan-6:1 | Exact: the guard runs on the folded route. | T-2311; T-2107 |
| T-66009: 66,009 steps from 11,000 pieces | plan-6 context | Folds to the uncut route; checked in linear time. | T-2310 |
| H6.7: the validator's geometry (vertices 0, 60, 40, 85) | plan-6:1 | Consistent: stations are monotonic by construction, and straightness is judged on lines. | T-2107 |
| H7.1: a gap between runs (lanes 22 and 23 moved to −448.28125) | plan-7.answer.json:248 | Consistent: a place lies on one line (D-0188's continuous lanes). Real joins within JOIN_M are the description. | T-2107 |
| H7.2: the cut guarantee is not provided (a vertex inserted in lane 26) | plan-7:249 | Exact for subdivisions. An inserted authored vertex is S2. | T-2310 |
| H7.3: the crossing rectangle omits lane area | plan-7:250 | Consistent: T-2107's envelope, judged on lines. | T-2107 |
| H7.4: endpoints rebuilt by f32 interpolation | plan-7:251 | Exact: lines are never rebuilt. | T-2310 |
| H8.1: acceptance depends on the subdivision | plan-8.answer.json:1 | Exact: V1–V7 never compare a boundary with geometry. | T-2310 |
| H8.2: references after a skew cut (minimum 0.005) | plan-8:1 | Exact: neighbours are line references, with reciprocity checked on the fold. | T-2310 |
| H8.3: the envelope with an overlapping tail (lanes 20 and 22) | plan-8:1 | Consistent. | T-2107 |
| H9.1: a skew cut at the 0.5 m minimum, refused by the new naming | plan-9.answer.json:1 | Exact: there is no minimum and no geometric naming. | T-2310 |
| H9.2: the vertex rule changes an answer on an uncut lane | plan-9:1 | Exact: there is no vertex rule. | T-2310 |
| H9.3: a stored piece of 0.04999 m behind a 0.05 m station | plan-9:1 | Exact: stations are the stored truth, and nothing reads a piece's length. Round 9's minimum was part of a domain the owner replaced with T-2308 (project/work/T-2107.md:36, 39). | T-2310 |
| H6.1, H6.2, H6.3, H6.5: merge occupants, the horizon premise, the route rewrite, the junction grant | plan-6:1 | Not mapping cases. | T-2107 |
| D-0188: fixed lane-change places | project/decisions/D-0188.md:18, 26-28 | Paired station intervals on two lines, checked on lines and unchanged by cuts. | T-2107 / T-2303, on T-2311's coordinates |

## 10. Rollout

- **T-2309 (this task).** The reviewed plan, its `build` verdict in the work log, and the evidence script with its output under `project/reviews/T-2309/`. No crate changes.
- **T-2310.**
  - **Code:**
    - `RN/lines.rs`;
    - pack version 3;
    - `RoadMap::from_stored` and `RoadMap::new`;
    - the transforms rewritten;
    - district-gen's pack call.
  - **Tests:**
    - R1–R13 refused by name, with valid fingerprints;
    - A1–A10 folding to equal bytes;
    - `fold(from(N)) == N` on the district and the fixtures;
    - linear counts, and rule-16 bytes;
    - the old format refused;
    - the regenerated district loads, scenario inputs run, and the build and world safeguards hold.
  - **Promotions.** The fold makes the cut cases exact here. So T-2310 promotes, in the same commit, every expected failure that starts passing, per D-0184's interim rule. Today that is RN/tests.rs:821-837, plus any T-2306 fixture committed by then.
  - **Naming.** T-2310.md:65 says `Network::check`. Here that means `Stored::check` plus `Network::check` on the fold.
- **T-2311.**
  - **Rule-13 comparisons switched to bitwise:**
    - DG/tests.rs:516 and 567;
    - SC/traffic_tests.rs:859;
    - scenarios.rs:457;
    - SC/street_tests.rs:995;
    - RN/tests.rs:965.
  - **New evidence:**
    - the per-query tests of §7;
    - T-2306's cases as passing regressions;
    - the cut halves of the structural cases;
    - snapshot, replay and take-over in the same build and world;
    - counts showing nothing is rebuilt per tick;
    - renumbered pieces (exact) kept separate from renumbered lines (ties listed against T-2314, T-2315 and T-2320).
- **T-2312.**
  - Read-only bridge facts, computed from the fold.
  - The 116 samples under one-metre pieces, seeded cuts, densification and renumbering.
  - The ring check.
  - A geometric marking owner.

The order is T-2310, then T-2311, then T-2312.

## 11. With T-2234: the interface

[T-2234](http://127.0.0.1:4400/t/T-2234) is still todo. Its input is section 3 of driving-simulator/city-plan.md (111-143). This plan offers T-2234's spec, SPEC-sim-roads, this contract:

1. **The coordinate.** It is (LineId, station). A station is the f32 cumulative ground distance in (x, z) given by `stations()`, in vertex order. D-0188's places use the same coordinate.
2. **Profiles.** Heights, widths and borders are data of the line, keyed by station (city-plan.md:120-124, 135-136). A cut never touches them.
3. **Real changes.** A change that is not a profile ends a line: marking type, limit, street, neighbour or kind.
4. **Curves.** Curves are dense authored lines (city-plan.md:133-134), and their vertices are never moved or dropped. That section says rule 13's tests "give lines with a point every metre". After this design they give boundaries every metre, so T-2234 must test its dense curves as authored lines.
5. **Roundabouts.** They are rings of lines, which need T-2236's bound on the walk first (city-plan.md:137-143). The origin rule for a ring is T-2312's.
6. **Road reference lines.** A coordinate per road, shared by its lanes, is left to T-2234. If chosen, it sits behind RoadMap beside the lane lines, with its own validated correspondence.

The proposed record: a note on T-2234's work log linking to the reviewed plan (Q9).

## 12. Performance note

- **Load.** Checking and folding are linear (§8). Peak memory is the stored form plus a P × u32 table, since lines are moved, not copied. T-2310 measures the district, the grid at 1× to 8×, and T-66009.
- **Step.** Nothing changes. The 60 Hz step reads the same immutable RoadMap. The step-cost baseline (2,000 vehicles on 72 × 72 streets: 1.479 ms median, step-cost.md:48) should not move; T-2311 re-measures.
- **Scale.** Cost stays linear in points for city-sized packs. Dense curves cost memory as points. A cut pack runs cheaper than today, because the fold has as many lanes as there are lines.
- **Hot spots.** None are new. The locate grid is built on lines.

## 13. Security note

- **Inputs.** A pack is read from disk through `unpack`.
- **Hostile data must be refused, not panic.** FNV-1a is not a security hash, so a crafted pack can carry a matching fingerprint. The defences:
  - every index is checked before use;
  - non-finite values are refused before any arithmetic;
  - each chain walk is bounded by strictly increasing stations and the visited set;
  - there is no recursion;
  - allocations are bounded by the decoded input.
- **Exposure.** There is no personal data, no account and no authorization surface: this is a local single-player simulation. Recordings still name the world by fingerprint.

## 14. Boundaries

- **What road-network owns.**
  - `Stored`, `Piece`, `LineId` and `stations()`;
  - `Stored::check`, `Stored::fold` and the owner helpers;
  - pack version 3 and the fingerprint;
  - the transforms.

  RoadMap stays the seam named in D-0184's Boundaries (D-0184.md:38-40).
- **What it consumes and what reads it.**
  - It consumes district-gen's today's `Network`, through `Stored::from`.
  - sim-core and the bridge consume RoadMap and the folded `Network`, unchanged.
  - The game consumes the bridge.
- **What a replacement must provide.** The same seam must hold for a road reference line or a richer stored form from T-2234:
  1. a whole-line `Network` from `RoadMap::network()`, with stable line ids;
  2. stations by the fixed fold;
  3. acceptance that does not depend on cuts;
  4. fold(subdivide(S)) == fold(S), byte for byte;
  5. strict world identity, by the stored bytes.
- **Data that migrates.**
  - The pack goes from version 2 to 3. It is a build product and is regenerated.
  - Snapshots and replays are refused by build and by world.
  - Scenario inputs are unchanged.
  - Fixtures that build a `Network` are unchanged, because `RoadMap::new` converts.
  - Cut tests call the new transforms.
- **Blast radius.**
  - road-network: `lib.rs` (786 lines), `locate.rs` (574), `pack.rs` (75), `transform.rs` (401, rewritten), and the new `lines.rs` (about 350). All stay under the guide of about 1,500 lines (docs/awsmdb/modules.md:166-167).
  - district-gen: `main.rs` and its tests.
  - The cut tests in four crates.
  - Docs: WR's rule 3 and its pack section; SM's rule 13; a road-network contract in docs/driving-simulator/modules.md, which has none today.
  - Untouched: sim-core production code, godot-bridge and the game, until T-2312.

## 15. Docs plan, and where the design lives

- **T-2309 records the design** as its reviewed plan in `project/reviews/T-2309/plan-N.md`, with the answer, plus the evidence. The children link to it. This matches how the simulator keeps plans (T-2107's plans and reviews).
- **No docs page in T-2309.** Docs describe what is built, and the pack stays at version 2 until T-2310.
- **T-2310** writes `docs/driving-simulator/sim-world/lines.md`, covering the stored form, the rules and the examples.
  - WR is near its 20,000-character limit (docs/tooling/documentation-rules.md:51; it measured 19,921 at T-2107 round 9, project/work/T-2107.md:36).
  - So the link to the new page replaces words in rule 3 (WR:40) instead of adding a line.
  - Rule 3's wording "or given by more points" becomes "or given more boundaries along it".
- **T-2311** updates rule 13's tests. **T-2312** closes the painter gap (WR:277).
- **A spec was considered and not chosen.** `track specs new` also files a delivery task (docs/tooling/reference/track-documents.md:396-410; docs/tooling/tracker/registry/specs.md:60), which needs the owner's word.
- **Rule 13's "Not kept yet" list** (SM:197-198) names only the painter today. T-2308.md:68 wants the series and each gap named there. That is outside T-2309's acceptance; I recommend T-2310's first commit or T-2308's owner do it.

## 16. What T-2309 builds

- It builds no production code, no tests in the crates and no tracker filing.
- It produces the reviewed plan, the `build` verdict in its log, the f32 evidence script and its output, and a log note on T-2234 if Q9 agrees.

## 17. Risks

1. **Exact by construction can hide a bug in a consumer.** Any code that reads the fold passes the cut tests trivially, and a future reader of `Stored` would escape them. Mitigation: `Stored` cannot be reached from RoadMap, and sim-core and the bridge never import `lines.rs`. A test checks that RoadMap exposes no piece.
2. **`to == len` bitwise ties writers to the f32 fold.** Only road-network writes packs; `From` and the transforms use `stations()`; and this is documented.
3. **Many line ends are not real for one direction.** The generator cuts both directions at every cut (DG/lanes.rs:208-251). The rhythm restarts and the walks across those ends stay as today. T-2312's phase across lines covers the drawing.
4. **The meaning of densify narrows.** Inserting authored vertices is now S2, and city-plan.md:133-134 needs rewording, through T-2234.
5. **`fold(from(N)) == N` could fail on a list with repeats**, such as `Crossing.lanes`, and change answers on the uncut district. T-2310 asserts the bytes first.
6. **T-2310 and T-2311 overlap.** The fold turns the cut cases green in T-2310, so T-2311 becomes mostly evidence. The alternative needs a throwaway interim (Q2).
7. **The new one-step route rule could refuse an existing fixture.** T-2310 checks this.
8. **Ids still decide some ties.** Until T-2314, T-2315, T-2320 and T-2312 land, renumbered lines can change those answers.
9. **Unverified claims.** `fold(from(N)) == N` and the generator's list orders are assumptions until T-2310 runs them.

## 18. Questions for the plan reviewer

1. **The stored type.** I chose a separate `Stored`, with today's `Network` as the type consumers read. The alternative is one type with `Lane { line, from, to }` and no `centre`. That avoids the empty-centre convention but rewrites about 100 `.centre` reads in road-network, sim-core, district-gen, sim-server and the bridge (grep count this session). Which do you prefer?
2. **Where the fold lands.** I put it in T-2310. The alternative moves it to T-2311, with derived piece centres as an interim in T-2310.
3. **Line references.** Is accepting any piece of the line sound (A10)? Requiring the piece the transform would write cannot be checked without geometry.
4. **Densify and rule 13.** Densify becomes a subdivision and S2 is left outside. Does that keep rule 13's promise "unchanged" (T-2308.md:68)? It is the README's rule 3 (WR:40) that says "or given by more points".
5. **Route rules.** Are V7(a)–(d) right, including the new refusal of a one-step route with `end_s ≤ start_s`?
6. **Identical lines.** Should identical lines going the same way be accepted as genuine ambiguity rather than refused?
7. **Where the design lives.** Is the plan file now, with the docs page in T-2310, enough? Or should a spec be raised for the owner's word?
8. **Tolerance.** Does zero tolerance on the domain §4 defines meet "bound any continuous measurement tolerance by a documented, tested domain" (T-2309.md:67)?
9. **"With T-2234".** Is it enough to offer §11 to SPEC-sim-roads with a note on T-2234's log, given that T-2234 has no plan yet?
10. **Gaps.** Is there any consumer, or any reference kind, that could still see a piece? Or any whole-line check whose verdict could differ between equal folds?

## Files read (SHA-256, first 16 hex)

```
4afc599bf4db2be7  project/tasks/T-2309.md
b0f9dc0445f52ff3  project/tasks/T-2308.md
23a111fa4fe1abce  project/tasks/T-2310.md
ffc39058450c89f8  project/tasks/T-2311.md
14ac851c6c12f52d  project/tasks/T-2312.md
5ef0e14b9a52cd3e  project/tasks/T-2234.md
2766e767aeaa6c18  project/tasks/T-2306.md
eb19da933df6ddd5  project/tasks/T-2179.md
9186edf247dc17cc  project/tasks/T-2107.md
c28147891431abe3  project/tasks/T-2236.md
be235ee40d93a091  project/tasks/T-2280.md
63d85c87fdbfe565  project/tasks/T-2313.md
04c6975e99bd3072  project/tasks/T-2314.md
69e776ee7a335e19  project/tasks/T-2315.md
abeee6ab29e90376  project/tasks/T-2316.md
fbabb553a050abcf  project/tasks/T-2317.md
26669682aa1a8ee5  project/tasks/T-2318.md
187c7a7f01ae0981  project/tasks/T-2319.md
ba49bad28283fd2d  project/tasks/T-2320.md
5dfc37c33cf07552  project/tasks/T-2321.md
c057e80e458f7fe4  project/decisions/D-0184.md
3debccfbcee361cf  project/decisions/D-0188.md
9cbc2b22a9da8629  project/reviews/decisions/D-0184/round-1.answer.json
556ce21c0ae88ea8  project/reviews/decisions/D-0184/round-2.answer.json
90368b867c3cecb0  project/reviews/decisions/D-0184/round-3.answer.json
252ba1f72ae07ec6  project/reviews/decisions/D-0184/position-3.md
f00d24464ae2f4e1  project/reviews/T-2107/plan-6.answer.json
7d3f31f6f074894c  project/reviews/T-2107/plan-7.answer.json
c4c3e1849bff2fca  project/reviews/T-2107/plan-8.answer.json
7d634e41e56423c2  project/reviews/T-2107/plan-9.answer.json
200cd312f2048dee  project/reviews/T-2107/plan-6.md
3ae60d57e81c2d95  project/work/T-2107.md
2c6ab5879de63ef5  project/work/T-2179.md
d423c6f88957012a  docs/driving-simulator/system-model.md
8d340d15bfc1dc7e  docs/driving-simulator/modules.md
0c228968303e2676  docs/driving-simulator/sim-world/README.md
5b4b3e2f4425c50e  docs/driving-simulator/sim-traffic/step-cost.md
0ff14b074a9d2f58  docs/awsmdb/modules.md
b0a2316c57ddcb64  docs/tooling/specs-and-designs.md
993573035a6ab2ae  docs/tooling/documentation-rules.md
717efe84276d75dc  docs/tooling/reference/track-documents.md
f3428ece93a3051c  docs/tooling/tracker/registry/specs.md
42bbbcb5751171e4  driving-simulator/city-plan.md
ebfb3de7fd235d0c  driving-simulator/run.sh
616295cac8f6ee53  driving-simulator/data/scenarios/district-route-clean.toml
c92938e7ab7494b0  driving-simulator/crates/road-network/src/lib.rs
cb07876ff8351980  driving-simulator/crates/road-network/src/locate.rs
284db918bdb4f430  driving-simulator/crates/road-network/src/pack.rs
b58b53b5b10b741d  driving-simulator/crates/road-network/src/transform.rs
27a8973597c94deb  driving-simulator/crates/road-network/src/tests.rs
3d57a63ee21dd9b2  driving-simulator/crates/district-gen/src/lanes.rs
473b08e14688bc74  driving-simulator/crates/district-gen/src/tests.rs
3a1024f5cec735cd  driving-simulator/crates/district-gen/src/main.rs
ff7b276aebb2736a  driving-simulator/crates/sim-core/src/route.rs
c73a0eb6b1001d95  driving-simulator/crates/sim-core/src/traffic.rs
ebd055373e484ef9  driving-simulator/crates/sim-core/src/street.rs
06566a618ede175d  driving-simulator/crates/sim-core/src/road.rs
6d0c3ca2260b1b9e  driving-simulator/crates/sim-core/src/traffic_map.rs
f6871bf261b0033a  driving-simulator/crates/sim-core/src/traffic_tests.rs
a1a02302e9f454ab  driving-simulator/crates/sim-core/src/street_tests.rs
05ee9e4c31b0b1de  driving-simulator/crates/sim-core/src/lib.rs
8803f3c8afe3674d  driving-simulator/crates/sim-core/src/replay.rs
e7d807ffc522ac51  driving-simulator/crates/sim-server/tests/scenarios.rs
d1fb2d9a1b4923b4  driving-simulator/crates/godot-bridge/src/streets.rs
f8d0a984c5aa789b  driving-simulator/crates/godot-bridge/src/lib.rs
9637556578eb046e  driving-simulator/game/streets.gd
```
