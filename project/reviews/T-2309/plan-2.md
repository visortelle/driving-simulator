# T-2309 plan 2

## What changed from plan 1

I retain the separate stored representation and the load-time fold proposed in `project/reviews/T-2309/plan-1.md:53–105,167–194`. The fold lands with the versioned pack. This revision answers all nine disagreements in `project/reviews/T-2309/plan-1.answer.json:265–274` and incorporates the missing work and risks at lines 276–292.

| # | Change |
|---|---|
| 1 | Structural counterexamples have independent physical answers and must pass before their respective children close. |
| 2 | Both kinds of original line require finite, strictly increasing stations. The unsupported general rounding bound is withdrawn. |
| 3 | Junction paths support cuts and added samples. Both orders are worked through below. |
| 4 | Private stored records, complete validation before folding, explicit route visits and sideways transitions, checked endpoint ownership. |
| 5 | Checked loading transfers its station arrays into `RoadMap`. Route drawing and painting borrow them. |
| 6 | Preserve the original seeded bend query and every historical numerical fixture. No resampling. |
| 7 | Separate mapping, transform, network-check, grid and tick costs. Bound allocations before attempting them. |
| 8 | The district pilot uses four original lines over two 85.125 m runs, including their real join at 40 m. |
| 9 | Correct the braking predicates, arithmetic precision, ring minimum and intersection calculations. |

The cutter has also changed since round 1. [T-2328] is done. Its grouped cuts and neighbour correspondence remain requirements.

## 1. Still needed

**Still needed, with part of the test infrastructure delivered.** [T-2309] is in progress, size `m`, with its technical documentation pending and no linked spec (`project/tasks/T-2309.md:6–30,60–67`). Its work log records `revise`, no build verdict (`project/work/T-2309.md:5–12`).

In the following references, `D` means `driving-simulator/`, `RN`, `DG`, `SC` and `GB` mean the `src/` directories of its `road-network`, `district-gen`, `sim-core` and `godot-bridge` crates. `SS` means `D/crates/sim-server/` and `G` means `D/game/`.

- `RN/lib.rs:49–90,112–121,252–279` still gives every lane and connector its own centre without provenance.
- `RN/transform.rs:35–118,155–201` constructs temporary correspondences, materializes independent lane geometry, rewrites route steps and subtracts local starts. `:9–33` densifies lanes and connectors independently.
- **The former near-vertex deletion rule is gone.** `:204–241,243–359,513–527` now retains the intersection, keeps strictly interior vertices, measures materialized lengths, groups beside lanes, orders intersections by visit and accepts cuts for the whole group. `:96–108` pairs pieces by corresponding index, reversed across opposing lanes. This fixes the reported reciprocity failure, without supplying persistent original stations (`project/tasks/T-2328.md:75–83`).
- `RN/locate.rs:58–74,267–369,373–408` still measures the resulting individual lines, finalizes reach at first visit and retains index-dependent ties. `SC/traffic.rs:1988–2019` still considers an occupant anywhere on the first entry lane.
- `G/streets.gd:62–84,178–203` still chooses the lower lane number and restarts the marking rhythm.

[D-0184], `project/decisions/D-0184.md:30,38–40`, requires the common coordinate and eventual exact agreement. [T-2308] requires the four children to close the outstanding gaps (`project/tasks/T-2308.md:65–68`).

**Read-only baseline, 2026-12-13.** I ran the existing binaries for 23 road-network tests, 25 district-generator tests and 16 selected simulation tests. All passed, including the existing expected panic. All 38 recorded drives passed `--check`, covering 86,725 tick rows. I independently decoded the local district pack, checked its FNV-1a fingerprint `c8d40bfd0edbb880`, format 2, 47 lanes and 62 connectors. These are baseline observations. I made no edits, builds or network calls and ran no Godot checks.

## 2. Exactly what this task builds

[T-2309] is the **design child**. Its build lands the following after a separate review gives `build`.

1. The reviewed design, answer and work-log verdict. The reviewer archives this plan using `project-tracker/bin/plan-review` (`:2–8,50–68`). Record the actual verdict before the first implementation edit, as `AGENTS.md:110–116` requires.
2. A repository-relative, standard-library evidence program and its captured results under `project/reviews/T-2309/`, proposed names `mapping_evidence.py` and `mapping_evidence.txt`. The program contains executable reference records for lines, intervals, samples and route visits, fixed arithmetic, the examples below, malformed variants and operation counts. It has no production imports or private scratch paths.
3. The technical contract and rule 13 gap update in section 10. Cross-link the accepted contract in [T-2234] and [T-2107]'s work logs. Record which sections their plans consume.

No Rust types, pack bytes, game scripts, movement state or production test changes land in this child. The Rust types below specify the next child's implementation. No separate spec is needed here.

Each subsequent child gets its own reviewed plan and logged `build` verdict. Claude reviews the resulting build under the session's agreed division of work. No commits or pushes.

## 3. Coordinate and stored representation

### 3.1 Original lines

One authored lane or connector is one oriented original line. Its identity is the existing tagged `Link`. A station `s` is distance along that line in metres, beginning at positive zero.

An original retains **every authored vertex in order**, including repeated nonconsecutive vertices. A genuine change of limit, marking, neighbour, road kind, street or connectivity stays a line boundary. An artificial interval can never manufacture such a change.

