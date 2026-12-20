# T-2107 plan 7: stage 1a, lane-change places with no change in how anyone drives

This is the plan for [T-2107](http://127.0.0.1:4400/t/T-2107), written 2026-12-13 by Claude Opus 5.5 at max. It works under [D-0188](http://127.0.0.1:4400/decisions#D-0188) and answers the plan-6 review (`project/reviews/T-2107/plan-6.answer.json`, verdict revise).

- **Tree fingerprint:** `96495454a5e2e999` at 05:02Z.
- **How it was written:** read only, no edits, no builds, no advisor.

## What changed from plan 6

- **Stage 1 is split inside T-2107, as the coordinator asked.** No new task is filed.
  - **Stage 1a, this plan:** the places only, with no change in how anyone drives:
    - the place in road-network, in the road's own coordinates;
    - its validator, built to the reviewer's requirements;
    - the generator laying the one pilot place;
    - the TrafficMap index, built once;
    - the pack;
    - the 38 drives run again.
  - **Stage 1b, next, not planned here:** the movement, admission, route rewrite and restore. Round 6's movement findings become its tests (section 9).
- **Dropped from this stage:** everything that changes a driver:
  - routes, the change record, the u32 cursor and the route guard;
  - snapshot v12, the data's `change_signal_s` and the give-way extension;
  - the grid places, the cost measurement and the long runs.
- **The reviewer's high finding 7 is answered in full.** The validator (2.2) requires:
  - a finite, nonzero frame;
  - immediate reciprocal neighbours, paired piece by piece (not `beside`);
  - intervals strictly ordered and gap-free along the axis, with no reversal (the 0, 60, 40, 85 case refused);
  - an unambiguous chain with no branch inside a run;
  - the correct direction;
  - a two-lane, one-limit domain;
  - full crossing clearance: a crossing that enters a lane's band is refused even if it misses the centre line.
- **Also taken from the review:**
  - The nine `Network` literals need no edit: all use `..Network::default()` (verified 8).
  - The order test gets two distinct place descriptions (verified 13).
  - The fresh-capture comparator is used for the drives (verified 40).
  - The provenance header of `district.toml` is updated.
  - The public generator description is in the API inventory.
  - Code and test links are kept separate.
  - The build verdict is recorded as stage 1a's only.
  - The handoff stays a progress entry, with the full acceptance open.
- **[T-2321](http://127.0.0.1:4400/t/T-2321) is not a code prerequisite**, because 1a changes no braking. It constrains only the measurement window (section 0).

## 0. Level, roles, order and window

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

## 1. Scope

**Still needed.** No place type exists today. D-0188's first stage needs one before any movement. Stage 1a builds the structure and leaves behaviour untouched: no driver reads a place.

**In this stage:**

- road-network: `ChangePlace`, its validator, its rewrite under cuts, pack v3;
- district-gen: the description, its canonical order and placing; the pilot entry and provenance in `data/worlds/district.toml`;
- sim-core: the TrafficMap index;
- tests, mutants, the drives run again, pages.

**Not in this stage:** see section 9.

## 2. Design

### 2.1 The place (a new road-network module, `place.rs`)

```rust
pub struct ChangePlace {
    /// Two points on the line between the two lanes, in their direction of travel: the place's own frame.
    pub stretch: [Point; 2],
    /// The left and the right run: the pieces of one lane each, joined end to end, in travel order,
    /// whole from one junction to the next.
    pub runs: [Vec<LaneId>; 2],
}
```

**The frame.** Take a = stretch[0] and b = stretch[1], in f64.

- u = (b − a)/|b − a|, and n is u turned to the left of travel, by the convention `Side` uses.
- along(q) = (q − a)·u and offset(q) = (q − a)·n.
- P = [0, |b − a|].
- `ChangePlace::along` is the one function every reader uses.

**The network.** `Network` (lib.rs:262) gains `pub places: Vec<ChangePlace>` after `routes`. `lib.rs` gets three small edits:

- the field;
- `pub mod place;` with the re-export;
- a third call in `check` (lib.rs:284-287), `place::check(self)`, after `check_values` (which also range-checks the place's lane ids) and `check_owners`.

### 2.2 The validator

Every refusal names the place and the condition. All arithmetic is in f64 from the f32 points. `JOIN_M` is 0.05 m (lib.rs:725).

1. **Frame.** All four coordinates are finite, and |b − a| > `JOIN_M`.
2. **Ownership.** Both runs are non-empty, and no lane piece is in two places, across all places.
3. **Chain.**
   - Inside a run, piece k's `next` is exactly `[Lane(k+1)]`, and piece k+1's `previous` is exactly `[Lane(k)]`. So no branch arises inside a run.
   - The first piece's `previous` is non-empty and all junction paths. The last piece's `next` is non-empty and all junction paths.
   - Both runs are entered from one junction and lead into one junction.
4. **Order along the axis.**
   - Inside every piece, `along` strictly increases from point to point.
   - Each piece's first `along` is within `JOIN_M` of the previous piece's last.
   - The run's first `along` is ≤ `JOIN_M`, and its last is ≥ |b − a| − `JOIN_M`, so the run covers P.
   - This refuses a reversal (centre points at 0, 60, 40, 85 lying exactly on their offset line), a run listed out of order, and a run going against the frame.
5. **Straight and parallel.** Every point of the left run lies at offset +w_left/2 within `JOIN_M`. Every point of the right run lies at −w_right/2 within `JOIN_M`.
6. **Immediate reciprocal neighbours, paired.**
   - The runs have equal piece counts.
   - The k-th pieces' intervals along the axis agree within `JOIN_M`.
   - The left piece's `right.beyond` is `Lane{right piece, same_direction: true}`, and the right piece's `left.beyond` is `Lane{left piece, same_direction: true}`.
   - `beside` (lib.rs:697) is not used, because it walks across lanes.
7. **Lines.** Both facing sides have `Line::Broken` on every piece overlapping P.
8. **Domain.**
   - The left run's `left.beyond` and the right run's `right.beyond` are not a same-direction lane: exactly two lanes go that way.
   - Within each run, every piece has the same `width`, `kind`, `speed_limit_kmh` (bit for bit) and `street`.
9. **Crossings.** No crossing's area meets either run's band.
   - A run's band is the rectangle from its first to its last `along`, at its offset ± half its width.
   - "Meets" means a polygon vertex inside the rectangle, a rectangle corner inside the polygon (`locate::inside`), or two edges crossing.
   - So a crossing that enters a band without reaching the centre line is refused. `crosses` (lib.rs:742) tests only the centre line and is not used here.

**Restore and every load are covered.** A map is built only from a checked network, whenever a pack is read and on restore (sim-core lib.rs:184). So the validator holds for loaded and restored configurations alike.

### 2.3 Transforms

- **`cut_across_with`** (transform.rs:46) rewrites each run as the pieces of each of its original lanes, in order, using the `pieces` lists it already builds. `stretch` is copied unchanged.
- **The pairing holds under cuts.** cut_across's contract is that lanes beside each other are cut at the same places (transform.rs:36-40). `seeded_cuts` lines run 12 m each side, square to a lane, across the whole road (transform.rs:241). And `check_owners` already requires the beside references to name each other back. So the k-th pairing holds for every cut the contract allows.
- **`densify`** keeps places unchanged with no code change. It clones the network and adds points but no pieces.

### 2.4 The pack

`pack::FORMAT_VERSION` goes 2 → 3 (pack.rs:12).

- Every network's bytes change: an empty list adds a byte. So every fingerprint changes, the district's and the training ground's.
- No code pins a fingerprint (grep this session).
- Packs are generated (`run.sh`, the drives script), and none are committed.
- Old local recordings are refused on the new pack by design (rule 5).
- Snapshot, replay and traffic-data formats do not change.

### 2.5 The generator

**The description.** `Description` (district-gen lib.rs:24-45) gains `#[serde(default)] pub change_place: Vec<ChangePlaceSpec>`:

```rust
#[serde(deny_unknown_fields)]
pub struct ChangePlaceSpec { pub street: String, pub between: [String; 2], pub forward: bool }
```

`canonical` (lib.rs:205) sorts the entries by street, the sorted pair and direction. It refuses two entries with the same street, pair and direction, so rule 16 holds.

**The new module `places.rs`** (about 90 lines) is called from `generate` (lib.rs:189-198) after `extras::furnish`. For each entry it:

- finds the street;
- finds the two junctions on it whose arms are the named streets, and refuses unless no junction lies between them;
- takes `layout.stretches` (lanes.rs:56) for that street and direction between the two boxes, in travel order, and refuses unless every stretch has exactly two lanes;
- makes the runs from those lanes' pieces, ordered so that the left run's right side names the other (this does not depend on the driving side);
- sets `stretch` to the two ends of the line between the lanes, at the boxes' edges.

Geometric refusals then come from `Network::check` through `RoadMap::new` (lib.rs:196), with the place named.

**The pilot.** `data/worlds/district.toml` gains:

```toml
[[change_place]]
street = "Main road"
between = ["Cross street", "Mill lane"]
forward = true            # Main road runs from (0,-150) to (0,-600): northbound
```

Verified this session and by the reviewer's decoded pack (verified 11):

- **The stretch:** [(3.25, −408.25), (3.25, −493.375)], 85.125 m.
- **The left run:** the inner northbound lane at x = 1.625, decoded ids 20 → 22.
- **The right run:** the outer lane at x = 4.875, ids 21 → 23.
- **The pieces:** both runs are split at 40 m, z = −448.25, by Cross's southbound left-turn approach (lanes.rs:213-232).
- **The line between them** is broken throughout.
- **Neighbours:** the left run's left side is the opposite direction and the right run's right side is the kerb.
- **Crossings:** none on the segment.

Its provenance header (district.toml:22-28) adds the lane-change place to its D list, dated 2026-12-13 (T-2107).

### 2.6 The TrafficMap index (`traffic_map.rs`)

A pure function `index_places(network) -> PlaceIndex` is called once in `TrafficMap::new` (traffic_map.rs:241) and kept as a crate-visible field. It holds:

- per lane id, `Option<(place: u32, side: u8, x0: f64)>`, where x0 is `along` of the piece's first point;
- per place and side, the run's first and last `along`.

It is bounds-checked:

- Lookups go through `place_at(lane)` with `get`, so an id out of range gives `None`, never a panic.
- `index_places` refuses, naming the place, a place count beyond u32 or a run lane out of range. That is defensive, since the network check runs first.

It uses only the road network, which the `traffic_map_alone.rs` contract allows. No production code reads it in 1a. It carries `#[allow(dead_code)]` with a comment naming stage 1b, and tests read it.

## 3. Tests

**road-network, in the new `place_tests.rs`** beside `place.rs` (`#[cfg(test)] #[path] mod tests;`). T-2307's `tests.rs` is left alone.

- **The fixture:** one small hand-built network. Two straight lanes go the same way, with a junction and a path at each end, plus a third lane and a crossing for the refusal cases. Each refusal mutates a copy.
- **One test per condition of 2.2:**
  - NaN frame, zero-length frame;
  - a shared piece;
  - an interior branch, an entry run, different end junctions;
  - the 0, 60, 40, 85 reversal, a run listed out of order, a gap between pieces, P not covered, the frame reversed;
  - a lateral offset beyond `JOIN_M`;
  - unequal piece counts, a non-adjacent pair on three lanes;
  - a solid line;
  - a third same-direction lane outside the pair;
  - a mixed limit, width or kind;
  - a crossing that enters the outer half of a band but misses its centre line;
  - a crossing over the centre line;
  - a lane id out of range.
- **Positive cases:**
  - the valid place passes;
  - its seeded `cut_across` copies pass, with the runs rewritten in order and `stretch` identical;
  - its densified copy passes unchanged.

**district-gen, in `tests.rs`:**

- **The district holds exactly one place.** It is checked by geometry against 2.5's figures, not by ids: stretch, x positions, split at z = −448.25, 85.125 m. The inner lane is the left run.
- **The generator's refusals:** an unknown street or name, two names that do not bound one segment, a direction with one lane, a duplicate entry.
- **The order test** (tests.rs:652): its 12 seeded shuffles now carry two distinct `change_place` entries, both directions of a two-lane test street's middle segment. The packs must be identical byte for byte.
- **Cuts:** the district, cut by `seeded_cuts` and densified, still passes its check, and its place covers the same geometry.

**sim-core, in a new `traffic_map_tests.rs`:**

- **Where it lives.** It is declared in `lib.rs` (`#[cfg(test)] #[path] mod traffic_map_tests;`), not inside `traffic_map.rs`. That file is compiled alone with `district_gen` hidden (`tests/traffic_map_alone.rs`).
- **The district's index:**
  - the place's four pieces map to (0, side, 0.0) and (0, side, 40.0);
  - every other lane gives `None`, as does an id out of range;
  - in the cut and densified districts, the first and last `along` and each original first piece's x0 are bit-identical, and x0 strictly increases along each run.
- **A hand-built diagonal two-lane network:** under seeded cuts, the last `along` is bit-identical to the uncut one. That holds only by projection, not by summed piece lengths.

**Existing tests that now carry a place:**

- rule 13's three tests (district-gen `the_networks_answers_do_not_depend_on_how_its_lines_are_cut`, sim-core `the_traffic_does_not_depend_on_how_the_lanes_are_cut`, sim-server `every_district_drive_is_judged_the_same_however_the_lines_are_cut`);
- rule 16's order test.

They must pass unchanged in what they assert.

## 4. Mutants (13)

Each mutant must build, fail its named assertion, and be restored with the source hash checked.

| # | Mutant | Fails |
|---:|---|---|
| 1 | M-order: `along` need not increase | the reversal test |
| 2 | M-gap: no gap-free check | the gap test |
| 3 | M-list: pieces sorted, so any list order passes | the out-of-order test |
| 4 | M-immediate: `beside` instead of the paired neighbour | the three-lane non-adjacent test |
| 5 | M-centre: `crosses` on the centre line instead of the band | the band test |
| 6 | M-frame: no frame check | the zero-length and NaN tests |
| 7 | M-branch: no interior-chain check | the branch test |
| 8 | M-domain: no two-lane check | the third-lane test |
| 9 | M-uniform: no limit check | the mixed-limit test |
| 10 | M-shared: no shared-piece check | the shared test |
| 11 | M-cut-runs: `cut_across` leaves runs alone | the cut-place test and rule 13's three tests |
| 12 | M-canonical: places kept in description order | the order test |
| 13 | M-x0: x0 from summed piece lengths | the diagonal index test |

## 5. Runs and evidence

**Where.** Evidence goes to `.git/claude-handover-2026-12-06/sim-extra/T-2107/build-1a/`. The builder copies T-2250's `fp.sh`, `runc.sh`, `drives.sh`, `compare-drives.py`, `mutant.py`, `quiet.sh`, `game.sh` and `pagesize.ts` there and changes every hard-coded path. Before the first run, `grep -l T-2250` over the copies must be empty.

**How.** Everything runs inside `nix develop` from the repository root. Exit codes go to files, never through pipes.

**The runs:**

- **R0, after the window of section 0 opens:** the quiet check, then F0: the fingerprint and full input manifest, a fresh capture of all 38 drives (`baseline.py capture`), the district pack and the copies of the files.
- **R1, the hermetic suites:** `cargo test --manifest-path driving-simulator/Cargo.toml -p road-network -p district-gen -p sim-core -p sim-server --no-fail-fast`, plus clippy for those crates. The simulator's push gate has no steps yet (reviewer, verified 41).
- **R2, the drives:**
  - capture FA afresh and compare with `compare-drives.py F0 FA`;
  - expected: identical paths and faults, the only differences the pack fingerprint and any state hashes that include it;
  - every difference is explained by its first divergent tick;
  - no scenario expectation changes.
- **R3, the game:** one game check that loads the district, since the pack version changed (`game.sh`).
- **R4:** the 13 mutants.
- **R5, the pages:** `pageSize`, docs lint, sentences of at most 35 words. `track check` is for the sim-extra session.
- **R6:** the closing fingerprint and hashes.

There are no long runs and no measurement: no driver reads a place, so traffic is unchanged by construction. R2 and rule 13's tests confirm it.

## 6. Pages

The page budget is 20,000 (docshape.ts:39), measured by `pageSize` this session.

| Page | Now | Change | Expected |
|---|---:|---|---:|
| sim-world/README.md | 19,788 | Behaviour item 14 under "What a network must be" (~150 characters: a lane-change place is refused unless it pairs two straight lanes beside each other going one way, broken between and clear of crossings); "lane-change places" in the holds list at :121-123 (~22); pack version 2 → 3 at :189 (0) | ≈ 19,960 |
| sim-world/generator.md | 7,251 | A new "Lane-change places" section: the entry, the pilot, the generator's refusals, what `Network::check` requires (2.2), what a cut does | ~9,000 |
| modules.md | 11,823 | The `sim-core/traffic_map` contract: Owns gains the places' index; Exposes (to the crate) gains `index_places` and `place_at` | ~12,050 |
| sim-traffic pages | | No change: behaviour is unchanged, and the gap "No lane changes" (README:276) stays true | |
| system-model.md (19,930) | | No edit: rule 13's and rule 16's tests carry the place | |

If sim-world/README.md would pass 20,000, the builder stops and reports. No fact is cut.

## 7. Sizes and modules

Production lines were counted this session, excluding test modules, as the size rule counts them:

| File | Now | After |
|---|---:|---:|
| road-network `lib.rs` | 757 | ~772 |
| road-network `place.rs` (new) | — | ~170 |
| road-network `transform.rs` | 401 | ~415 |
| district-gen `lib.rs` | 271 | ~295 |
| district-gen `places.rs` (new) | — | ~90 |
| district-gen `extras.rs` | 747 | untouched |
| sim-core `traffic_map.rs` | 507 | ~555 |

- road-network `lib.rs` is already at 750 or more after T-2307, so the next measurement lists it in the table. It stays under the 1,500 guide.
- **No file nears the 1,500 guide or the 2,500 trigger, so no split plan or exception is needed.**
- The two new files are single-file modules with their tests beside them, which modules.md's exception allows (:186-188).
- The builder measures with `tools/module-graph.py` at handoff, for the sim-extra session's `project/module-sizes.yaml`. That table is tool-written.

**The public API gains:**

- `road_network::ChangePlace` and `ChangePlace::along`;
- `Network::places`;
- `pack::FORMAT_VERSION = 3`;
- `district_gen::Description::change_place` and `ChangePlaceSpec`.

**To the crate only:** `index_places` and `place_at`.

## 8. Performance, authorization and boundaries

**Performance.**

- The validator costs the place runs' points, plus places × crossings (bounding-box rejection first; 1 × 2 in the district). An index or grid replaces the pair scan at the widening, as D-0184 asks.
- The index costs one pass over lanes and run pieces at load.
- Nothing runs per tick.

**Authorization.** Nothing changes. This is offline geometry with no client surface and no personal data.

**Boundaries** ([D-0098](http://127.0.0.1:4400/decisions#D-0098)).

- **Ownership:**
  - road-network owns the place and its geometric check (`place.rs`);
  - district-gen owns the description and placing (`places.rs`);
  - `traffic_map` owns the index.
- **The seam:** another generator supplies `Network::places` and passes the same check. Stage 1b's movement reads the index.
- **What migrates:** every pack regenerates at v3. No snapshot, replay or traffic data migrates.
- **Blast radius:** road-network, district-gen, `traffic_map`, the district's world file, every network fingerprint, the world and generator pages, the module page.

## 9. Stage 1b: next, not planned here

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

## 10. Risks

- **A cut that breaks cut_across's contract** (not across both lanes) refuses the place. This is the contract's condition, not a rule 13 difference. The seeded cuts keep it.
- **Two lanes' cut filtering could differ at the 0.5 m minimum** only within f32 rounding of the threshold. Rule 13's tests would show it.
- **T-2307's changes to `lib.rs` sit in the same file.** Taking a copy before editing keeps each task's diff separable.
- **The index has no reader until 1b.** It is kept because the coordinator asked for it; the plan reviewer may move it to 1b.

## 11. Handoff draft and acceptance

T-2107 stays `in-progress` with all four boxes open. Stage 1a ends with a progress entry. The draft, for `track log T-2107 --kind progress --as claude`:

> **What:** stage 1a of D-0188: a lane-change place in the road network, with a validator for its frame, chain, order along the axis, paired immediate neighbours, broken line, two-lane one-limit domain and crossing bands; its rewrite under cuts; pack v3; the generator's description, canonical order and the pilot place (Main road northbound, Cross street to Mill lane) with its provenance; the traffic map's index, built once. No driver reads a place.
>
> **How verified:** [R1 to R6 from the evidence folder: suites, 13 of 13 mutants, the 38 drives compared with each difference explained, the game check, page sizes].
>
> **What was skipped:** stage 1b (the movement and everything in section 9); the build review by Claude (when the owner asks).

**Links for the sim-extra session:**

- **Code:**
  - road-network `src/lib.rs`, `src/place.rs`, `src/transform.rs`, `src/pack.rs`;
  - district-gen `src/lib.rs`, `src/places.rs`;
  - sim-core `src/traffic_map.rs`, `src/lib.rs` (one declaration line);
  - `data/worlds/district.toml`.
- **Tests:** road-network `src/place_tests.rs`; district-gen `src/tests.rs`; sim-core `src/traffic_map_tests.rs`.
- **Pages to touch:** sim-world/README.md, sim-world/generator.md, modules.md.

**Questions for the plan reviewer:**

1. Is P = the whole segment, broken throughout, acceptable for 1a, leaving sub-interval places to the widening?
2. Is k-th-piece pairing under cut_across's contract acceptable?
3. Should the index stay in 1a, as the coordinator asked, or move to 1b?

## 12. Hashes (first 16 hex of SHA-256, at 05:02Z)

**Tree fingerprint:** `96495454a5e2e999`, the same as at 04:34Z.

| Hash | File |
|---|---|
| e5bbf93fa799f993 | road-network `lib.rs` (759 lines; T-2307's version) |
| b58b53b5b10b741d | `transform.rs` |
| 284db918bdb4f430 | `pack.rs` |
| 21b924c48b78e2d0 | road-network `tests.rs` |
| 1799a9fe48018329 | district-gen `lib.rs` |
| 3d57a63ee21dd9b2 | `lanes.rs` |
| 473b08e14688bc74 | district-gen `tests.rs` |
| 0cd281d787479010 | `traffic_map.rs` |
| 9acdea7c0f9824ff | sim-core `lib.rs` |
| efb62af4562dd571 | `traffic.rs` (not touched; T-2321's) |
| 08add5d6c9eb6553 | `traffic_tests.rs` (not touched; T-2321's) |
| 920b73d3be74123b | `tests/traffic_map_alone.rs` |
| b2143cf3cb958361 | `data/worlds/district.toml` |
| a3f86a18d713b11c | sim-world/README.md |
| 8c6a6e70b3179ac0 | generator.md |
| 8d340d15bfc1dc7e | modules.md |
| d423c6f88957012a | system-model.md |
| 200cd312f2048dee | plan-6.md |
| f00d24464ae2f4e1 | plan-6.answer.json |
| 3debccfbcee361cf | D-0188.md |
| dc62bb71c92031f8 | T-2107.md |
| d45133b703adc734 | T-2151 `baseline.py` |
| 987e1b72c44d3756 | T-2250 `compare-drives.py` |
| 45d360bf3a92faf1 | `docshape.ts` |

**Cited lines, re-pinned at 05:02Z:**

- road-network `lib.rs`: `Lane` :74-91, `Network` :261-277, `check` :284-287, `check_values` :289, `check_owners` :518, `beside` :697, `JOIN_M` :725, `crosses` :742;
- `pack.rs`: `FORMAT_VERSION` :12;
- district-gen `lib.rs`: `Description` :24-45, `generate` :189-198, `canonical` :205;
- `lanes.rs`: `Stretch` :56;
- `traffic_map.rs`: `TrafficMap::new` :241;
- sim-core `lib.rs`: modules :22-24, restore :184;
- `data/scenarios`: 38 files.