`RN/lines.rs` becomes the single new mapping module in [T-2310], within the single-file exception in the [module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at lines 211–220.

The contract is:

| Type | Meaning |
|---|---|
| `PieceId(u32)` | Stored lane-piece identity, distinct from an original `LaneId`. |
| `Span { owner, from, to }` | Original lane and increasing `f32` station endpoints. |
| `PathSpan { from, to }` | Same interval convention, nested under an original connector. |
| `Samples` | Ordered additional stations per original line, with no change to authored vertices. |
| `Stored` | Private wire records, exposed through checked constructors and read-only views. |
| `Checked` | Folded `Network`, validated `lane_s` and `connector_s`, stored-world fingerprint. |
| `Owner::Start`, `Owner::End` | The two endpoint ownership conventions. |

`Stored` holds the lane centre arrays once, a span array and exactly one corresponding lane record per span. A lane record contains the existing lane facts excluding `centre`, with typed piece references in its sides and links. There is no public `Network` containing empty centres.

Connectors keep their single authored centre, junction, turn, width and control. Their lane endpoints reference pieces. Each has an ordered interval list and additional samples. A connector retains exactly one logical identity through every subdivision.

The remaining network records preserve today's meaning. End-specific references name the appropriate endpoint piece. Line-wide references can name any piece of their owner, subject to normalization and validation.

### 3.2 Exactly one calculation of stations

Use `RN/locate.rs:61–73,554–557` as the arithmetic definition. In vertex order, with an `f32` rounding at each arithmetic operation:

```text
s[0] = +0
dx = x[i+1] - x[i]
dz = z[i+1] - z[i]
d = sqrt(dx*dx + dz*dz)
s[i+1] = s[i] + d
```

No reassociation, fused multiply-add, piece-length summation or alternative cutter accumulation.

For each original lane and connector require at least two finite points, finite differences, squares, sum, distance and cumulative stations, and `s[i+1] > s[i]`. Name the line and failing segment on refusal. Reject non-finite intermediate arithmetic in derived geometry checks as well.

Three independent refusal fixtures:

- `(0,0),(1024,0),(1024,0.00005),(1024,1)` gives stations `0,1024,1024,1025`.
- A first horizontal segment of `1e−23` followed by a normal segment produces zero distance.
- Opposite extreme finite coordinates overflow their difference or squared distance.

These tests run without any artificial cut, on lanes and connectors, through direct construction and correctly fingerprinted packs. Today's finite-point test at `RN/lib.rs:299–304,361–369` is insufficient.

The checked constructor computes these arrays once. The validator and fold consume the arrays, then move them with the network into `RoadMap`. The constructor in `RN/locate.rs:58–151` builds its remaining indexes from that result. Expose `vertex_stations(Link) -> &[f32]` alongside `length`, `point_at`, `project` and `locate_on`.

`RoadMap::new(Network)` uses the identity subdivision through the same preparation path. `Network::check` performs the same original-line checks when called independently. A load never calls a checking function that discards its station arrays and then measures again.

### 3.3 Ownership and conversion

For an interval `[a,b]` on a line of length `L`:

- A start or current forward position uses `[a,b)`, with `L` belonging to the last piece.
- An end uses `(a,b]`, with zero belonging to the first piece.
- A station exactly on a cut therefore names the following piece for a start and the preceding piece for an end.
- Local distance is `s−a`. Its inverse is `a+local`, with endpoint values returned directly at either end. Require finite in-range input, with no tolerance or silent clamping of stored values.

The authoritative value stays `s`. Local distances are views. For example, `a=6.224050521850586`, `s=49.78693771362305` gives local `43.562889099121094` and reconstructed `49.78694152832031` in `f32`. No driving, routing, horizon or marking decision uses this round trip.

At an authored vertex retain the existing bend and joined-end geometry rules (`RN/locate.rs:410–513`). Two occurrences of the same coordinate can have different stations.

### 3.4 Validation before discarding any record

`Stored` can be decoded into private unchecked records. Only successful validation permits lookup or consumption by the fold.

1. **Shape and references.** Check all counts and conversions to the corresponding ID widths, the span/record count equality, connector interval and sample table sizes, and every index before any dereference. Include both directions of links, side references, endpoints, routes and every nested record. Reject a second stored centre for a piece.
2. **Coverage.** Find exactly one first piece for each original lane. Walk its internal successor chain once. Require finite `0 ≤ from < to ≤ L`, exact adjacency, inverse predecessor, the same owner, exactly one internal edge in each required direction and every piece visited once. Last `to` equals `L`. Reject omissions, orphans, unexpected cycles, branches, repeated visits, reverse order, gaps and overlaps. A genuine last-to-first road link is an external edge. Connector spans must meet the same coverage rule in supplied order.
3. **Facts.** Compare width, kind, optional limit, street, no-entry and both complete normalized `Side` values throughout each chain. These include the line marking, `Kerb` versus `Median`, or the neighbouring original lane and `same_direction`. Across lanes, enforce reciprocal neighbours as at `RN/lib.rs:333–359`. The two facing markings may differ. Unequal piece counts are valid when original neighbours agree.
4. **Connectivity.** Real links leave a last piece and arrive at a first piece. Connector `from` is a last piece and `to` a first piece. Stop lines name last pieces. Signs, bays and crossings name lines through valid pieces. Normalize a crossing's lane list by first occurrence of each owner. Retain the existing whole-line reciprocal, control, crossing, signal, alignment and distance checks (`RN/lib.rs:432–461,519–689,736–741`).
5. **Samples.** Require strictly ordered, finite stations inside the owner, with endpoint and existing-vertex duplicates represented once. Derive their points from the original geometry. A subdivision that also cuts at a sample has one station with both roles.
6. **Routes.** Use the visit contract below, then check the entire folded network before releasing it.

A named error identifies the record, owner and failed condition. The fold moves original centres into one `Lane` per original lane, normalizes references, retains all connector vertices, copies the checked real edges in authored order and removes artificial chain edges. It never searches for geometrically similar lines.

### 3.5 Routes

Persist an ordered sequence of visits in original coordinates. A lane visit carries its original lane and its first and last covered pieces. A connector visit names its original connector. Retain global `start_s` and `end_s`.

Require a nonempty route whose first **and** last links are lanes, with finite stations in their respective closed ranges. A one-visit route must have `end_s > start_s`. This is a new original-line restriction, applied equally to generated, direct and decoded networks. Today's checks and generator omit it (`RN/lib.rs:499–510,690–733`, `DG/extras.rs:495–512,576–608`).

Classify each adjacent visit once:

- A declared end link takes precedence, including a real return to the same lane. Check the last and first endpoint pieces.
- A connector must have the stated incoming and outgoing original lanes.
- Otherwise two distinct lanes must belong to the same reciprocal, same-direction beside component. Preserve the generator's permission and room checks.

For ordinary travel, the first visit starts at the owner of `start_s`, the last ends at the owner of `end_s`, and intermediate visits cover their whole lines. A sideways pair describes the two candidate lanes on the shared stretch. Expand their respective covers independently in travel order, clipping the route's actual start and end. The lateral edge relates the original visits. It supplies no invented transition station.

Example: two parallel 60 m lanes, start 10 on the first and end 50 on the second, with boundaries `20,40` and `25`. The first cover intersects `[10,60]` in three pieces and the second intersects `[0,50]` in two. The route remains two logical visits. No edge from an arbitrary last piece to another last piece determines the movement. Check any supplied expanded visit against its exact consecutive cover before collapsing it. The generator continues to decide whether moving across is legal.

Retain `[R,R]` as two visits on a lane with a declared self-return. This proves representation and validation only. `SC/route.rs:110–130,182–200` cannot infer lap progression from a repeated lane match. Supporting scored multi-lap exercises requires separately specified progression and completion semantics.

## 4. Worked geometry and transforms

### 4.1 A road and a junction path

Use this authored fixture, with reciprocal links, a valid junction and an adjoining lane to exercise side correspondence.

| Line | Ordered points | Stations | Facts |
|---|---|---|---|
| A | `(0,0) → (800,600)` | `0,1000` | 50 km/h, broken boundary |
| B | `(800,600) → (800,700)` | `0,100` | 30 km/h, solid boundary |
| J | `(800,700) → (800,703) → (804,706)` | `0,3,8` | Left turn from B to C |
| C | `(804,706) → (904,706)` | `0,100` | Departure |

The route is `[A,B,J,C]`, starting at A20 and ending at C50. `RoutePlan::instruction` gives the turn in `1000−20+100 = 1080 m`, excluding J (`SC/route.rs:203–225`). `to_end` serves the route end.

**A.** A perpendicular cut extending 12 m either way at `(296,222)` gives station 370. The two intervals are `[0,370]`, `[370,1000]`. The second owns the genuine link to B. The first retains A's predecessor. At 370.5 the local distance on the second is 0.5 and the inverse gives 370.5. At 370 the start owner is the second and end owner the first.

A second perpendicular cut through `point_at(370.25)` gives `370.2499694824219` with today's `f64` intersection, rounded point and `f32` distance (`RN/transform.rs:332–337,513–527`). I reproduced the previous script's `370.2500305175781` using its older all-`f32` intersection. Keep both calculations identified in the evidence. Use the current cutter for the new contract. With the default 0.5 m minimum the two close cuts cannot both survive. Use an explicit 0.1 m minimum to exercise both.

**J.** Cut at its authored vertex `(800,703)` and across `x=802` at `(802,704.5)`. The results are `[0,3]`, `[3,5.5]`, `[5.5,8]`. Repeating either cut changes nothing. The original vertex at 3 occurs once in the centre and remains a boundary.

At J4, local distance on the middle interval is 1, returning 4. At J6 it is 0.5 on the last, returning 6. At 3 and 5.5 apply the two endpoint rules. J0 and J8 belong to the outermost intervals. `project(J,(802,704.5))` gives 5.5 and zero offset. `point_at(J,4)` gives approximately `(800.799987793,703.599975586)`.

Densification at 1 m retains A's two authored vertices, adds samples `1…999` and retains J's stations `0,3,8` with additional samples `1,2,4,5,6,7`. Intervals and samples are separate facts. Cutting then densifying, densifying then cutting and repeating both preserve the same original arrays, cuts and sample union. Assert the order and coordinates explicitly.

J remains one junction path, visible exactly once at 1080 m from A20. Its curve calculation uses the original beginning, midpoint and end. The current formula gives radius approximately `5.540264835 m` and curve speed `3.328742956 m/s` with lateral acceleration 2 (`SC/traffic_map.rs:340–364`, `D/data/traffic/default.toml:52`). Compare independently calculated reference bits. The 3 m/s braking example below is a separate prescribed target.

**Real changes.** A and B remain distinct at their join. A piece pretending to change its limit or marking midway is refused. A neighbour see-through test cuts only one original lane and preserves the same reciprocal original neighbour. A crossing covering multiple pieces normalizes back to its original lane membership.

### 4.2 Transform rules after the cutter fix

Retain `RN/transform.rs:204–359,465–527`'s grouped intersection procedure, orientation propagation, visit correspondence, skew-cut rejection and actual minimum check. Compute against the authored geometry. Keep the rounded raw intersection for checking the cutter's physical endpoints. Retain its station on the original line. Use the exact authored station when the hit is at an authored vertex.

- A grouped cut crosses every member with corresponding visits in compatible order. Keep or drop each row together. Check both resulting materialized lengths and both station differences against the requested minimum.
- For an aligned group, pair piece `k` with `k`, or `n−1−k` in the opposite direction. Test this in the stored view. An explicit supplied subdivision may instead have unequal counts, with line-wide normalized sides.
- Repeated grouped edits retain the original requested cut set and common minimum. Recompute the sorted candidates from their union, removing duplicates. This makes the selected partition independent of batching. A greedy minimum applied incrementally to already materialized pieces would not have that property.
- Explicit ordered intervals have no cutter minimum. A one-ULP interval with valid distinct endpoints is legal. No tolerance merges it away.
- Densification uses a bounded integer number of divisions per authored segment, retaining the existing equal-spacing intention. Compute each additional station from the segment's original endpoints and its fraction `k/n`. Never advance by repeated `f32` addition. Refuse nonpositive, non-finite or unrepresentable steps, count overflow, excessive output and incompatible rounded duplicate interior samples. Preserve existing exact vertex hits once.

Keep the seed 39 opposing case and skew case (`RN/tests.rs:626–713`), all 12 seeds beginning `0x5EED_2280`, counts 60/240/600, both orders (`DG/tests.rs:509–557`), and the complete 600-cut quiet route (`SS/tests/scenarios.rs:508–589`). Verify actual interval endpoints, minimums and paired neighbours before folding, then original geometry and references after loading.

### 4.3 The repeated vertex

Use the three-lane ring required by [T-2312], `project/tasks/T-2312.md:69`.

| Line | Vertices | Length | Raw intersection stations |
|---|---|---:|---|
| L1 | `(0,0),(15,−8),(15,0)` | 25 | `0.0000566666640` |
| L2 | `(15,0),(0,0),(15,8)` | 32 | `14.999950408935547`, `15.000056266784668` |
| L3 | `(15,8),(0,8),(0,0)` | 23 | none |

Cut at `x=0.00005`, `z=−1…1`. The default 0.5 m minimum admits only the first L2 cut. At `0.00001` m all three hits survive, including L2's tiny interval containing its authored vertex at station 15. Test both minima, repeated cuts, added samples and permutations.

With the query rounded to `f32`, `(1.5,0.8)` projects to L2 at `16.700000762939453`, offset zero. The earlier proposal's phase change from 1.7 to 5.69991 m is historical evidence. The new origin rule in section 8 chooses L2's occurrence of `(0,0)`, giving phase approximately 1.700000763 m and **paint** in every variant.

## 5. Equivalence and the pack child

### 5.1 An independent definition

Two subdivisions are equivalent if the supplied correspondence identifies the same directed authored point sequences and visits, original attributes, normalized sides, real edges, controls, junctions, signs, bays, crossings, road areas and route stations. Ordered data stays ordered. The only permitted differences are artificial partitions, additional corresponding samples and their piece references.

Construct the expected authored records independently from the fixture description. For every successful conversion assert:

1. The stored records agree with those expected records and interval covers.
2. `postcard::to_stdvec(&folded_network)` equals the serialized expected original network, after the specified crossing normalization.
3. Checked station arrays and consumer answers agree with independent reference answers.

Never define equivalence by running the same fold twice. Deliberately lose a route visit, change a marking and change an original vertex to prove the reference detects all three.

Test piece renumbering separately from original renumbering. For original renumbering supply the bijection explicitly, remap every reference, preserve meaningful list order and compare physical identities. Separately authored lines with no correspondence receive no subdivision-equivalence guarantee. This allows dense authored curves while preserving added-point equivalence.

**Accepted cases** include the worked road, both densification orders, shuffled pieces, a vertex cut, one-ULP spans, identical pieces, reciprocal identical centres, repeated vertices, genuine ring returns, unequal neighbour cuts and any valid representative of a line-wide reference.

**Rejected cases** include each failed condition in section 3, including unequal vector lengths, absent owners, invalid indices in either chain direction, `Kerb` changed to `Median`, first or last route link a connector, an endpoint owned by the wrong piece, bad lateral adjacency, a skipped continuation, collapsed or overflowing stations and excessive allocation requests. Test each through the checker and through unpacking with a **correctly recomputed fingerprint**.

### 5.2 Format and migration

[T-2310] owns this implementation (`project/tasks/T-2310.md:63–67`).

- Replace format 2 in `RN/pack.rs:9–12,36–75` with format **3**, retaining `DNET`, a `u16` version and FNV-1a 64 over the entire serialized `Stored` body. The geometry, subdivision, samples and references all enter the fingerprint.
- `pack(&Stored)` accepts checked construction. `unpack` verifies header, version, length, fingerprint and complete consumption of both the envelope and body, validates and consumes the stored form, then constructs the map. Reject version 2 explicitly. Test truncation, changed payload, appended envelope bytes, trailing body data and incompatible mappings separately.
- A direct authored map uses the same canonical identity subdivision and fingerprint as its generated pack. A loaded map retains the actual verified stored fingerprint. Changing only a boundary can change the fingerprint while every physical answer stays identical.
- `DG/lib.rs:186–215` keeps canonicalization. Have the generator prepare checked storage for writing and offer the existing whole-network result where needed. `DG/lanes.rs:208–251,279–342` retains genuine approach splits in both directions. Use the shared station calculation for the route work in `DG/extras.rs:495–512,576–608`.
- The shipped description has one speed per street. Exercise a genuine change on a generated network with an explicitly authored limit transition before applying artificial cuts. No new description feature is required for this fixture.
- Update `DG/main.rs:13–33` to print the actual stored fingerprint. Regenerate the district from `D/data/worlds/district.toml`. Record old and new versions, hashes, sizes and counts, and byte equality over shuffled descriptions.

The format is greenfield. Regenerate packs and current-build test recordings. Preserve scenario inputs and their recorded expectations. Never replace a recorded input to hide a difference.

`D/crates/sim-core/build.rs:37–65` includes the simulation and road-network sources in the build ID. Test matching-build/matching-world restore, wrong build alone, wrong world alone including a mapping-only change, absent versus present world, and worldless restore independently (`SC/snapshot.rs:112–125`, `SC/lib.rs:223–244,320–349`, `SC/replay.rs:239–245,274–293`). Exercise checkpoint, replay, seek and take-over. Compare physical state independently of the expected identity changes.

### 5.3 Migrate all callers in this child

| Files and current lines | Required migration |
|---|---|
| `RN/tests.rs:182–203,626–713,869–926,1048–1115` | Pack checked storage. Move piece-count assertions to storage. Preserve query fixtures. |
| `DG/tests.rs:244–245,509–557,566–695,711–735,1153–1158` | Check stored and loaded forms separately, including canonical bytes. |
| `SS/tests/scenarios.rs:42–47,457–589`, `SS/tests/traffic_choice.rs:27`, `SS/examples/contact_replay.rs:20` | Write format 3 through the common API. |
| `SS/examples/route_display.rs:31–48,180–196`, `G/tests/route_display_queries.gd:185–192,709–725` | Report loaded logical steps for the sweep. Retain the 600-cut case and add an independently authored long route so the work check remains substantial. |
| `SC/route.rs:438–521` | Author the fork at `z=29` directly, 31 m along the original approach, with genuine reciprocal successors. Apply artificial cuts afterwards. |
| `SC/street_tests.rs:995–1004,1122,1291–1365` | Construct checked subdivisions and retain the very short stop-line cases. |
| `SC/traffic_tests.rs:859–904,2041–2124,2490–2529,2572–2586,3117–3197,3955–4009,4455–4457,4755–4758,5157–5166,6460–6507,6688–6777` | Replace median isolation and repair with an explicit one-lane subdivision. Move extra lane/crossing counts to storage. Author real limit changes at 30 m before cutting. Keep the control with real consecutive equal limits and the curve control. |
| `D/crates/sim-core/tests/traffic_setup.rs:283–326` | Assert cuts exist on storage, then check the physical room and refusal on the loaded map. |

Re-run the workspace search for pack, fingerprint and transform users just before building. Compile examples alongside tests.

## 6. Query and traffic child

[T-2311] owns the consuming queries and structural closure (`project/tasks/T-2311.md:75–79`). A linked fix may land earlier. Absorb any remaining fix in this child before acceptance.

### 6.1 Geometry and walks

Keep `Location { on, s, offset, direction }` on original links. Extend the existing offset, signed-side and direction key with the full directed original centre sequence in lexicographic `(x,z)` order. For repeated projections on a line retain the bend rule, then the earliest original station. Preserve joined-end ownership. Apply the same ordering in `locate`, `locate_along` and the relevant whole-line queries (`RN/locate.rs:29–34,214–265,373–535`).

Use geometric ranks prepared at load for repeated comparisons. For equidistant paths compare start point, then descending squared end-to-end displacement, then full directed geometry. This puts the straight path before the left path in the ring at `RN/tests.rs:1014–1023`. For stop lines use the ordered geometric endpoint pair, then the directed carrier geometry. For equal-length labels prefer the lexicographically earliest directed centre.

**Irreducible ambiguity.** Identical artificial pieces are legal. Identical original centres are legal for the stored network and drawing. Equal candidates with the same physical answer form one geometric result. Where distinct originals remain geometrically indistinguishable and selecting one could change driving, expose a named ambiguous result from the checked location operation. Do not select by insertion order or interpret ambiguity as being off the carriageway. A driving setup requiring unique ownership must refuse such an unresolved pair by name before stepping. Test the same result under all subdivisions and permutations, including different limits on coincident original lines. This proposed original-line ambiguity policy requires explicit review in this plan.

Replace first-visit reach with shortest-distance relaxation over declared links in both directions, separating the directional searches and deduplicating final physical results. Keep strict expansion at the reach boundary. Factor the same distance logic into the existing single `ahead` walk, preserving signed stop-line shifts, the 5 cm search extension and inclusive final horizon. A path is returned at its entry, including a return to the starting path.

Use a distance-ordered work queue with nonnegative distances and best-known values. Compare with an independent shortest-path reference. A binary heap alone would give a logarithmic factor. [T-2236] owns the proof and measurement of its stronger reachable-link bound, including the many-partings graph (`project/tasks/T-2236.md:63–65`). A fixed-width monotone queue is a candidate for that review.

### 6.2 Consumer evidence

| Owning case | Expected physical answer, required before closure |
|---|---|
| [T-2313] `:64–66` | With the 10 m branch first, the 6 m branch plus 3 m reaches the following lane once at 9 m within a 12 m reach. Split only the long branch. Test forward, reverse, loops and strict expansion immediately below, at and above 9. |
| [T-2314] `:65–68` | Seed `0x5EED_2106`. From lane 0 at 20 m, straight then left once each at 30 m. From lane 1 at 10 m, both paths and their line at 327 m, absent at 326.5 m. Swap IDs. Add equidistant geometrically different stop lines and assert the physical first line. |
| [T-2315] `:63–65` | A `(0,0)→(10,0)` beats B `(4,0)→(20,0)` at `(8,0)`. After cutting A at 2 the answer remains A8, local 6. Permute original IDs and create locally identical suffixes. |
| [T-2316] `:62–64` | Seed 1, stationary northbound sedan at `(4.875,−170)`, no traffic. Cut at 19.875 between midpoint about 19.730 and tour start 20. On route immediately, `off_route=false`, `route.straight.junction`. Drawing begins at 20. Retain the wrong-direction control. |
| [T-2317] `:63–65` | On a 60 m lane ending the route at 30, cut at 25, drive to 50, reverse and stand at 20. Finish on the last leg. Test both ±15 m edges, outside, moving, and an outstanding real junction. |
| [T-2318] `:63–65` | A stationary rear at 200 on a 300 m entry is outside the 150 m horizon, with or without a cut at 175. Enter at desired speed on the same tick. The rear at 150 counts. Exercise both sides, player and traffic, blocked and clear. |
| [T-2319] `:64–66` | Main road paths 47 and 56, player `4.5×1.9 m` at `(4.875,−157.5)`, north at 5 m/s, cut at `z=−157.75`. Front distance 32 m, arrival 6.4 s, driver waits at the 6.5 s gap. Preserve the historical 34 m/6.8 s trace. Test both sides and equality. |
| [T-2320] `:63–65` | After cutting west South street at `x=−80`, the selected label remains `(-76.625,−198.375,1,0)`. Verify one per street, the empty result and map-layer transform under renumbering and reordered descriptions. |
| [T-2321] `:70–72` | The unchanged 36 km/h target cut at 24 m with front at 20 and speed 11 gives free acceleration `−0.83538 m/s²`. The artificial deadline's `−2.625` is wrong. Retain genuine lower-limit and curve braking. The planner guard is already present at `SC/traffic.rs:1621–1638`. Admission itself belongs to [T-2107]. |

The line references in this table are to the corresponding files in `project/tasks/`.

`SC/route.rs:76–225,261–388` must read original visits and distinguish real continuations from lateral visits. Preserve actual progress through reversal, two-junction lookahead and the real finish zone. Replace overlay's independent accumulation, shortening and `along_back` distance calculations with ranges of borrowed original stations and `map.point_at` for clipped endpoints. Preserve route guidance on both sides of each real transition.

`SC/road.rs:10–33` keeps the centre and front locations. `SC/street.rs:194–235,291–352,757–789` keeps the sole `lane_under` decision and the same `approach_lines` walk. Extend amber onset, stop-zone, crossing ownership and decision-distance checks.

`SC/traffic_map.rs:135–194,248–301,340–394,440–489` derives entries, candidate groups, limits, curve speeds, crossing spans, priority and room from the checked map. Extend geometric ordering over tied entry starts. Preserve keyed draws and meaningful movement-list order under remapping. The existing room margin is a driver setup rule, never an equality-test allowance.

`SC/traffic.rs:1043–1063,1391–1432,1592–1684,1988–2036` uses the original coordinates and promotes map lengths to `f64` once at the arithmetic boundary. Apply `offset + rear <= look` to every entry occupant, including on the first lane. Retain front/rear coverage, physical overlap checks and entry margins. Use the existing `GiveWay` table and `waits_for`, one starting snapshot and the fixed tick. No separate player priority rule.

`GB/streets.rs:90–156` reads the stable label, route overlay and cached `RoutePlan`. Keep one plan per route start and one `route_next` per state drawn.

### 6.3 Exact numerical regressions

Apply [T-2306]'s record format and interim rule (`project/tasks/T-2306.md:70–82`). For every discrepancy store fixture, seed, transform order, first divergent query or tick, predicate, reference, observed result, error in the compared units, executable test, command and output. Preserve historical reproductions separately from new results.

| Fixture | Independent reference and historical discrepancy |
|---|---|
| Bend, `RN/tests.rs:900–926` | Preserve `cut_at_bend(-1)`, cut `[[-2,2],[2,-2]]`, seed `0x5EED_2307`, query 3 **`[-2.0792851,-0.26437002]`**. Both must return `[-2.0792847,0]`. The old cut answer used the query's x. Retain the literal point and original seed provenance when removing the expected panic. |
| Horizon `(0,0)→(90,120)` | Inclusive 150 m. Retain 1 m densification and split at `(45,60)`. Historical `149.999969482` versus `150.000015259`. Corresponding samples on the two-point original give exactly 150. |
| Width 3.25, `(0,0)→(9,12)` | Insert `(3,4)`, query `(2,5.375)`. Original offset `1.625000119` is outside. Historical inserted result `1.624999881` is inside. |
| Width 3.75, two parallel lines | `(0,0)→(12,9)` and `(-2.25,3)→(9.75,12)`, split at 5, query `(3.375,4.875)`. First wins at `1.874999762` versus `1.875`. The historical tie chose the second. |
| `(0,0)→(998,63)` | Retain the actual 1 m dense vertices and split at `(499,31.5)`. Original dense total `999.9987182617188`, split `f32` lengths added in `f64` give `999.9841003417969`, difference `14.6179199 mm`. Both folds of that dense original retain its dense total. The two-point original with corresponding added samples retains `999.9865112304688`. |

**Braking.** Retain the original diagonal A, the 1 m dense version and the cut at 370 before densifying. At `s=948.918932984` in `f64`, `v=50/3.6`, target 3, demand is `(v*v−9)/(2*d)`.

| Geometry measured historically | Length m | Demand m/s² |
|---|---:|---:|
| Original | 1000 | 1.800091945126 |
| Dense | 1000.005432129 | 1.799900537775 |
| Split then dense | 999.999786377 | 1.800099473213 |

The latter errors relative to the original are approximately `−0.000191407351` and `+0.000007528087 m/s²`. All corresponding subdivisions must use the original answer.

Anticipation uses the strict `needed > anticipation_share × decel` at `SC/traffic.rs:1630–1634`. With share 0.3 and decel 1.8 the threshold is 0.54. Both historical demands trigger anticipation. Test an actual changed desired speed, equality and both sides of this predicate.

The lane-change **admission** limit is separately `needed <= 1.8`. Its critical remaining distance is `d* = (v*v−9)/3.6 = 51.08367626886145`. At predecessor, exact value and successor in `f64`, the demands are `1.8000000000000003`, `1.8`, `1.7999999999999998`. The braking gate rejects, admits, admits.

Exercise the predicate directly and through a 64 m final link, where `64−(64−d*)` preserves equality. On A, `1000−(1000−d*)` gives `51.083676268861495`. Bracket the change using adjacent representable progress values as well as the requested rounded `51.083676` and both sides. Never label the rounded decimal as exact equality.

**Tolerance is zero for equivalent subdivisions.** Check `to_bits` for measured quantities inside this domain, exact discrete decisions and original-reference results. No general accuracy bound against ideal real-valued geometry is claimed. Preserve independent physical and safety assertions unconditionally.

## 7. Interface for the city and the lane-change pilot

For [T-2234], `project/tasks/T-2234.md:62–66` and `D/city-plan.md:111–143`, supply `(Link, station)`, oriented point, tangent, signed offset and the original vertex stations. Width, height and border profiles can attach breakpoints to that coordinate independently of artificial cuts. Retain authored dense curves. Levels, stacked-road ownership, a shared reference line across lanes and the future [SPEC-sim-roads] remain the city design's decisions. A future reference line must supply an explicit validated correspondence to the lane coordinates.

[D-0188], `project/decisions/D-0188.md:18,26–28,64–70`, fixes the traffic design. [T-2107]'s latest handoff (`project/work/T-2107.md:30–39`) retains the pilot after abandoning the attempt to fix it by restricting artificial cuts.

I verified the generated district's two northbound runs:

| Shared run coordinate `u` | Left lane | Right lane | Ground z |
|---|---|---|---|
| `0 ≤ u < 40` | 20, `s=u` | 21, `s=u` | `−408.25−u` |
| `40 ≤ u ≤ 85.125` | 22, `s=u−40` | 23, `s=u−40` | `−408.25−u` |

Their x coordinates are 1.625 and 4.875. The inner marking stays broken, and the 40 m boundaries are real generated joins associated with the opposite approach. The intended change from the right run reaches left-turn connector 16 from lane 22. Staying right reaches straight connector 15 from lane 23. Connector 14 is the left run's straight alternative.

Supply **ordered lists of original station ranges** for each side of a place. A range records the original lane, its start and end stations and its start along the run. The two lists carry explicit paired longitudinal coverage. In the pilot each list contains exactly two ranges. Prefixes use promoted original distances in travel order. At `u=40` forward ownership is 22/23 at zero, end ownership is 20/21 at 40. An occupied extent `[38,42]` covers `[38,40]` and `[0,2]` on each side. Rear clearance cannot be inferred from the front changing links.

The 5 cm rule validates a connection in physical space. It neither erases a station nor adds a hidden distance to the run. The pilot has coincident join endpoints. For a real displacement within 5 cm, require an independently validated correspondence and a continuous physical clearance envelope across the join. Where those cannot be established, the road remains valid and the proposed place is ineligible. A one-ULP artificial span cannot invalidate the place.

[T-2311] supplies the checked original station interface, projection and these run-conversion fixtures. [T-2107] owns the place data, placement checks, `TrafficMap` index, admission, movement, missed-change exit and snapshot state. It must demonstrate the intended turn and blocked fallback on the district and two-lane grid, account for interacting places and restores, keep one movement until rear clearance, prevent swaps, overtaking and overlap, and measure attempts, completions and misses with the player present at 100, 500 and 2,000 vehicles.

Its planning can restart on the coordinate interface when [T-2311] lands. Its registered dependency on [T-2308] remains. This series supplies no lane-changing behaviour.

## 8. Painting child

[T-2312] owns bridge facts and rendered evidence (`project/tasks/T-2312.md:66–69`). Share the Rust connectivity walk with [T-2179] and [T-2266].

Build marking runs once from declared sides and real continuation links. Continue phase across unambiguous end-to-end continuations of the same marking, including separately authored one-metre lines. Start a new run at an actual marking change, branch or merge. Index incoming and outgoing continuations once. No game-side graph search.

- For an equal shared marking construct one owner from the reciprocal side pair. Choose the canonical directed run geometrically, using the full ordered run geometry. If both keys are identical the pair itself owns one emitted stroke. A visited-pair flag prevents double emission without deciding by lane ID.
- Different facing markings emit their own strokes with today's 0.1 m inward offsets. Preserve median markings.
- For a cycle compare occurrences of the least `(x,z)` over the entire directed run, breaking a repeated anchor by descending outgoing successor coordinates and then the remaining cyclic sequence. Use a linear minimum-rotation algorithm over those keys. Emit the canonical sequence once, including for a periodic sequence with equal rotations.
- On the worked ring this selects `(0,0)→(15,8)` on L2, over `(0,0)→(15,−8)` on L1. Carry phase across all three lines. Accumulate original line lengths in fixed run order and use original vertex stations inside each line.

`GB/streets.rs:49–66,90–115` and `GB/lib.rs:699,877,897,908` expose read-only owner, centre, vertex stations and phase origin through drawing records. `G/streets.gd:62–84,143–172,178–203` consumes those facts and the existing 3 m dash/3 m gap rhythm. No frame reconstructs the runs.

Extend `G/tests/street_drawing.gd:23–61,95–149` beyond the current stub with real checked packs through the bridge. Compare all **116 individual** mesh coverage answers at `x=0`, `z=−1.25−0.5k`, `k=0…115`, against the independently phased original. Require 58 painted for this fixture and retain the 35–65% check. Count emitted shared strokes separately, since coincident double drawing can pass the coverage check.

Repeat for one-metre pieces, one-metre authored continuations, seeded cuts, both densification orders, reversed numbering, identical reciprocal centres, distinct one-sided markings sampled at `x=±0.1`, both ring minima and repeated anchors. Verify exactly one cycle origin, the ring sample, label transforms and high-degree join operation counts. Preserve existing kerb, bay and crossing checks.

## 9. Performance, authorization and boundaries

### Performance

Let `P` count authored vertices, `K` pieces and samples, `E` supplied links and references, `R` stored route visits, `X` explicitly expanded visit references and `B` serialized bytes.

The mapping's incremental validation and fold take **O(P+K+E+R+X)** time and storage. Decode and fingerprint cost O(B). Demonstrate the claim with counters:

- Dense indexed vectors identify first pieces, visited pieces, owners and ordered positions. One pass over spans, one chain walk and one pass over facts.
- Label same-direction beside components once. Bucket each reciprocal-edge and repeated route-membership query by source. Mark the source's destinations with an epoch array, answer its bucket, then move on. No repeated linear `.contains` per visit.
- Check route cover endpoints and positions directly. Charge each supplied expanded reference once, including repeated laps. Do not materialize all pieces of every lap to validate a compact visit.
- Deduplicate crossing references with a per-owner epoch array, preserving first occurrence.
- Include decoded bytes, raw records, station arrays, owner and visitation tables, membership buckets, crossing stamps, partially constructed output, serialization buffers and final retained indexes in peak-memory measurements. Move original centres. Drop subdivision scratch after construction.

Count work separately on doubling fixtures for points, supplied intervals, repeated crossings, long stored routes, repeated visits and high-degree joins. Expose decode, validation, map construction and fixed-step counts independently. Correspondence construction and station accumulation must be zero in the fixed step.

**Separate costs.** Grouped cutting scans segments for proposed intersections, sorts candidates and checks materialized lengths. Densification costs its output plus checked preflight. Existing network checks also inspect referenced geometry and signal conflicts. The spatial grid at `RN/locate.rs:74–119` costs cells plus segment-cell references, including bounding rectangles. Geometric ordering and the branching walk require their own measurements. No end-to-end linear-load claim follows from the mapping bound.

The 66,009-link case is a **dynamic arrival**, distinct from stored-route stress (`project/reviews/T-2107/plan-5.answer.json:358`). Use `measured_grid(2)`, seed 3393, entry 0, arrival 0 and 11,000 artificial intervals per internal run. Verify the generated logical route remains the original short route through snapshot, restore and exit. Exercise a separate genuinely long authored route against the `u16` cursor and grant fields at `SC/traffic.rs:137–149,354–358,776–784,1369,1569`. Require checked representability for actual dynamic routes before indexing or incrementing. Movement splices and fallbacks remain [T-2107]'s responsibility.

Measure contemporary before/after release results on the same hardware, compiler, traffic data and seeds. Include date, command, grid size, memory, load and step timings. Use the existing measurement at `SC/traffic_tests.rs:5673–5754` and its player-present counterpart. Do not use an old timing as the baseline.

### Authorization and input safety

Worlds are local simulation inputs. No new permissions, remote service, tenant data, PII or network access. Rust retains all driving, route, fault and traffic decisions. The bridge exposes drawing facts.

FNV identifies contents and provides no authenticity guarantee. A recomputed fingerprint does not excuse a malformed mapping.

Before allocation require checked ID conversions, arithmetic, sequence sizes, byte counts and aggregate decoded storage. Bound the reader at `SS/src/scenario.rs:144–154` and `GB/lib.rs:1263–1275` before reading the whole file. Decode the envelope with a bounded borrowed body and enforce sequence budgets during decoding, before reserving vectors. Check grid bounds, finite extents, axis counts, their product and the sum of segment-cell references before allocating cells or filling them. Check tick-count sums and transform output growth too.

[T-2310]'s plan must give concrete byte, element, cell and reference ceilings measured against the district and supported stress grids, with just-below/at/above refusal tests and checked allocation failures. A tiny pack whose geometry spans an enormous rectangle is mandatory. The current measurements do not establish safe numerical ceilings.

### Boundaries under [D-0098]

- **road-network** owns `Network`, `Stored`, intervals, samples, validation, station preparation, `RoadMap`, geometry, connectivity and read-only marking facts. It knows no driver, step, traffic snapshot or Godot type.
- **district-gen** owns canonical descriptions and authored roads. It supplies checked records to road-network's writer.
- **sim-core** consumes `RoadMap`, `Link`, `Location` and `RoutePlan`. `traffic_data` remains independent. `TrafficMap` consumes the network, profile, `TrafficConfig` and `DT`. Traffic owns its state, keyed choices and shared priority decisions.
- **sim-server** loads the checked world and owns timeline operations. **godot-bridge** converts read-only map and simulation data to game types. The game draws it. Preserve the existing import direction and isolation tests ([module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md), lines 112–143,182–220).

A replacement must reproduce accepted/refused originals, provenance, fixed station arithmetic, physical query order, route and marking answers, and fingerprint binding. A different persisted representation needs its own format migration. The blast radius covers generated packs, recording compatibility, road fixtures, routes, faults, traffic and drawing. There is no database migration or simulation protocol change in this proposal.

## 10. Evidence, regressions and documentation

### Red first

| [T-2309] acceptance | Evidence in this design build |
|---|---|
| 1. Reviewed rollout and ownership | Archived verdict, work-log entry, boundary table, linked city and pilot contract. |
| 2. Lane, junction, cuts, conversion and cycle | Reference program reproduces the legacy arithmetic and exercises the complete worked fixtures, both orders, endpoint owners and the real four-line pilot. |
| 3. Equivalence and refusal | Independent expected records, accepted examples, one mutation per named refusal, original ambiguity and storage permutations. |
| 4. Format, arithmetic, costs and consumers | Version and migration contract, arithmetic transcripts, counter growth, consumer matrix and execution gates below. |

Run the proposed evidence program from the repository root:

```sh
python3 -B project/reviews/T-2309/mapping_evidence.py
```

Its legacy mode must first expose the known discrepancies against original answers. Its corrected reference mode must pass. Make a deliberate new discrepancy fail. Retain only individually named expected failures in the production suites until their actual fix. Promote each to an ordinary passing regression in the child that fixes it, including the seeded bend as soon as the fold fixes it. No structural, safety or numerical exception survives the relevant acceptance gate.

For implementation, extend the district comparisons at `DG/tests.rs:566–695`, replacing the 1 mm allowance and the `<149` filter with full ordered inclusive-horizon assertions. Exercise all of `length`, `point_at`, `project`, `locate_lane`, `locate_connector`, `locate_on`, `locate_along`, `run_around`, `junction_at`, `on_carriageway`, `stop_lines_ahead`, `paths_ahead`, signals and limits. Compare both direct and reloaded maps.

Extend `SS/tests/scenarios.rs:457–589` and `SC/traffic_tests.rs:859–904,2099–2124,3955–4009` to compare each tick's original physical ownership, progress, instructions, membership, priority, braking, following gaps, arrival order, faults, attempt and finish result. Include the player, unequal cuts, storage permutations, replay and take-over. Keep all existing equality, no-overtaking and no-overlap checks.

### Commands for the build sessions

From `driving-simulator/`, run the workspace gate before and after each implementation child and on the final combined checkout:

```sh
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo test --locked --workspace --no-fail-fast
nix develop .. --command cargo test --locked --workspace --all-targets --no-fail-fast
nix develop .. --command cargo build --locked --workspace --examples
nix develop .. --command cargo clippy --locked --workspace --all-targets -- -D warnings
```

Capture each side of the 38-drive comparison in a fresh directory, preserving full outputs and the pack fingerprints.

```sh
mkdir -p local/checks
out="$(mktemp -d "$PWD/local/checks/road-lines.XXXXXX")"
nix develop .. --command cargo build --locked -p district-gen -p sim-server --bins
target/debug/district-gen data/worlds/district.toml "$out/worlds/district.network"
for f in data/scenarios/*.toml; do
    target/debug/sim-headless "$f" --check --worlds "$out/worlds" \
        > "$out/$(basename "$f" .toml).csv" || exit 1
done
```

Require 38 successful files. Compare every tick row, fault, finish, signal and final tick. Retain the raw state hash and separately compare output with only the final `state_hash` value removed where build/world identity has changed (`SS/src/bin/sim-headless.rs:25–40,87–100,120–176`). Explain every difference before changing any expectation.

For the matched traffic measurement:

```sh
nix develop .. --command cargo test --release -p sim-core --lib \
    one_step_of_the_traffic_measured -- --ignored --nocapture
```

For game or bridge changes run **all** headless checks in the [game checks table](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md), lines 44–138, with its individual frame counts, fresh run folders and replay-generation commands. Include both drawing rates, ordinary and test-support route checks (`G/tests/route_display_queries.gd:1–8`), and picture file checks at lines 183–195. Generate replays with the corresponding build, compare the pre-change trace, serialize bridge builds and restore the ordinary library. Require every scene's printed `OK`.

The marking session's focused headless command is:

```sh
run="$(mktemp -d "$PWD/local/checks/street_drawing.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/street_drawing.tscn --quit-after 600
```

No window is needed for this design child. For the drawing child, run these window commands from the same directory:

```sh
mkdir -p local/checks
run="$(mktemp -d "$PWD/local/checks/street_window.XXXXXX")"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    res://tests/street_drawing.tscn --quit-after 600

run="$(mktemp -d "$PWD/local/checks/zebra_window.XXXXXX")"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    res://tests/zebra_follows_road.tscn --quit-after 600 -- --run-dir="$run"

for size in 1280x720 960x540; do
    run="$(mktemp -d "$PWD/local/checks/road_pictures.XXXXXX")"
    ./run.sh --resolution "$size" --log-file "$run/check.log" \
        res://tests/picture_output.tscn --quit-after 30000 -- --run-dir="$run" \
        || exit 1
done
```

Check the actual sample vectors and stroke counts, both verified crossing pictures, map labels, route drawing and the district views at both sizes. Record printed results and picture review. If the extended street scene needs more frames, establish and document its measured limit in the painter's plan.

### Documentation

Measured with the tracker's `pageSize` on the body returned by `splitFrontmatter`. The limit is 20,000 characters per page.

| Page | Current characters | Change |
|---|---:|---|
| [System model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md) | 19,930 | **This child.** Compact the existing rule 13 evidence at lines 190–198. Keep its promise verbatim. Name [T-2308], [T-2306], [T-2179] and each outstanding structural task [T-2313] through [T-2321] in “Not kept yet”. Remove individual gaps only on passing evidence. |
| [Road network](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/README.md) | 19,987 | **This child.** Replace repeated explanatory text with a link to the new contract. Keep current format and gaps accurate. Update lines 101–103,193–201,244–245,264–279 as each implementation lands. |
| [Original lines and subdivisions](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/lines.md) | 0, new | **This child.** Reviewed coordinate, examples, validation, boundaries, costs and rollout. Distinguish design from installed behaviour. |
| [Generator](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/generator.md) | 7,251 | Pack child, authored breaks, correspondence, deterministic regeneration. |
| [Module contracts](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 14,847 | Pack and painting children, exposed types and replacement contracts. |
| [Simulation](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,292 | Pack/query children, compatibility and route coordinate. |
| [Traffic](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/README.md) and [checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/checks.md) | 19,814 / 18,360 | Query child, horizon, footprint, braking and measured regressions. |
| [Game](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md), [drive](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) and [checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,607 / 18,293 / 19,094 | Painting child, bridge facts, phase, ownership and rendered checks. |

Use the new topic to relieve the near-full pages. Re-measure every edited page. From the repository root run:

```sh
project-tracker/track docs touch T-2309 tech docs/driving-simulator/system-model.md
project-tracker/track docs touch T-2309 tech docs/driving-simulator/sim-world/README.md
project-tracker/track docs touch T-2309 tech docs/driving-simulator/sim-world/lines.md
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

Record actual evidence, remaining work and skipped checks in the three-part handoff. Leave public documentation `not-needed`. Request review only after satisfying the technical gate.

## 11. Risks and open decisions

1. **False agreement** is the principal risk. Independent authored records, exact physical outcomes and mutation tests guard against a shared wrong fold.
2. **Genuine original ambiguity** needs the explicit policy in section 6 reviewed. If refusing an unresolved driving setup is considered a change to the accepted driving domain, raise a technical decision before implementing it. Identical stored pieces and the validated reciprocal drawing fixture remain accepted.
3. **Resource ceilings** need measured values in the pack plan. The current pack size and baseline tests cannot establish safe general limits.
4. **Real join clearance** belongs to the lane-change plan. The common coordinate removes dependence on artificial cuts. It does not prove a vehicle can move safely across every physically displaced join.
5. The city reference-line choice and scored multi-lap progression remain outside this task. Neither is silently resolved here.
6. Format 3, the actual fold, strict query comparisons, load measurements and rendered results remain unverified until their builds. The evidence program is a design reference, never a substitute for those checks.

## 12. SHA-256 prefixes

First 16 hexadecimal digits, read and rechecked against this checkout. Paths are relative to the directory heading. New proposed files have no current digest.

```text
Repository root
AGENTS.md                                      c6c485c020233ca0
project-tracker/track                          86b746a3ae01d63e
project-tracker/bin/plan-review                ae2a7ef612c02c3c
project-tracker/scripts/docs-lint.ts           365b916ef01e2515
project-tracker/packages/core/src/docshape.ts  45d360bf3a92faf1
project-tracker/packages/core/src/markdown.ts  effe6500b453080b

project/decisions/
D-0098.md                         3a351e70029039ac
D-0184.md                         c057e80e458f7fe4
D-0188.md                         3debccfbcee361cf

project/tasks/
T-2107.md                         9186edf247dc17cc
T-2179.md                         eb19da933df6ddd5
T-2234.md                         5ef0e14b9a52cd3e
T-2236.md                         c28147891431abe3
T-2266.md                         b1f46d062df07318
T-2306.md                         2766e767aeaa6c18
T-2308.md                         b0f9dc0445f52ff3
T-2309.md                         dedb795b53a15859
T-2310.md                         23a111fa4fe1abce
T-2311.md                         ffc39058450c89f8
T-2312.md                         14ac851c6c12f52d
T-2313.md                         63d85c87fdbfe565
T-2314.md                         04c6975e99bd3072
T-2315.md                         69e776ee7a335e19
T-2316.md                         abeee6ab29e90376
T-2317.md                         fbabb553a050abcf
T-2318.md                         26669682aa1a8ee5
T-2319.md                         187c7a7f01ae0981
T-2320.md                         ba49bad28283fd2d
T-2321.md                         5dfc37c33cf07552
T-2328.md                         bbdd50e020dd170b

project/work/
T-2107.md                         3ae60d57e81c2d95
T-2309.md                         9f95df47c34f445d
T-2328.md                         14f325869c49021a

project/reviews/
T-2107/plan-5.answer.json          5676512dfd00e9ea
T-2309/plan-1.md                   61daee71aa79d2e3
T-2309/plan-1.answer.json          7d29b4e15685f813

docs/driving-simulator/
system-model.md                   d423c6f88957012a
modules.md                        8d592ecc52860844
sim-world/README.md               744fa9df409cf424
sim-world/generator.md            8c6a6e70b3179ac0
sim-traffic/README.md             dee47ee9eb31b390
sim-traffic/checks.md             58ee70338b4a41cf
sim-game/checks.md                dffdae5a886ec755
sim-game/drive.md                 6037a136cfb4c338
sim-game/README.md                c8b4b770a003f71e
sim-core/README.md                5c22d85f56ac9457

driving-simulator/
city-plan.md                      42bbbcb5751171e4
run.sh                            bc21b063514c81a4
data/worlds/district.toml         b2143cf3cb958361
data/traffic/default.toml         9288b77252541b96
data/scenarios/district-route-clean.toml 616295cac8f6ee53
local/worlds/district.network     fc38b62172913592 (generated v2 baseline)

driving-simulator/crates/road-network/src/
lib.rs                            c92938e7ab7494b0
pack.rs                           284db918bdb4f430
transform.rs                      56261ff2fc4a8086
locate.rs                         cb07876ff8351980
tests.rs                          f54037697868a050

driving-simulator/crates/district-gen/src/
lib.rs                            1799a9fe48018329
main.rs                           3d57a63ee21dd9b2
lanes.rs                          2408bf5f585c06f5
extras.rs                         f6bdb68e2bd93798
tests.rs                          4a62bc34865869e6

driving-simulator/crates/sim-core/
build.rs                          9712426fc0e0465d
src/lib.rs                        05ee9e4c31b0b1de
src/road.rs                       06566a618ede175d
src/route.rs                      ff7b276aebb2736a
src/street.rs                     ebd055373e484ef9
src/street_tests.rs               a1a02302e9f454ab
src/traffic.rs                    c73a0eb6b1001d95
src/traffic_map.rs                6d0c3ca2260b1b9e
src/traffic_tests.rs              72946774ea516e8b
src/snapshot.rs                   b230bcb72349bcbf
src/replay.rs                     8803f3c8afe3674d
tests/traffic_setup.rs            d99a9fed3f6429a8

driving-simulator/crates/sim-server/
tests/scenarios.rs                43cc2123af59c8f7
tests/traffic_choice.rs           596d4eb5a4e245c6
examples/contact_replay.rs        5d5957390793c2e6
examples/route_display.rs         61e467688b66ac12
src/scenario.rs                   73d6cdf27ebd06dc
src/bin/sim-headless.rs           bfef682dd824b23e

driving-simulator/crates/godot-bridge/src/
lib.rs                            30885a8b903979d5
streets.rs                        cd569c0c7c8999ff

driving-simulator/game/
streets.gd                        9637556578eb046e
tests/street_drawing.gd           9bb6415c5238af20
tests/route_display_queries.gd    7f61034a5a221698
tests/street_drawing.tscn         61d4b63e8545db0e
tests/zebra_follows_road.tscn     ae1fddcb24a61a5d
tests/picture_output.tscn         68efed5eba0036e2

.git/claude-handover-2026-12-06/sim-extra/T-2309/scripts/
f32.py                            be9527520e913339
f32b.py                           1ee96ccc4fcef036
highs.py                          0310f59641b6ef7f
verify.sh                         7af26d6f067721b4
```

[D-0098]: http://127.0.0.1:4400/decisions#D-0098
[D-0184]: http://127.0.0.1:4400/decisions#D-0184
[D-0188]: http://127.0.0.1:4400/decisions#D-0188
[T-2107]: http://127.0.0.1:4400/t/T-2107
[T-2179]: http://127.0.0.1:4400/t/T-2179
[T-2234]: http://127.0.0.1:4400/t/T-2234
[T-2236]: http://127.0.0.1:4400/t/T-2236
[T-2266]: http://127.0.0.1:4400/t/T-2266
[T-2306]: http://127.0.0.1:4400/t/T-2306
[T-2308]: http://127.0.0.1:4400/t/T-2308
[T-2309]: http://127.0.0.1:4400/t/T-2309
[T-2310]: http://127.0.0.1:4400/t/T-2310
[T-2311]: http://127.0.0.1:4400/t/T-2311
[T-2312]: http://127.0.0.1:4400/t/T-2312
[T-2313]: http://127.0.0.1:4400/t/T-2313
[T-2314]: http://127.0.0.1:4400/t/T-2314
[T-2315]: http://127.0.0.1:4400/t/T-2315
[T-2316]: http://127.0.0.1:4400/t/T-2316
[T-2317]: http://127.0.0.1:4400/t/T-2317
[T-2318]: http://127.0.0.1:4400/t/T-2318
[T-2319]: http://127.0.0.1:4400/t/T-2319
[T-2320]: http://127.0.0.1:4400/t/T-2320
[T-2321]: http://127.0.0.1:4400/t/T-2321
[T-2328]: http://127.0.0.1:4400/t/T-2328
[SPEC-sim-roads]: http://127.0.0.1:4400/specs/SPEC-sim-roads