# T-2309 plan 5

## What changed from plan 4

I accept all three disagreements in `project/reviews/T-2309/plan-4.answer.json:1`, and the change of scope requested by Claude.

| Finding | Resolution |
|---|---|
| Two stations for one intersection | One exact occurrence key and one `f64` station function for authored vertices, projections, cut witnesses and samples. Ownership uses the key. Raw intersection coordinates survive independently. §3 and §5. |
| Setup admits a world in which traffic cannot clear a junction | One distance traversal contract, one arithmetic implementation and the same stored origins for setup and running traffic. Include the 4,097-original failure at junctions and crossings. §6.4. |
| Reversal loses the finish zone across a genuine join | Match earlier visits on the final leg within the finish zone. Preserve the actual transition and the junction limit. Exercise the judge, guidance and restore. §6.3. |
| Missing evidence | Separate historical reproductions, independent design answers, pre-fold Rust tests and passing migrated tests. §8. |
| Graph experiment cannot be reproduced | Withdraw the previous operation counts. Specify and reproduce a replacement experiment, including the complete generator and counting convention. §8.3. |
| Incorrect interpretation of the neighbouring-lane failure | Correct the 20 m coordinate error, the 5 m premature completion, vehicle reference points and stopped tick. §6.3. |
| Bridge migration incomplete | Include fresh plans, branch counters, held progress and already-finished states. Keep the display convention open for an owner decision based on measured alternatives. §6.5. |
| Cost and safety risks | Separate mapping costs, loading costs, ordinary walk guarantees and shifted-paint state growth. Cover the tiny-cycle resource case explicitly. §7. |

The storage and query contracts are the subject of [T-2309]. Consumer implementations belong to their respective children. This design build leaves the current simulator's answers unchanged, including its demonstrated failures.

There is also a change in the checkout since plan 4. [T-2236] is done. Preserve its implemented cost gate and extend it when changing the walk.

## 1. Still needed

**Still needed, with part of the test infrastructure delivered.**

[Task T-2309][T-2309], `project/tasks/T-2309.md:5–30,59–67`, is a medium design task, in progress, with technical documentation pending and no linked specification. `project/work/T-2309.md:5–16` records four rounds without a build verdict.

[T-2328] corrected the grouped test cutter. `RN/transform.rs:204–359` now retains interior authored vertices, measures the materialized pieces, matches the occurrences of a cutter across neighbouring lanes and accepts a row together. The original task description's near-vertex deletion example predates this correction.

The outstanding problem remains visible in the code.

- `RN/transform.rs:9–33,35–201` creates additional geometry, changes lane identities and rewrites route distances. The correspondence is temporary.
- `RN/lib.rs:25–30,49–90,112–122,252–279` stores authored and artificial geometry in the same shapes.
- `RN/locate.rs:37–151,197–211,443–513` builds separate `f32` station arrays and uses their differences as geometric segment lengths.
- `RN/pack.rs:9–12,36–75` persists format 2 without correspondence.
- `RN/tests.rs:900–926` still carries an executable expected failure.
- The [system model], lines 190–216, requires subdivision independence, one distance walk and validated ownership. Its current rule 13 gap list names only the painter.

[D-0184], `project/decisions/D-0184.md:30,38–44,86–87`, settles the target and the interim treatment of failures.

**Evidence from this planning run.** On 2026-12-13, Darwin arm64, I decoded `D/local/worlds/district.network` independently and recomputed its FNV fingerprint. It is format 2, 12,598 bytes, a 12,581-byte body, fingerprint `c8d40bfd0edbb880`, 47 lanes and 62 connectors.

I ran the existing `D/target/debug/sim-headless` against each of the 38 sorted scenario files with `--check --worlds local/worlds`. All passed. SHA-256 over their concatenated standard output in that order was `a9482fc5df380c64c6221ec2445ae31c2785ecda459661c4662a4a7c40b1b2a8`.

This establishes a prebuilt baseline only. I made no checkout changes, built nothing, wrote no evidence files and used no network. The proposed implementation, new Rust regressions, timings and rendered checks remain outstanding.

Throughout this plan, `D` means `driving-simulator`, `RN`, `DG`, `SC`, `SP` and `GB` mean the respective `src` directories under `D/crates/{road-network,district-gen,sim-core,sim-protocol,godot-bridge}`, `SS` means `D/crates/sim-server`, and `G` means `D/game`.

## 2. Scope and boundaries

### 2.1 Deliverables

Each task receives its own reviewed plan and recorded `build` verdict before its first implementation edit. The review command for this plan is:

```sh
project-tracker/bin/plan-review T-2309 --plan <plan-5-file>
```

The reviewer archives the plan and answer. Record the actual verdict and any conditions in the work log. Another `revise` requires another planning round.

| Task | Its build lands |
|---|---|
| [T-2309] | The reviewed design, executable independent reference types and tests in the review evidence, recorded results, documentation, and the agreed interfaces with [T-2234] and [T-2107]. No production Rust, pack, protocol or game change. |
| [T-2310] | First the legacy Rust reproductions and measurement baselines. Then the production stored types, exact occurrence arithmetic, checked preparation, format 3, generator and transforms, validation, load-time fold, necessary caller migrations and regenerated pack. |
| [T-2311] | The consumer implementations of §6, including physical query ordering, shared traversal arithmetic, route and traffic corrections, recording compatibility and reviewed bridge changes. Absorb or require the corresponding structural fixes before acceptance. |
| [T-2312] | Marking runs, geometry ownership, cycle phase, read-only drawing data and rendered evidence, coordinated with [T-2179] and [T-2266]. |
| [T-2308] | Integrated evidence and closure of every interim subdivision exception. |

These assignments follow `project/tasks/T-2308.md:65–68`, `T-2310.md:63–67`, `T-2311.md:75–79` and `T-2312.md:66–69`.

[T-2306] owns the numerical discrepancy register. A passing fold alone cannot close a consumer defect.

### 2.2 Boundaries under [D-0098]

`project/decisions/D-0098.md:26–35` and the [module contracts], lines 37–48,112–143,182–230, apply throughout.

| Owner | Owns and supplies | Consumes |
|---|---|---|
| `road-network` | `Link`, `Point`, original geometry, `Location`, correspondence, checked storage, prepared stations, `RoadMap`, physical order, distance queries and read-only drawing facts | Authored records and bounded stored records |
| `district-gen` | Canonical road description, genuine changes and generated routes, construction of checked stored networks | Road-network's construction and station interfaces |
| `sim-core` | Vehicle matching state, route progress, judgement, faults, traffic decisions, snapshots | `Location`, `RoadMap`, original references and queries |
| `sim-core/traffic_map` | Immutable entry, crossing, exit, curve and priority tables | Road-network, `Profile`, `TrafficConfig`, `DT`. No running driver or physics dependencies |
| `sim-core/traffic_data` | Versioned traffic settings | `serde` and `toml` only |
| `sim-server`, `sim-protocol` | Translation of selected simulation state and deliberate wire contracts | Public simulation readings, protocol-owned types |
| `godot-bridge` | Cached route plan, conversion into drawing data, read-only answers and test counters | Simulation, protocol and server interfaces |
| Godot | Meshes, labels, display formatting and input | Bridge readings. No driving, progress, priority or fault decisions |

Keep the mapping private to road-network, initially in `mapping.rs` with its tests beside it. Apply the shared module size and directory rules as it grows. No new crate or dependency direction is necessary for the design.

A replacement map must reproduce the checked correspondence, original references, distance and geometric ownership contracts, deterministic query order, named refusals and drawing results. A replacement renderer needs only the drawing records, selected state and route answers.

The persistent migration is the road pack. Simulation state layouts change if the selected consumer design adds fields. Existing build and world safeguards reject incompatible recordings. A wire change requires an explicit protocol version change. No vehicle physics, input, real-world road data, profile authority or traffic policy migrates as part of this design.

## 3. One original line, one coordinate

### 3.1 Original records and correspondence

An original is a directed lane or junction path with its complete authored centre and tagged `Link`. Preserve every authored vertex in order, including repeated nonconsecutive coordinates.

A real change of speed, marking, street, direction, neighbour or connectivity remains authored. An artificial boundary supplies correspondence and creates no driving event.

The following are proposed road-network types. Their reference equivalents are the types built by [T-2309].

| Type | Contract |
|---|---|
| `Key { segment, parameter }` | Exact position in one original's travel order |
| `Occurrence { on, key }` | An original `Link` and its key |
| `Station` | Finite `f64` metres on that original |
| `PieceId(u32)` | Stored lane-piece identity, separate from `LaneId` |
| `Span { owner, from, to }` | Ordered keys on one original lane |
| `PathSpan` | Ordered keys nested under one original connector |
| `Sample` | Additional key, with no change to the authored vertices |
| `RawHit` | Cutter, authored segment occurrence, exact parameter and physical intersection point |
| `StoredSide` | Marking and complete boundary or neighbour facts |
| `Visit` | Original link, covered range, endpoint references and following transition |
| `Stored` | Checked, immutable wire representation |
| `PreparedLine` | Authored geometry, segment data and cumulative station array |
| `Checked` | Validated correspondence, folded network, prepared data and verified fingerprint |

The private decoder may hold unchecked records. No consumer gets a partly initialized `Network`, an empty lane centre or unchecked piece lookup.

Store one authored centre per lane and exactly one lane-facts record per piece. A connector retains its junction, control, turn, width, centre and logical identity. Artificial connector spans never multiply the logical movement.

### 3.2 Exactly one station calculation

The original points remain binary32. Treat each stored coordinate as its exact dyadic value when establishing an occurrence.

For each authored segment, in travel order, promote the endpoints to binary64 before subtraction. Use separate IEEE round-to-nearest, ties-to-even operations, without reassociation or fused multiply-add.

```text
S[0] = +0
e = B - A
g = sqrt(e.x * e.x + e.z * e.z)
S[i+1] = S[i] + g
```

Prepare the geometric direction from `e/g`. The station interval is `[S[i],S[i+1]]`. Compute and retain these records once during checked construction or load.

For an exact parameter `p/q` in `[0,1]`, specify **one** interpolation:

```text
station(i,p/q) = RN64(((q-p) * S[i] + p * S[i+1]) / q)
```

The expression inside `RN64` denotes the exact affine combination of the two stored binary64 values. Return the array entries directly at the endpoints. This is a specification of correct rounding, independent of how the implementation optimizes the common case.

All four producers use it.

1. An authored vertex uses its array entry.
2. A projection supplies the exact clamped ratio `dot(P−A,e)/dot(e,e)`.
3. A cutter supplies the exact intersection ratio `cross(C−A,D−C)/cross(e,D−C)`, with the other segment's parameter checked too.
4. A sample supplies `k/n`.

Never derive a cut station from the distance to a rounded intersection. Never sum sample or piece lengths to recover the original. Never reconstruct a station by projecting a previously rounded sample point.

`RN/locate.rs:61–73,197–211,443–513` and `RN/transform.rs:319–359,467–503,513–527` are the present competing calculations.

**Exact key representation.** Use a nonnegative reduced rational with a positive denominator and exact comparison. Canonicalize a segment's `t=1` to the following segment's `t=0`, except at the end of the line. Retain the incident segment separately where the tangent or a cutter witness needs it.

Binary64 division followed by equality of the resulting floats is insufficient for this key.

A bounded representation is possible. Scaling a finite binary32 coordinate by `2^149` gives an integer of fewer than 278 bits. Differences need at most 278 bits, and the dot and cross expressions fit within 557 magnitude bits. A 576-bit numerator and denominator suffice for these geometric ratios and ordinary integer samples, with double-width comparisons.

For metric-to-key conversion, use exact ratios of the supplied binary64 value and the stored station endpoints. A binary64 metre value may require a larger denominator. With `u32` vertex counts, finite binary32 coordinates and the stated summation, a 1,280-bit component bound covers this conversion, including subnormal inputs. Check the bound and intermediate widths in [T-2310]'s implementation review. Use bounded canonical encodings, checked arithmetic and a fast path for small operands. Benchmark exact projection before selecting a production arithmetic implementation or adding a dependency.

Integer operations here establish exact predicates and correctly round the single station expression. There is only one stored distance precision.

### 3.3 Domain, endpoints and local measurements

Require finite points, at least two vertices, positive geometric segment lengths, finite derived geometry and strictly increasing finite authored stations. Return a named error with the original and segment if the coordinate cannot represent the authored geometry.

Test the actual binary32 inputs for:

- `(0,0),(1024,0),(1024,0.00005),(1024,1)`, previously collapsed in binary32 station accumulation.
- A first segment of `1e−23` m, previously susceptible to squared-length underflow.
- Opposite extreme coordinates and a finite positive segment too small to advance an already large binary64 prefix.

The first two should survive station preparation in binary64. The last must either have usable derived geometry and resources or fail the corresponding named check. Keep geometry and resource refusals distinct.

A key is ordered by segment and exact parameter. For a piece `[a,b]`:

- `Owner::Start` uses `[a,b)`, except the final endpoint belongs to the last piece.
- `Owner::End` uses `(a,b]`, except zero belongs to the first piece.
- Require a strictly increasing key cover. Distinct keys never merge because their station values are equal or nearby.
- Additional samples can share a rounded station while retaining separate keys. A stored piece requiring a positive metric interval must also have `station(a)<station(b)` or receive an explicit `UnrepresentableSpan` refusal. This check is separate from point or geometry equality.
- A one-ULP metric interval is legal, including one whose physical endpoints round to the same binary32 point.

`to_local(Occurrence,Owner)` returns the piece, original occurrence, authoritative station and local `s−station(a)`. The inverse of this tagged result recovers the occurrence exactly. A bare metric request first selects its authored interval, with the appropriate endpoint convention, then uses the exact station ratio. A bare local scalar alone cannot recover lost rounding information. Expose a checked metric conversion for such requests and retain the key for identity-sensitive round trips.

Test distinct keys rounding to the same station on opposite sides of a boundary. The owner is decided exclusively from the keys.

A historical local conversion in plan 4, lines 156–165, went from `49.78693771362305` to `49.78694152832031` m. Keep that example as evidence against driving from a local round trip.

### 3.4 Projection contract

`Location` stays a road-network type. The simulation saves it in `SC/road.rs:10–33`. Preserve its original link, authoritative station, direction, signed offset and sufficient occurrence identity for the consumer's comparisons.

Use the actual authored segment for projection, endpoint classification and the geometric direction. A geometrically exact hit returns the authored endpoint directly. Retain an endpoint flag independent of station rounding.

Keep the existing geometric policies at `RN/locate.rs:29–34,373–513`:

- Project the complete original.
- At a joined plain endpoint the later lane owns the point.
- Outside a bend use the bisector, including a bend inside one original.
- Preserve the signed-side and direction preferences.
- At an interior vertex, `point_at` retains its incoming-tangent convention. Projection can select the other incident tangent under the bend rule.

`point_at` obtains its fraction from the stored authored interval and interpolates its original segment, returning a binary32 point at the public point boundary. Borrow vertex stations for overlays and painting.

Keep the current binary32 signed lateral-distance predicate as a separately tested geometric calculation on the original segment. Its projection residual may use the prepared unit vector and the local displacement from the authoritative station. It must never supply another longitudinal station or determine artificial piece ownership. Return zero offset for an exact on-segment hit. Compare the width and owner fixtures in §8 before accepting a change to this predicate.

At `(0,0)→(1024,0)→(1024,0.1)`, require the exact unjoined endpoint, tangent `(0,1)`, zero offset and no past-end result. Today's tangent magnitude is about `1.00024426`. Test both incident sides, joined and unjoined lanes and connectors.

I computed connector 16's proposed final station as `15.925372801269447` m from this district's authored vertices. Test every district vertex by occurrence. This replaces plan 4's binary32 target for that endpoint.

### 3.5 Tolerance

For equivalent subdivisions of the same accepted originals, require **zero tolerance** for station bits, directions, offsets, returned physical points and the decisions derived from them. Compare equivalent originals under the supplied bijection.

The single station interpolation is correctly rounded to binary64, at most half the spacing of adjacent representable values in the applicable rounding interval. Test this against exact rational arithmetic, including ties, exponent transitions and subnormals. This bounds the interpolation relative to the stored endpoints. It makes no claim of a universal metre bound against a mathematical polyline of arbitrary size.

Any separate continuous comparison allowance requires a documented domain of coordinates, segment count, lengths, measurement algorithm and demonstrated bound in the relevant units before adoption. None is requested here.

`JOIN_M`, vehicle clearances and other physical model thresholds remain explicit model rules. They confer no numerical comparison waiver.

## 4. Validation, fold and transforms

### 4.1 Equivalence

Two subdivisions correspond when an independently established bijection preserves:

- The original directed vertices and every genuine transition.
- Width, road kind, optional limit, street, no-entry and both complete sides.
- Original connectivity, turns, controls, junctions, conflicts, plans, signs, zones, bays, crossings and areas.
- Route visit order, transition identity and original endpoint occurrences.
- Meaningful ordering, including ordered turn decisions.

Piece counts, piece identities, additional corresponding samples and their references may differ.

Test three classes separately. Repartition and renumber pieces. Renumber originals and remap every reference using a supplied bijection. Independently author another geometry, including a dense curve, and validate it without claiming subdivision equivalence.

Compare every stored record against independent expected original records before comparing the serialized folded `Network` with the expected `Network` using postcard. Also compare physical answers. A valid description of a different road may pass structural validation and fail equivalence.

Mutate a vertex, a marking, a real edge and a route visit independently. Each must invalidate the appropriate comparison even if two implementations of the fold agree.

### 4.2 Validate before discarding information

`RN/lib.rs:281–374,432–466,499–741` provides the current starting checks.

| Check | Required acceptance and refusal |
|---|---|
| Shape | Representable counts, exact vector correspondence, one facts record per lane span, nonempty original covers, typed references in range before every dereference. |
| Coverage | Each lane and connector starts at its first key and ends at its last. Every interval is forward, finite and in bounds. Exact adjacent keys, supplied travel order, no gap, overlap or duplicate interval. |
| Artificial chain | One chain per original, inverse predecessor and successor links, every piece visited once, no branch, orphan, foreign edge or internal cycle. A declared real last-to-first return is legal. |
| Facts | Complete equality of normalized attributes throughout a lane. Distinguish `Kerb`, `Median` and neighbour, including `same_direction` and the line. Preserve differing facing markings. |
| Connectivity | Genuine links leave the last piece and arrive at the first. Connector endpoints and stop lines name the correct pieces. Preserve reciprocal references, junction ownership and conflicts, approach controls and signal groups. |
| Attached objects | Validate sign and bay ownership, crossing alignment and orientation, polygon and signal facts. Deduplicate crossing references by first original occurrence. Preserve the 5 cm connection and 12 m sign/bay checks. |
| Samples | Canonical finite keys, ordered inside their original. Coalesce only identical occurrence roles. No added sample can replace an authored vertex. |
| Routes | Validate both endpoint types, ranges, ordered covers, genuine transitions and lateral correspondence under §5.2 before folding. |

Include the single-interval leading gap `[next_up(0),L]` on each original kind, wrong final endpoint, reversed interval, noncanonical ratio, zero denominator, bad segment, hidden limit change, `Kerb`/`Median` substitution, unequal vectors and invalid indices in each chain direction.

Run direct `Network::check` through an identity subdivision. Check stored and decoded forms through the same applicable invariants. Test invalid encoded bodies **with a recomputed correct fingerprint**.

The checked constructor prepares the original lines, validates their correspondence against those arrays, folds and transfers the arrays to `RoadMap`. Avoid the existing generator pattern of building and discarding a complete map before another construction (`DG/lib.rs:188–201`).

The fold moves each centre once into an original `Lane` or `Connector`, restores original references and meaningful ordering, and removes artificial connectivity. Keep the compact interval and sample indexes available for inspection and drawing.

### 4.3 Grouped cutting and neighbours

Preserve the behaviour delivered in [T-2328], `RN/transform.rs:204–359,365–400`.

For each requested cutter:

1. Establish orientation parity over its reciprocal beside component. Use a canonical physical orientation, independent of lane numbering.
2. Find every intersection on every member in authored order. Use the exact parameter in §3. Coalesce adjacent segment reports of a shared vertex. Keep genuinely repeated occurrences.
3. Reverse an opposing list. Require equal occurrence counts and zip the **complete** lists before filtering.
4. Keep a row only when it is strictly interior and ordered on every member, survives the skew check and leaves both pieces long enough on every member.
5. Check the actual materialized geometry from the retained raw endpoints and strictly interior authored vertices as well as the station interval. This physical minimum audit does not produce driving distances.
6. Assign neighbours by corresponding ordinal, reversed where necessary.

Use the default 0.5 m minimum from `RN/transform.rs:465`. Explicit supplied subdivisions have no cutter minimum.

There are two wire forms.

| Form | Validated meaning |
|---|---|
| `LineWide(LaneId)` | General reciprocal original neighbours with orientation. Unequal piece counts and multisegment originals are legal. No paired-piece claim. |
| `CertifiedPair(PieceId)` | A whole reciprocal component of **single-authored-segment** originals, with a unique intersection on each member for each retained common row. |

Require uniform certification mode, complete component membership, the common minimum, ordered cutter rows, a witness per participating member per boundary, correct raw point and key, reciprocal piece references, orientation and ordinal. Reject missing or extra witnesses, nonunique intersections and any certified multisegment member. Never silently downgrade a certificate.

General cutter-created pieces retain their own indexed raw witnesses. Validate these locally. The complete repeated-occurrence proof remains an offline transform test. A loader must not search every original segment for every supplied witness.

**Repeated visits.** Retain the plan 3 review fixture exactly.

```text
A = [(-10,0),(10,0),(10,10),(-10,10),(-10,20),(10,20)]
B = [(-10,3),(7,3),(7,7),(-13,7),(-13,23),(10,23)]
cut = [(0,-5),(0,30)]
```

The corresponding station pairs are `(10,10),(40,28),(70,70)`. Locally authentic A10 and B70 cannot prove correspondence. Exercise a minimum that drops rows. Require the complete matching from the transform, valid line-wide round trips and refusal of the false certificate, including a correctly fingerprinted body. Even a correct multisegment pairing is outside the certified representation.

**District witness.** Preserve `DG/tests.rs:509–557`, seed `0x5EED_2280`, 240 cutters, cut 237. Lanes 37 and 38 share raw `x=−51.99472427368164`. Today's station reconstruction gives `−51.994720458984375` and `−51.99472427368164`. Assert the raw common x before and after decoding.

**Repeated operations.** An editing operation retains its complete requested cut set, rejected candidates included, and common minimum. Recompute from the deduplicated union in canonical physical order. Serialization retains accepted boundaries. Subsequent subdivision of a loaded partition preserves existing boundaries. Reoptimizing with previously rejected candidates requires the editing history.

### 4.4 Densification

For each authored segment use `n=max(1,ceil(g/step))` on the prepared geometric length, with a finite positive step, checked count, output limit and allocation preflight. Use the exact keys `k/n` for `1≤k<n`. Merge ordered sample and cut roles by key.

Test repeated densification, repeated cuts, permuted candidate order, cut-then-densify and densify-then-cut. Preserve all originals and compare the complete key and role sets.

Retain seed 39 and the skew case at `RN/tests.rs:626–713`. Retain all twelve seeds from `0x5EED_2280` in steps of two, counts 60, 240 and 600, and both transform orders. Keep the full quiet-route comparison at `SS/tests/scenarios.rs:511–589`.

## 5. Worked coordinates

### 5.1 Lane, path and coincident occurrences

Construct a complete checked network with the following originals, reciprocal connections, a valid junction, an adjoining lane and a crossing.

| Original | Authored points | Stations, m | Facts |
|---|---|---|---|
| A | `(0,0)→(800,600)` | `0,1000` | 50 km/h, broken boundary |
| B | `(800,600)→(800,700)` | `0,100` | 30 km/h, solid boundary |
| J | `(800,700)→(800,703)→(804,706)` | `0,3,8` | Left turn from B to C |
| C | `(804,706)→(904,706)` | `0,100` | Departure |

The route `[A,B,J,C]` starts at A20 and ends at C50. The junction instruction is `1000−20+100 = 1080` m ahead, excluding J.

On A, use cutters perpendicular to travel through stations 251, 370 and 370.25. For the exact fixtures use:

```text
251       (202,149)         → (199,153)
370       (299,218)         → (293,226)
370.25    (299.125,218.25)  → (293.125,226.25)
```

These satisfy `4x+3z=5s`. Extend along the same cutter when necessary to cover a neighbouring lane.

With minimum 0.1 m, A's intervals are `[0,251]`, `[251,370]`, `[370,370.25]`, `[370.25,1000]`. Only the last has the real successor B. With minimum 0.5 m the two close cuts cannot both survive. At 370 the forward owner starts at local zero and the end owner ends at local 119. A370.5 is local 0.25 on the final piece in the fine partition.

At 1 m sampling A has additional keys `k/1000`, giving stations 1 through 999 exactly. Samples 251 and 370 share the exact corresponding cutter keys.

Retain the historical cutters separately. In this run I found that the old `(208,141)→(193.60000610351562,160.20001220703125)` cutter actually has `t=197394487/786432200`, station `251.00000610351407` m. Its rounded physical intersection equals that of the exact 251 m cutter. The two keys remain distinct. The historical close cutter in `plan-4.md:194–198` gives `370.2499816894562` m under exact intersection, versus the previous `370.2499694824219` m. Preserve the measured legacy results without using them as new expected station bits.

On J, cut at the authored vertex `(800,703)` and across `x=802` at `(802,704.5)`. Require intervals `[0,3],[3,5.5],[5.5,8]`. J4 is local 1 on the middle interval, J6 local 0.5 on the last. Assert both ownership conventions at 3 and 5.5, and the outer endpoints.

J's complete station union at 1 m sampling is `0,1,2,3,4,5,5.5,6,7,8`. Retain one authored vertex at 3. J5.5 projects with zero offset. `point_at(J,4)` returns `(800.7999877929688,703.5999755859375)` at binary32 point precision.

Check one `paths_ahead` result for J at 1080, the left instruction, and the independently calculated curve radius and speed from J0, J4 and J8. With lateral acceleration 2, the expected speed is approximately `3.328742956` m/s (`SC/traffic_map.rs:340–364`, `D/data/traffic/default.toml:52`).

Keep A and B distinct. Reject a limit or marking invented inside an artificial piece. Preserve the original neighbour under a one-lane explicit subdivision. Normalize a crossing naming several pieces.

**Round 4 finding 1.** Test each geometry below as both a lane and a connector.

| End from `(0,0)` | Exact hit at `t=3/4` | Sample | Plan 4 projection / cutter bits, binary32 | New station bits, binary64 |
|---|---|---|---|---|
| `(6,23)` | `(4.5,17.25)` | 18 of 24 | `418e9e4d / 418e9e4e` | `4031d3c9b3d77f00` |
| `(5,71)` | `(3.75,53.25)` | 54 of 72 | `4255870c / 4255870b` | `404ab0e168cbf6fc` |

Use horizontal cutters through the exact hits. Require one occurrence with projection, cut and sample roles, and identical bits from every producer. At the hit, a start belongs to the second piece at zero, an end to the first at its length. Test each immediate neighbouring key, both orders, repetition and a correctly fingerprinted round trip.

The table describes the rejected plan's formulas. Today's `nearest` calculation differs again. Record its actual legacy output separately.

### 5.2 Visits and lateral transitions

`RN/lib.rs:499–510,690–733` currently accepts more than the generator intends. Use a shared route validator for generated, direct and decoded records.

Require a nonempty route, first and last links both lanes, in-range endpoint occurrences and positive forward progress for a single visit. This last condition is a new whole-line restriction. Validate compact first and last covered-piece references against the original ordinals. Check explicitly expanded covers where supplied.

Classify each transition once.

- A declared real end link takes precedence, including a genuine return to the same original.
- A connector must have the stated incoming and outgoing original.
- A lateral transition requires reciprocal same-direction neighbours, a proved forward longitudinal correspondence and permissive departure-facing markings throughout the crossed sides.

For the generated straight lanes, derive the shared directed axis and corresponding coverage from the authored geometry (`DG/lanes.rs:279–344`). Intersect the lateral coverage with route start, end and genuine-transition constraints. Reserve `MOVE_OVER_M=20` m per move, in route order, without backwards or overlapping windows. Preserve the latest eligible stretch rule at `DG/extras.rs:611–719`. Replace its independent length calculations at `:576–608,680–691` with the shared preparation.

For more general lateral geometry require explicit validated monotone correspondence. Refuse an unsupported move by name. Unequal neighbouring coverage remains legal on the road.

**Example.** Parallel 60 m lanes have artificial cuts at 20 and 40 on A and at 25 on B. A10→B50 has shared travel `[10,50]`. Draw the move over `[20,40]`, reaching B50 after 40 m. Preserve two visits. Expand the first cover to three pieces and the second to two without counting the lateral stretch twice.

Reject A30→B10, equal endpoints, insufficient shared room, a prohibited move, omitted correspondence and impossible successive moves. Test route starts and ends exactly at cuts.

Retain `[R,R]` as two visits on a genuine declared return. This establishes representation and validation. Scored multi-lap progression needs its own defined semantics.

### 5.3 Repeated-vertex cycle

Use [T-2312], `project/tasks/T-2312.md:69`.

| Original | Vertices | Length |
|---|---|---:|
| L1 | `(0,0),(15,−8),(15,0)` | 25 |
| L2 | `(15,0),(0,0),(15,8)` | 32 |
| L3 | `(15,8),(0,8),(0,0)` | 23 |

Cut at binary32 `x=0.00005`, across `z=−1…1`. The proposed stations are approximately `0.0000566666652` on L1 and `14.9999500000013`, `15.0000566666652` on L2.

At minimum 0.5 m only the first L2 hit survives. At `0.00001` m all three survive. The tiny L2 interval retains its authored vertex at 15. Test both minima, repeated operations and permutations.

The binary32 query `(1.5,0.8)` projects to L2 at approximately `16.70000000561` m with the new calculation. The canonical cycle origin in §6.6 gives phase approximately `1.70000000561` m and paint. Preserve the earlier `5.69991` m gap as a historical reproduction.

### 5.4 City and lane-change pilot

[T-2234], `project/tasks/T-2234.md:62–66`, `project/work/T-2234.md:5–9` and `D/city-plan.md:111–143`, needs an oriented coordinate for independent height, width and border profiles. Supply `(Link,Key,Station)`, point, tangent, signed offset and borrowed vertex stations. A future common road reference line must map explicitly to those coordinates.

Levels, stacked roads, curved cross-sections and visibility remain city-design decisions.

[D-0188], `project/decisions/D-0188.md:64–70`, fixes the lane-change direction. `project/work/T-2107.md:35–39` retains the pilot and waits for this series.

I decoded these northbound district runs in this session.

| Run coordinate `u`, m | Left, `x=1.625` | Right, `x=4.875` |
|---|---|---|
| `0≤u<40` | Lane 20, `s=u` | Lane 21, `s=u` |
| `40≤u≤85.125` | Lane 22, `s=u−40` | Lane 23, `s=u−40` |

Both follow `z=−408.25−u`. The inner marking stays broken. The 40 m join is genuine. Connector 16 turns left from 22, 14 goes straight from 22 and 15 goes straight from 23.

Supply ordered original ranges and their checked run prefixes. At `u=40` the forward owners are 22/23 at zero and the end owners are 20/21 at 40.

A 4.5 m vehicle centred at `u=39.75` covers `[37.5,42]`, hence `[37.5,40]` and `[0,2]` on the two originals. Its nose is **43.125 m** from the junction. Test the player, corresponding traffic car and coverage on both runs during a change.

The 5 cm physical join allowance adds no hidden distance. The pilot has coincident join endpoints. Displaced joins need a validated cross-section and continuous clearance envelope before a place can use them. An artificial short piece cannot change eligibility.

[T-2311] supplies these coordinates and conversion fixtures. [T-2107] owns place storage and placement, its traffic index, admission, movement, interacting places, safe gaps until rear clearance, blocked fallback and restore. Its district and grid pilot must prove the intended turn and finite fallback, independence from storage and arrival order, no swaps, overtaking or overlap, and measured attempts, completions and misses with 100, 500 and 2,000 vehicles.

Pilot planning resumes against the interface when [T-2311] lands. The registered dependency on [T-2308] remains.

## 6. Consumer contracts and required tests

These are acceptance contracts for the implementation children. Their plans choose and review the consumer algorithms.

### 6.1 Location and physical order

Prepare ranks from complete finite original geometry. Normalize signed zero for comparison and compare complete keys for equality. IDs and insertion order never decide a physical tie.

| Query | Contract and independent test |
|---|---|
| `length`, `vertex_stations`, `point_at`, `project` | §3 arrays, §5 A and J, endpoints, repeated vertices, geometric directions, global/local conversion |
| `locate_lane`, `locate_connector`, `locate_on` | Whole original, band and beyond-end semantics from `RN/locate.rs:215–246,373–513`. Preserve bend and signed-side rules. Compare grid and full search. |
| `locate_along`, `run_around` | Independent shortest reach in each direction, strict reach for expansion, one result per physical lane. Exercise the asymmetric fork in §8.2. |
| `on_carriageway`, `junction_at` | Original bands and actual areas. Rank overlapping junction candidates by canonical polygon geometry, including rotation and winding normalization. Test pavement, training ground, median, bays and junctions. |
| `plan_of`, lights, limits and controls | Same original ownership, first applicable authored signal plan and tick results. Test amber, red-amber, signed limits and actual changes. |
| `paths_ahead`, `stop_lines_ahead` | §6.2. Ordered results, including the full inclusive horizon. |
| Street labels | Longest original lane, then directed geometry. Empty street gives zero. Verify the bridge and actual map-layer transform. |

Extend the existing location key `(absolute offset, signed-side preference, direction)` with the complete directed original centre sequence in lexicographic `(x,z)` order. For repeated occurrences on one line apply the bend rule, then earliest occurrence.

For equally distant paths use entry point, descending squared end displacement, directed geometry and incoming/outgoing geometries. For stop lines use the canonical endpoint pair and carrier geometry. Resolve equal entry starts by complete lane geometry while retaining meaningful authored movement order.

**Ambiguous originals.** During setup group equal complete keys by sorting and comparing adjacent records. Where genuinely indistinguishable original owners would make a consequential single choice impossible, return `AmbiguousOriginal` with the conflicting records before making a drivable map. Keep checked storage and the drawing view available, including reciprocal coincident centres.

Test coincident originals with different controls, turns, limits and routes. Distinct artificial pieces never trigger this gate. Multi-result queries preserve each logical item, with equal physical groups compared as multisets under the bijection.

### 6.2 Distance walks and faults

`RN/locate.rs:267–292` still shares first-visit state across directions. `:294–369,538–610,650–741` now implements [T-2236]'s nearest-lane-end walk with a radix set. Its order still uses indices.

The contract for [T-2311] is one shared `ahead` traversal for paint and paths, original distances, shortest qualifying results, inclusive horizon and physical order. Keep the ordinary reachable-link cost guarantee. Maintain the strict expansion convention of `run_around` separately.

Process the source's remaining distance as a partial visit. Permit a real return, including to a starting connector. Do not lose a qualifying painted line because a shorter arrival puts its signed paint behind the source. Stop propagation correctly even when adding a positive length makes no binary64 progress.

**Mandatory shifted-paint fixtures.**

- Let `d=1/128`. Start `d` before `(0,0)`. Reach `(d,0)` directly or via `(0,2d),(d,2d)`, then take two further eastbound originals each of length `d`. The final paint is at `x=−2d`, a legal `−5d` shift. The two paint distances are `−d` and `3d`. The first query with horizon `3/128` must return the line once at `3/128`. Immediately below it, none. Immediately above it, the same result.
- Add a return of length `d` and then `d/4` at the merge. The nearest eligible paint at zero requires one and four laps respectively.
- On `RN/tests.rs:947–1086`'s ring, move lane 0's paint 0.03125 m before its end. At station 49.984375 the initial occurrence is behind. The next is `356.984375` m ahead. Exercise equality and both sides.
- Test the original positive and negative shifts at `RN/tests.rs:813–841`, equal arrivals, no-progress additions, branch permutations and multiple merges.

A single minimum arrival per original cannot satisfy the first case. §8.3 retains the small finite-state reference as evidence. [T-2311]'s reviewed solution must establish the binary64 arithmetic and pruning rules, correctness, termination and exceptional-state cost. Do not transplant binary32 inverse thresholds from plan 4.

Replace the lower-index API comments and corresponding ring assertions at `RN/locate.rs:294–329` and `RN/tests.rs:1048–1110` together.

`SC/street.rs:194–235,291–352,581–667,757–789` must retain one `lane_under` decision and the same approach-line walk. Rank remeasured qualified paint by distance and physical order. For passage prefer an exact outgoing lane, then its plain run, then its same-direction family, with path geometry within each class. Retain `turn_between` only when no path qualifies.

Seed two paths with equal entry and exit, equal controls and distinct turns. Give the left path the earlier intermediate geometry. Swap and remap connectors, junction membership and conflicts. With no observation or signal and a pending conditional red in a right-hand profile, require the same dated `RedLight`, `ObservationTurning`, `SignalTurning` and no `WrongLaneForTurn`. Check actual order, place and tick. Include observed/signalled, straight, kerb-turn and absent-turn controls.

### 6.3 Route progress, guidance and finish

`SC/route.rs:76–255,257–392` currently advances from the saved step, assumes neighbouring stations are interchangeable and measures drawing distances separately. `SC/judge.rs:773–796` consumes the matched lane's raw station and recreates the plan during evaluation.

Prepare immutable visit data at setup and restore. A shared Rust operation resolves the judged outline midpoint into:

```text
OnVisit { visit, occurrence, station }
PastEnd { visit, overrun }
Off
Hold
```

Keep an actual visit index, preserving genuine transition identity. No progress decision uses a piece index.

For every neighbouring match, including plain continuations beyond the end, require a common longitudinal cross-section through every traversed reciprocal same-direction neighbour. Derive it from the directed axis and extents on straight parallel originals. For other shapes require a validated monotone correspondence. Check coverage before clamping. Convert into the **target** original's coordinate.

Preserve whole-original membership before the drawn start and after the drawn end. Off every lane or inside a junction, hold progress and the previous off-route indication. On a nonmatching lane, report `Off`.

Keep the first eligible forward visit and the existing search limit of two junctions. Keep every eligible plain continuation after the final original, measured from the actual route end by shortest distance. Count lateral stretches once. A continuation beginning in the finish zone may still be matched beyond the zone.

**Reversal across a real join.** Prepare the preceding route visits on the final leg whose travel overlaps the last 15 m before its endpoint, walking backwards over the validated visit sequence and clipping lateral stretches once. Stop at the last required junction or the beginning of the route. Bound work by the finite visit sequence, even with repeated links.

Once the saved progress has reached that leg, allow an earlier eligible visit in this suffix to match the car's actual occurrence when forward matching misses it. Resolve repeated candidates by actual visit order relative to saved progress. Restore the earlier visit and compute its remaining distance through the real transitions. Do not traverse an arbitrary predecessor graph or cross a junction backwards. Do not use this recovery to reach a leg whose required junction has not been passed.

Require the actual judge to finish only when stopped, no required junction remains and the magnitude of signed remaining distance is at most 15 m. Presentation may clamp a negative distance to zero.

Test the following independently.

1. [T-2316] and [T-2317] in §8.2.
2. **Round 4 finding 3.** A eastbound from `x=0…60`, B from `60…120`, genuine limit change at 60, end B5. Advance to B25 without stopping, reverse and stand at A55. The old forward search from B returns `Off`. Require visit A, on route, `route.end`, 10 m remaining and completion at the first stopped tick. Approaching A55 directly gives the same answer. Test A50, its predecessor and successor, the real join, B20 and both neighbours. Add an outstanding junction, an unrelated predecessor, a branch, a hold and restore before and after reversal.
3. **Unequal origins.** A `(0,0)→(60,0)`, reciprocal B `(−20,3)→(60,3)`, single visit A10→A50. At `x=−1` there is no shared coverage. At 0, 30, 35, 50 and 60 require remaining distances 50, 20, 15, 0 and −10 m respectively. The stopped car qualifies at 35 through 60.
4. Continue A→C `(60,0)→(90,0)` and B→D `(60.03125,3)→(90,3)`. At `x=65`, D4.96875 corresponds to C5. Overrun is `10+5=15`. Require completion at rest, and exclusion at the next representable x above 65. Test unequal extents, a shorter middle neighbour and a disjoint continuation.

**Correction to plan 4 §5.3.** At `x=30`, B50 was consumed as A50. The station error is 20 m. The car is 5 m short of the near edge of the permitted zone. Use a balanced vehicle with symmetric longitudinal shape and equal axle load shares, so centre of mass and outline midpoint both lie at x=30. The current bridge reads exactly 20 m there while the judge can finish incorrectly.

Then use the actual sedan. `D/data/vehicles/sedan.toml:32–38,59,76–78` and `SC/vehicle/params.rs:497–502,524–529` give an outline midpoint about 0.27 m behind the centre of mass. With the midpoint at 30 the idealized axis-aligned centre-of-mass reading is about 19.73 m. With the centre of mass at 30 the midpoint reading is about 20.27 m. The corresponding binary32 coordinate calculation in this run gives `19.729999542236328` and `20.270000457763672` m. Measure the actual simulated readings separately.

`SC/judge.rs:362–377,598–631,648,773–796`, `SC/rules.rs:307–309` and `D/data/rules/presets/default.toml:28` require 0.5 s of rest at 60 Hz. Start with a moving tick so the rest counter is zero. Assert no completion through the first 29 consecutive resting ticks. Check the 30th, its exact simulation tick and all later readings. Suppress unrelated terminating faults in these fixtures through valid inputs.

Overlay construction clips ordered authored visits and uses borrowed station arrays and `point_at`. Preserve the exact final clip after lateral movement. Replace unbounded backward drawing searches. Test the genuine fork at `z=29`, the first tick at 0.15 m past a 0.02 m endpoint, and the current one-junction success and two-junction refusal at `SC/route.rs:438–566`.

### 6.4 Traffic

The setup-to-runtime contract is mandatory for [T-2311].

`SC/traffic_map.rs:397–493` currently projects crossings separately and narrows the walk and horizon. `SC/traffic.rs:1043–1062,1685–1716,1777–1866` uses other origins and sums.

**Shared arithmetic.** Store each crossing's projected near and far occurrence once, in the traffic map, with its original and authoritative stations. For a combined crossing retain the actual first and last edges. A junction's clearance origin is the start of its departure lane. A crossing's clearance origin is its far edge.

Road-network exposes a shared distance cursor over prepared original lengths. Initialize at the specified occurrence. The distance to the end of its first link is `L−s`. Append each subsequent original length in travel order, with one binary64 addition per link. Distances to intermediate targets use the same cursor and target station. No independent sums, narrowed horizons or global prefix subtraction.

`paths_ahead` uses this cursor over branches. `room_after` and `free_beyond` use it on the driver's selected route from the same origin. The crossing test must rebase the traversal at the actual far edge, replacing the clearance comparison against an independently accumulated `d_out+need`. Retain the near-edge and occupied-span checks.

An empty-route clearance comparison for a particular path consequently uses identical bits in setup and runtime. Since lengths are nonnegative and addition is monotone, the shortest qualifying setup path cannot be longer than a driver's corresponding path. Setup considers every branch.

Preserve the conservative setup test `d≤longest+largest_gap+0.001` while retaining its current discrete acceptance and message tests. The extra millimetre is no longer the proof of agreement between sums. Document it as an existing conservative setup reserve. A change to this policy requires a separately reviewed change to the affected expectations. Keep the running junction equality and crossing equality rules, queues, occupants, `through` and `may_stop_any_time`. Signals and priority retain their existing treatment.

**Round 4 finding 2.** One 8 m vehicle kind, fixed 2 m gap. After a junction use a first original of length `8.001220703125` ending at zero, then 4,096 genuine straight originals of length `0.00048792362213134766`, with alternating attributes, then a stop-controlled connector. Preserve the actual original vertices and links.

| Measurement | Metres |
|---|---:|
| Historical setup sum | 10.001220703125 |
| Historical running sum | 9.999755859375 |
| Difference | 0.00146484375 |
| Required shared result | 9.999755859375 |

I reproduced these sums independently. The proposed result's binary64 bits are `4023ffe000000000`. The first divergent verdict is the setup check against 10.001 m. The world must be refused.

Repeat with a crossing ending at the same origin, an interior far edge, genuine short originals, artificial partitions and mixed forms. Exercise the actual runtime clearance predicate independently of the expected setup refusal. Include the existing six-metre vehicle and two-metre gap at exactly eight metres after a crossing (`D/crates/sim-core/tests/traffic_setup.rs:348–363`), threshold neighbours, branching, queues, green, red and priority controls. No safety assertion may be relaxed.

**Other traffic queries.**

- `SC/traffic.rs:1391–1432,1988–2036` must terminate over plain continuations on every accepted graph. Find the shortest first junction per reachable approach, and the nearest eligible occupied rear on all entry branches, including the first lane. Test the inclusive entry horizon and negative rears across joins.
- A 10 m entry feeding `(0,0)→(0,1e−18)→(0,0)` gives an original return of about `2.00000009162741e−18` m. Adding it to 2.75 or 10 does not advance binary64. Guard the **legacy test** against hanging. Require finite visits, no approach when none exists and desired-speed entry when empty. Include a reachable junction, occupant and a one-ULP artificial span.
- Measure the player's and traffic vehicles' entire occupied extents across genuine joins. Never clamp the nose or rear to the centre's current lane. Retain footprint separation, sibling-path following, hard clearance, arrival order and conflicts.
- `SC/traffic_map.rs:140–194` and `SC/traffic.rs:1873–1895` remain the priority authority. With equal controls test `(0,1)` against normalized `(0.6999,0.71424085)`. The erroneous scaled tangent crosses 0.7. Exercise equality and both sides of the actual strict crossing and oncoming predicates.
- Keep the desired-speed-change guard and independent anticipation and admission tests in §8.2. Keep the fixed tick, keyed draws, common initial snapshot and existing traffic settings.

### 6.5 Bridge and recording contract

`SC/lib.rs:273–274,425–432,595–601` uses the outline midpoint for the road match. `GB/lib.rs:1121–1143` supplies the centre of mass to `GB/streets.rs:124–155`.

The judge remains authoritative for progress and completion. The bridge consumes the selected state's route position. It cannot infer new progress from the displayed car or advance the timeline.

I propose a reviewed simulation reading carrying the resolved visit and coordinate or overrun, with held and finished states represented explicitly enough to reproduce the selected state. Cache immutable plans independently of saved progress. Validate variants, visit bounds, station ranges, world identity and consistency during restore. Initialize from the actual starting state without judging a synthetic tick.

`SC/judge.rs:131–135,181–186,207–211,246–251,330–343,362–364` requires particular care. The judge returns immediately once finished. Persist the final resolved reading at completion. Later frames must use that saved answer. A held state retains the preceding progress and off-route mark. Keep lane-end fallback for a held location without a usable projection, subject to the reviewed display convention.

**Open UX decision.** Measure both alternatives before adopting a visible change.

1. Preserve the current centre-of-mass display where the selected visit can be projected, with the existing lane-end fallback.
2. Display the judged midpoint's resolved coordinate, including the genuine-join and neighbouring conversions.

Collect per-tick key, raw distance bits, displayed text, first difference, count and maximum difference on both recorded route drives, the off-route and cut drives, the balanced fixture and the sedan. Separate corrections to wrong progress from changes on otherwise unaffected drives. Present those results to the owner in a decision brief. This plan does not choose between the display conventions.

If the reviewed transport changes `SP/lib.rs:368–390,451–457,671–674`, use a protocol-owned type, checked step conversion at `SS/src/convert.rs:208–211` and the next free protocol version, currently 14 after 13 (`SP/codec.rs:8–19,50–57`). Test round trips, trailing bytes, bad positions, incompatible versions, restart, replay, seek and take-over. No implicit wire change.

**Migrate the test-support reference too.** `GB/route_work.rs:13–60,63–132` currently compares a fresh plan's centre-of-mass calculation against the cached answer. Its replacement must:

- Build an uncounted fresh plan and independently calculate the expected answer using the approved convention and the supplied selected-state facts.
- Exercise ordinary visits, neighbouring matches, past-end, held with and without a location, previously off-route holds, completed and already-completed states, invalid steps, no plan and all absent-state branches.
- Keep `plans` independent of query counts. Keep mutually exclusive query outcomes. Count held and finished answers explicitly as subsets of answered where applicable, and retain `beyond_lane` for the actual fallback. An off-route answer is still `route.off`, −1 and an absent answer remains empty, −1.
- Preserve the original `60 × steps + 4` sweep and its old branch accounting as a compatibility group. Give added state cases separate exact expected counts. Update `G/tests/route_display_queries.gd:18,245,476–485,573–579,771–777` alongside the counters and compare raw bits.

Retain [T-2280], `project/tasks/T-2280.md:102–106`: one plan per active road/route, one `route_next` per newly drawn state, no extra query on an unchanged pause or refusal. Keep the individual getters and the ordinary trace comparison. Verify the selected replay state after seek and takeover, including a finished attempt.

### 6.6 Markings and labels

[T-2312] consumes prepared geometry and declared connectivity through `GB/streets.rs:49–66,90–115` and the bridge's drawing getters.

Build marking runs once. Continue across unambiguous end-to-end continuations of the same marking, including separately authored metre-long lines. Begin another run at genuine changes, branches and merges. Reuse connectivity with [T-2179] and [T-2266]. The game does no second graph search.

- Pair reciprocal facing sides. For equal nonempty markings choose the canonical directed run by complete centre geometry, then actual offset stroke geometry. Fully identical traces are interchangeable. Emit once.
- For reciprocal coincident eastbound centres at `z=0`, width 3 on the right-facing side and width 4 on the left-facing side produce candidates `z=1.5` and `z=−2`. Choose `−2` by the geometric trace key. Check absence at 1.5 under renumbering.
- Preserve different facing markings 0.1 m inward, medians, kerbs and `None` behaviour (`G/streets.gd:62–84`).
- For a cycle use a linear minimum-rotation comparison of the whole directed sequence, with least vertex, descending outgoing successor coordinates and the remaining sequence. A periodic tie permits one traversal. Never restart at the next occurrence of the anchor.
- §5.3 chooses L2's `(0,0)→(15,8)` over L1's `(0,0)→(15,−8)`. Accumulate phase using prepared distances in run order.

`G/streets.gd:20–23,143–203` receives selected strokes, original vertex stations and phase origins. Preserve 3 m paint and 3 m gap.

Extend `G/tests/street_drawing.gd:23–61,95–151` with checked real packs and a drawing-only path for reciprocal identical centres. Compare **each of 116 answers** at `x=0`, `z=−1.25−0.5k`, `k=0…115`. With the canonical western southbound centre, station `60+z` and paint `[0,3)` modulo 6, 58 samples are painted. Preserve the 35–65% check too. The reverse orientation's count alone cannot detect its different answers.

Count emitted strokes separately. Exercise both one-sided markings, metre-long pieces, authored metre continuations, cuts, samples, reversed numbering, both cycle minima, repeated anchors and high-degree joins. Check actual mesh positions, labels, kerbs, bays and crossings.

## 7. Format, performance and authorization

### 7.1 Format 3

Retain `DNET`, the `u16` format field and FNV-1a 64 over the entire serialized `Stored` body. Include every original, mapping, sample, certification mode, witness and route correspondence. `pack(&Stored)` accepts checked construction only.

Decode a bounded borrowed envelope. Reject bad magic, version 2, damaged contents, truncation, outer trailing bytes and inner trailing bytes. Require complete body consumption and checked construction before access. Provide a checked drawing view before the driving ambiguity gate.

An identity subdivision created directly has the same fingerprint as the equivalent generated identity subdivision. Loaded maps retain their verified stored fingerprint. Changing only correspondence may legitimately change world identity while preserving all physical answers.

`DG/lib.rs:180–244` retains canonical description order. `DG/lanes.rs:208–251,279–344` retains real breaks. `DG/extras.rs:495–520,576–608,680–691` consumes the shared preparation. The CLI at `DG/main.rs:13–33` writes and reports the actual stored fingerprint.

Regenerate from `D/data/worlds/district.toml:35–44,152–158`. Record versions, byte sizes, fingerprints, original counts and span counts. Require deterministic bytes under shuffled descriptions and equivalent width declarations (`DG/tests.rs:698–735,1143–1159`). Include genuine limit and marking changes authored before subdivision in a generated fixture.

**Migration inventory.** Recheck callers at implementation time.

| Current locations | Migration |
|---|---|
| `RN/tests.rs:182–203,626–841,869–926,1048–1115` | Stored round trips, raw/certified correspondence, crossing mutations, reversed stop lines, bend and ring tests |
| `DG/tests.rs:418–469,509–557,566–695` | Inspect additional pieces in storage, original geometry and complete physical answers after load |
| `SS/tests/scenarios.rs:42–47,457–589`, `SS/tests/traffic_choice.rs:24–28`, `SS/examples/contact_replay.rs:17–21` | Migrate pack writers and preserve scenario inputs |
| `SS/examples/route_display.rs:31–48,180–196`, `G/tests/route_display_queries.gd:184–196,771–777` | Manifest counts logical loaded visits. Preserve the 600-cut pack and add a genuinely long authored route for the workload |
| `SC/route.rs:438–566`, `SC/street_tests.rs:995–1004,1122,1291–1365` | Author genuine branches first. Preserve the short-piece, amber and shifted-line physical checks |
| `SC/traffic_tests.rs:859–904,2041–2124,2490–2529,3117–3197,3955–4011,4755–4758,5157–5166` | Explicit one-lane subdivisions without artificial median repair. Storage counts separate from physical occupancy, arrival and room |
| `SC/traffic_tests.rs:6433–6507,6604–6777` | Author real lower limits at 30 m before cutting. Verify the artificial 24 m boundary in storage and physical free acceleration after loading |
| `D/crates/sim-core/tests/traffic_setup.rs:250–363` | Stored counts and independent physical room, equality and refusal tests |

The build ID includes the simulation and road-network sources (`D/crates/sim-core/build.rs:37–65`). Preserve the guards at `SC/snapshot.rs:106–141`, `SC/lib.rs:149–169,223–244,315–349` and `SC/replay.rs:233–254,274–293`.

Extend `D/crates/sim-core/tests/world.rs:93–151` for wrong build alone, different world alone including mapping-only changes, header/body disagreement, missing world, worldless restore and matching restore. Include seek, replay and takeover. Require exact restored state hashes within the same build and world. Across equivalents compare the physical state separately from identity.

### 7.2 Cost model

Let `P` count authored points, `K` pieces and samples, `E` links and other supplied references, `R` route visits, `X` explicitly supplied expanded or lateral references and `W` witnesses and certification membership records.

The incremental ordered mapping validation and fold require **O(P+K+E+R+X+W)** operations and storage, with bounded-width arithmetic. Decode and fingerprint add linear work in serialized bytes.

- Dense owner, ordinal and visitation arrays check chains once.
- Merge ordered vertices, spans and samples using cursors.
- Each indexed witness is evaluated on its segment once. Certified members have exactly one authored segment. Check membership and ordinal by indexed arrays.
- Bucket real-edge requests by source. Mark its destinations with an epoch array, answer its requests and advance.
- Prepare reciprocal component orientation and allowed lateral coverage once. Charge explicit traversals to `X`. Compact visits use endpoint ordinals without re-expanding every lap.
- Deduplicate crossing membership with epoch stamps.

Count the operations on doubling fixtures, including unequal partitions, many laps, high-degree joins, repeated crossing references and adversarial repeated-intersection polylines. Demonstrate that indexed loader work grows with supplied witnesses, without `P×W` searching. Instrument the 60 Hz step to require zero station-array construction, correspondence reconstruction and route-plan rebuilding.

**Other costs are separate.** Offline candidate discovery and sorting, whole-network checks, geometric ranking, exact arithmetic fallbacks, segment-grid references, traffic exit preparation, crossing preparation and walk setup require their own measurements. `RN/locate.rs:74–119` allocates the bounding rectangle of 8 m cells. `SC/traffic_map.rs:304–333` can make repeated graph passes.

Measure input bytes, decoded records, temporary preparation, ranking and proof scratch, folded output, serialization, cells and cell references, crossing and traffic indexes, walk state and peak resident memory in each phase.

### 7.3 Walk and route limits

Preserve [T-2236]'s test at `RN/locate.rs:650–741`, seeds `0x5EED_2236…2239`, 8, 64 and 512 forks. Retain the ordinary bound in the [road network], lines 152–165. Moving to binary64 distances and physical tie keys requires a new bound on key width and operations.

Measure shifted-paint correctness separately. A self-return of length `2^-29` m with shift `−1/32` m can produce over eight million consecutive reverse thresholds on one original. Include this input before choosing limits. Count distinct states, propagated edges, queue operations, setup time, query time and peak bytes.

[T-2311] must establish a reviewed ordinary and exceptional cost bound, or a named pre-drive resource refusal for unsupported work. No truncated search, arbitrary lap limit or silent omission of a qualifying line. A new restriction on admissible road geometry or the established join allowance requires a separate decision.

`SC/traffic.rs:137–149,354–358,773–784` uses `u16` cursor and grant fields and increments before exit testing. Give [T-2311] three independent gates:

1. `measured_grid(2)`, seed 3393, entry 0, arrival 0, 11,000 artificial intervals per internal run. The old 66,009-link construction at `project/reviews/T-2107/plan-5.answer.json:358` must fold to the original movement sequence and restore and exit correctly.
2. Genuinely authored routes of 65,535 and 65,536 links. Test last connector grant, last lane, restore immediately before exit, one exit event and no wrap or stale grant. Include a longer grant-index control. Run debug and ordinary release tests.
3. Long stored exercise routes with repeated visits and crossing references. Count validation separately from dynamic traffic route construction.

### 7.4 Security and privacy

Packs are local simulation inputs. No new remote endpoint, authority, user data or personal information is required. Retain the fixed simulation clock, deterministic ordering, plain arithmetic and keyed traffic randomness. The renderer cannot authorize or modify driving state.

FNV identifies contents. It does not authenticate a pack.

Bound file reads at `SS/src/scenario.rs:144–154` and `GB/lib.rs:1263–1275`. Before allocation check decoded counts, aggregate bytes, canonical integer sizes, ID conversions, transform output, geometric extents, grid products, total cell references and signal arithmetic (`RN/lib.rs:432–466`, `RN/signals.rs:20–35`). Use checked reservations and named errors.

[T-2310] sets concrete byte, count, grid and output ceilings from measurements of supported worlds and stress grids. [T-2311] sets the walk work bounds. Test immediately below, at and above each ceiling. Include a tiny correctly fingerprinted pack with enormous finite extents. No practical loading ceiling has been established by the current baseline.

## 8. Red-first evidence

### 8.1 Design acceptance and order

| Acceptance in `project/tasks/T-2309.md:64–67` | Required evidence |
|---|---|
| 1. Ownership and rollout | Actual recorded `build` verdict, §2 contract and links from the city and pilot work logs |
| 2. Worked geometry | Executable A/B/J/C, repeated cycle, unequal neighbours, route clips, pilot ranges, both transform orders and exact ownership transcripts |
| 3. Validated equivalence | Independent expected originals, positive and negative correspondence tests, malformed mutations, ambiguity and numbering permutations |
| 4. Format, arithmetic and cost | Version and migration record, executable arithmetic and graph evidence, validation counters, consumer tests and explicit child gates |

The design build creates repository-relative `mapping_evidence.py` and `graph_evidence.py`, inputs, results and reproduction commands under `project/reviews/T-2309/`. Archive the scripts and exact generator alongside the handover evidence under `.git/claude-handover-2026-12-06/sim-extra/T-2309/scripts/`.

Use standard-library exact integers and fractions for the independent reference, with explicit binary32 rounding only for historical reproductions. Preserve the earlier `f32.py`, `f32b.py`, `highs.py` and `verify.sh` evidence. Remove private-machine path dependencies from the new evidence.

```sh
python3 -B project/reviews/T-2309/mapping_evidence.py
python3 -B project/reviews/T-2309/graph_evidence.py
```

First show the historical divergence against independent expected answers. Then run the proposed reference successfully. Include an intentionally introduced unlisted discrepancy that fails and a corrected case that passes.

For the three new counterexamples, capture the first divergent predicate, the relevant station bits and owner, setup and runtime verdicts or the actual finish tick, respectively. Distinguish failures of a previous proposed calculation from failures of shipped code.

The first stage of [T-2310], before production behaviour changes, adds the seeded Rust reproductions to their owning tasks or incorporates their test-only stages. Run the legacy manifestations while the old cutter and pack still exist. Include the exact key witnesses, malformed certificate checker, grouped cutter, shifted paint, passage faults, held arrival, long route, real-join reversal and clearance examples. Capture the old route-display trace and matched timings then.

After format migration exercise each case against generated, serialized, decoded and directly constructed equivalents. Keep the historical reproductions as independent evidence even when the fold removes an earlier manifestation.

For every reproduced discrepancy record task, seed, equivalent inputs, transform order, first differing query or tick and predicate, expected reference, actual value, error with units, command and output. Use only a specific executable expected failure for the known difference under [D-0184]. Assert its exact signature. Never accept arbitrary panics, hangs or alternative structural outcomes. Keep safety assertions active. Promote each case at its fix or series closure, whichever comes first.

### 8.2 Required physical answers

These are additional independent oracles. Each linked structural task's acceptance includes its seeded variations and before/after record.

| Task | Required result |
|---|---|
| [T-2313], lines 64–66 | Longer branch first, 10 m via `(3,4)` versus 6 m direct, then 3 m. At reach 12 find the following lane once at 9. Split only the longer branch. Test strict expansion around 9, both directions, loops, `locate_along` and the fault family. |
| [T-2314], lines 65–68 | Seed `0x5EED_2106`. Lane 0 at 20 gives straight then left once each at 30. Lane 1 at 10 gives both paths and their line at 327, absent at 326.5. Swap physical indices and test equidistant distinct lines and §6.2. |
| [T-2315], lines 63–65 | A `(0,0)→(10,0)` beats B `(4,0)→(20,0)` at `(8,0)`. Require A8, local 6 after cutting A at 2. Include identical local suffixes and original permutations. |
| [T-2316], lines 62–64 | `D/data/scenarios/district-route-clean.toml:6–19`, seed 1, stationary northbound sedan at `(4.875,−170)`, no traffic. Cut at 19.875 between midpoint about 19.730 and start 20. On route immediately, `route.straight.junction`, drawing starts at 20. Wrong direction remains off. |
| [T-2317], lines 63–65 | Single 60 m lane, end 30, cut at 25. Advance to 50, reverse and stand at 20. Finish on the last leg. Include §6.3's genuine join and both ±15 m edges. |
| [T-2318], lines 63–65 | Stationary rear at 200 on a 300 m entry, look 150, cut at 175. Enter at desired speed on the same tick. The rear at 150 counts. Test both sides, player and traffic, blocked and clear. |
| [T-2319], lines 64–66 | Main road paths 47 and 56. Player `4.5×1.9` at `(4.875,−157.5)`, north at 5 m/s, cut at `z=−157.75`. Front distance 32 m, arrival 6.4 s, driver waits at the 6.5 s gap. Preserve the historical 34 m/6.8 s trace. Test equality. |
| [T-2320], lines 63–65 | Cut western South street at `x=−80`. Keep `(-76.625,-198.375,1,0)`, one label per street, empty result and actual map transform. |
| [T-2321], lines 70–72 | Parallel 200 m runs, source 45 km/h, target 36, front 20, speed 11, factor 1, acceleration 1.8, comfort braking 2. Cut at 24. Free acceleration `−0.83538`, no artificial `−2.625` deadline. Retain actual reduced-limit and curve braking. The planner guard is present. Admission remains [T-2107]'s gate. |

The line ranges in the table are in the corresponding `project/tasks/*.md` files.

**Numerical register.** Preserve `project/tasks/T-2306.md:70–82` and the actual measured inputs.

| Fixture | Independent test |
|---|---|
| Bend | `RN/tests.rs:900–926`, `cut_at_bend(-1)`, cutter `[[-2,2],[2,-2]]`, seed `0x5EED_2307`, query 3 `[-2.0792851,-0.26437002]`. Preserve the actual seed provenance, original binary32 answer `[-2.0792847,0]` and cut discrepancy. Query both folds at the original metric `12.07928466796875` and require that original point. Separately test full-precision projection at `12.079285144805908`, returning the query's x on both folds. Do not regenerate the query from a folded line. |
| Horizon | `(0,0)→(90,120)`, 1 m samples and split at `(45,60)`. Historical `149.999969482` versus `150.000015259`. Corresponding original result exactly 150, included. |
| Width | Width 3.25, `(0,0)→(9,12)`, insert `(3,4)`, query `(2,5.375)`. Retain the original outside result `1.625000119` and historical `1.624999881` inside. |
| Physical tie | Width 3.75, `(0,0)→(12,9)` and `(−2.25,3)→(9.75,12)`, split at 5, query `(3.375,4.875)`. First line wins at `1.874999762` versus `1.875`. The historical tie chose the second. |
| Accumulation | `(0,0)→(998,63)`, retain actual historical dense vertices and split at `(499,31.5)`. Historical `999.9987182617188` versus `999.9841003417969`, a `14.6179199` mm discrepancy. The two-point original's proposed length is `999.9864999088737`. Independently evaluate a separately authored dense original once in its own order. |

**Braking.** At progress `948.918932984` on A with `v=50/3.6`, target 3, demand `(v*v−9)/(2*d)`, preserve:

| Historical input | Length m | Demand m/s² |
|---|---:|---:|
| Original | 1000 | 1.800091945126 |
| Dense | 1000.005432129 | 1.799900537775 |
| Split at 370 then dense | 999.999786377 | 1.800099473213 |

Require the original answer across corresponding partitions. Record the historical demand errors of approximately `−0.000191407351` and `+0.000007528087` m/s².

`SC/traffic.rs:1621–1638` anticipates a real target change when `needed > anticipation_share × decel`. With the given share 0.3 and decel 1.8 that threshold is 0.54. Both historical demands trigger anticipation.

The separate lane-change admission limit is `needed≤1.8`. Its critical distance is `51.08367626886145`. At predecessor, exact value and successor the demands are `1.8000000000000003`, `1.8`, `1.7999999999999998`. Require reject, admit, admit. Test the predicate directly and on a 64 m final link preserving equality, then bracket the representable progress transition on the kilometre diagonal. Include `51.083676` and both sides.

### 8.3 Reproducible graph experiment

I found no surviving generator for plan 4's exact 512-graph experiment in the supplied review and handover materials. Its totals of 35,435 exhaustive states, 2,341 class states and maximum 12 thresholds are withdrawn. The reviewer's separate comparison does not reconstruct that stream.

Here is the complete replacement specification. I ran it independently in memory using JavaScript and Python on 2026-12-13, Darwin arm64. Archive the matching executable Python source and output during the design build.

Use a continuous unsigned 32-bit stream with initial state `0x5EED2309`, never reset between graphs.

```python
def pick(m):
    global x
    x ^= (x << 13) & 0xffffffff
    x ^= x >> 17
    x ^= (x << 5) & 0xffffffff
    return x % m

for graph in range(512):
    n = 2 + pick(5)
    V = range(n)
    L, S = zip(*[(1 + pick(12), pick(25) - 12) for _ in V])
    E = [[j for j in V if pick(4) == 0] for i in V]
    source, horizon = pick(n), pick(51)
```

All distances are integer units of `1/256` m. Every vertex carries paint. Include self-edges, isolated vertices, unreachable components and parallel routes through different vertices. No other draws occur.

For both searches, start at `(source,arrival=0)`. Pop by increasing `(arrival,vertex)`. Set `end=arrival+L[v]` and `paint=end+S[v]`. Keep the nearest paint in `[0,horizon]` per vertex. Enqueue all successors at `end` when `end≤horizon+12`.

- The exhaustive reference finalizes each distinct `(vertex,arrival)`.
- For the class reference, start `B[v]` with positive `−S[v]−L[v]`. For each newly inserted threshold `b` at `w`, insert positive `b−L[v]` at every predecessor `v`. Deduplicate until closure. Finalize `(v,count(b in B[v] where b≤arrival))` at its first pop.

Count each unique finalized state once, including sources and states whose paint is outside the horizon. Count maximum threshold-set size over all vertices, reachable or otherwise. Compare the full per-vertex vector, with missing results represented by −1.

| Result | This run |
|---|---:|
| Graphs / vertices / edges | 512 / 2,062 / 2,278 |
| Exhaustive states | 6,542 |
| Class states | 1,252 |
| Largest threshold set | 11 |
| Different answer vectors | 0 |
| Final PRNG state | `0x7856e1da` |

This establishes agreement on the specified small exact domain. It supplies neither a binary64 traversal proof nor a city-scale bound. Extend it with perturbed binary64 inputs, geographic fixtures and the exceptional cost gate in §7.3.

## 9. Regression and measurement sessions

### 9.1 Required coverage

Keep and extend all three rule 13 suites.

- `DG/tests.rs:566–695`. Seeds from `0x5EED_0500`, 24 cuts and 1,500 extra points. Remove the 1 mm permission and `<149` filter at lines 625 and 685 when the corrected query lands. Compare complete ordered horizons and every query in §6.1.
- `SS/tests/scenarios.rs:457–589`. Seeds `0x5EED_0501` with 60 cuts and `0x5EED_2280` with 600. Compare physical ownership, progress, guidance, faults, attempt and finish at every tick.
- `SC/traffic_tests.rs:859–904,2099–2124,3955–4011`. Seeds `0x5EED_4301/4302` and `0x5EED_4901…4903`. Compare keyed arrivals, entry and exit ticks, occupied ranges, priority, amber onset, stop and decision distances, following, braking and poses, including the player.

Use direct, generated, stored and reloaded forms, unequal partitions, both transform orders, original renumbering with remapped references and description permutations. Preserve every existing discrete equality and unconditional clearance, conflict, no-overtaking and no-overlap assertion.

Before production edits add a player-present counterpart to `SC/traffic_tests.rs:5734–5852`'s ignored measurement, named `one_step_of_the_traffic_measured_with_player`. Preserve grids 10/24/72, seeds `0x2105_0100`, `0x2105_0500`, `0x2105_2000`, counts 100/500/2,000, warm-up, settling minute and 10,800 measured steps. Supply and verify a deterministic participating on-road player throughout.

Measure both variants before and after on the same host, compiler, traffic data and build mode. Record command, date, machine, load phases, peak memory, median, p99, worst, physics time, actual vehicle counts, entries, exits, queues and standing share. Repeat runs. Keep timing instrumentation outside production.

### 9.2 Workspace and drives

The following commands belong to the authorized build sessions, from `driving-simulator/`. Run the workspace gate before and after implementation children and on the integrated checkout.

```sh
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo test --locked --workspace --no-fail-fast
nix develop .. --command cargo test --locked --workspace --all-targets --no-fail-fast
nix develop .. --command cargo build --locked --workspace --examples
nix develop .. --command cargo clippy --locked --workspace --all-targets -- -D warnings
nix develop .. --command cargo test --locked --release -p sim-core --lib --no-fail-fast
```

The ordinary release test covers the dynamic route exits. The separate timing invocation selects both matched benchmarks.

```sh
nix develop .. --command cargo test --locked --release -p sim-core --lib \
    one_step_of_the_traffic_measured -- --ignored --nocapture --test-threads=1
```

Capture each side of the drive comparison in a fresh directory.

```sh
mkdir -p local/checks
out="$(mktemp -d "$PWD/local/checks/road-lines.XXXXXX")"
mkdir -p "$out/worlds"
nix develop .. --command cargo build --locked -p district-gen -p sim-server --bins
target/debug/district-gen data/worlds/district.toml "$out/worlds/district.network"
count=0
for f in data/scenarios/*.toml; do
    target/debug/sim-headless "$f" --check --worlds "$out/worlds" \
        > "$out/$(basename "$f" .toml).csv" || exit 1
    count=$((count + 1))
done
test "$count" -eq 38
printf '%s\n' "$out"
```

Preserve both packs, build identities and output directories. Compare every tick row, fault, stop signal, finish and final tick. Compare the final hash independently where the build or world identity changed. The CSV rounds pose values (`SS/src/bin/sim-headless.rs:120–178`), so retain the Rust state comparisons. Explain every change before updating any expected result.

After format migration regenerate the ordinary local pack:

```sh
target/debug/district-gen data/worlds/district.toml local/worlds/district.network
```

### 9.3 Headless game checks

For bridge or game changes run every applicable row of the [game checks table], lines 43–138, with its individual frame counts, fresh folders, replay preparation and both drawing rates. Include the screen-size regression and geometry runs from [screen checks], lines 25–48. Require each positive scene's printed success marker. Reaching the frame limit with exit zero is insufficient.

For the route check, build fresh recordings with the corresponding binary on each side.

```sh
mkdir -p local/checks
input="$(mktemp -d "$PWD/local/checks/route_display_input.XXXXXX")"
nix develop .. --command cargo run -q --example route_display -- "$input"

run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/route_display_queries.tscn --quit-after 400000 -- \
    --run-dir="$run" --input="$input" --build=ordinary

run="$(mktemp -d "$PWD/local/checks/route_display_queries.XXXXXX")"
BRIDGE_FEATURES=test-support ./run.sh --headless --log-file "$run/check.log" \
    res://tests/route_display_queries.tscn --quit-after 200000 -- \
    --run-dir="$run" --input="$input" --build=test-support
```

Preserve the ordinary trace directory. On the final ordinary run append `--baseline="$before/files/route-trace.txt"` with `before` set to the earlier ordinary run. Record and independently classify differences before accepting a corrected trace. Preserve the approved trace and compare it exactly.

Serialize bridge builds and restore the ordinary library afterwards (`D/run.sh:20–29`).

```sh
run="$(mktemp -d "$PWD/local/checks/street_drawing.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/street_drawing.tscn --quit-after 600

run="$(mktemp -d "$PWD/local/checks/picture_files.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- \
    --run-dir="$run" --case=files
```

Require `PICTURE FILES OK`. The following two controls must fail for the wrong scene and early termination respectively, as specified by the [game checks table], lines 211–223.

```sh
run="$(mktemp -d "$PWD/local/checks/wrong.XXXXXX")"
./run.sh --headless res://tests/paths.tscn --quit-after 60 -- \
    --screenshots="$run/pictures"
run="$(mktemp -d "$PWD/local/checks/early.XXXXXX")"
./run.sh --headless res://main.tscn --quit-after 1 -- \
    --screenshots="$run/pictures"
```

### 9.4 Window session

No window is required for the design child. For drawing and route-display changes run these commands from `driving-simulator/` with an unlocked desktop and the ordinary bridge.

```sh
unset BRIDGE_FEATURES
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

run="$(mktemp -d "$PWD/local/checks/row_window.XXXXXX")"
nix develop .. --command cargo run -q --example replay_after_a_fault -- \
    "$run/after_a_fault.replay"
./run.sh --resolution 1280x720 --log-file "$run/check.log" \
    res://tests/row_gone.tscn --quit-after 3000 -- --run-dir="$run"

for size in 1280x720 960x540; do
    run="$(mktemp -d "$PWD/local/checks/contact_window.XXXXXX")"
    nix develop .. --command cargo run -q --example contact_replay -- "$run"
    ./run.sh --resolution "$size" --log-file "$run/check.log" \
        res://tests/contact_details.tscn --quit-after 40000 -- --run-dir="$run" \
        || exit 1
done

for scene in traffic_pictures traffic_frames; do
    run="$(mktemp -d "$PWD/local/checks/$scene.XXXXXX")"
    ./run.sh --resolution 1280x720 --log-file "$run/check.log" \
        "res://tests/$scene.tscn" -- --run-dir="$run" || exit 1
done
```

Check every marking vector and stroke count, actual map labels and route endpoint. Require `ZEBRA FOLLOWS ROAD OK`, verified `main-road.png` and `cross-street.png`, matching `SCREENSHOTS OK` and `PICTURE OUTPUT OK` counts, and the fault and contact checks' success markers. Inspect the district views at both sizes.

For traffic, verify all five pictures, the measured views and ≥80% qualifying frames with at least 50 nearby road users (`[game checks table]`, lines 149–169).

For screen changes affecting route or map layout, use the following session from the repository root, following [screen checks], lines 28–48,77–83.

```sh
check_screens() (
    set -eu
    name=$1
    frames=$2
    shift 2
    unset BRIDGE_FEATURES
    mkdir -p driving-simulator/local/checks
    run="$(mktemp -d "$PWD/driving-simulator/local/checks/screens.XXXXXX")"
    nix develop --command cargo run --manifest-path driving-simulator/Cargo.toml \
        -q --example contact_replay -- "$run"
    nix develop --command cargo run --manifest-path driving-simulator/Cargo.toml \
        -q --example replay_after_a_fault -- "$run/after_a_fault.replay"
    cd driving-simulator
    ./run.sh "$@" --log-file "$run/check.log" \
        res://tests/screen_sizes.tscn --quit-after "$frames" -- \
        --run-dir="$run" --case="$name" --seed=2327
    grep "^SCREEN SIZES OK $name " "$run/check.log"
)
check_screens regressions 40000 --headless
check_screens geometry 2000000 --headless
check_screens matrix 2000000 --resolution 1280x720
check_screens one 200000 --resolution 1280x720
check_screens two 200000 --resolution 2560x1440
```

Record actual display sizes. A clamped window cannot establish the requested density comparison.

## 10. Documentation and handoff

I measured the present bodies with `splitFrontmatter` and `pageSize` in `project-tracker/packages/core/src/markdown.ts:14–21` and `docshape.ts:844–849`. The limit is **20,000 characters**, excluding generated blocks and reference paths.

| Page | Current characters | Change |
|---|---:|---|
| [System model] | 19,930 | [T-2309] compacts the evidence at lines 190–198. Preserve rule 13's promise verbatim. Name [T-2308], [T-2306], [T-2179] and every outstanding [T-2313] through [T-2321] gap. Retire only on passing evidence. |
| [Road network] | 19,981 | [T-2309] replaces repeated explanation with a topic link and preserves the current walk guarantee. Children update geometry, cost, validation, routes and gaps at lines 101–103,144–165,184–203,220–236,244–245,279. |
| [Original lines and subdivisions] | 0, new | [T-2309] documents the current cutter, reviewed mapping, worked cases, contracts, costs and rollout. Identify proposed behaviour explicitly. |
| [Generator] | 7,251 | Pack child, authored breaks, correspondence, deterministic regeneration. |
| [Module contracts] | 14,847 | Implementation children, ownership, exposed types, dependency and replacement contracts. |
| [Simulation] | 19,292 | Pack/query children, compatibility, saved progress and positions. |
| [Messages] | 9,200 | Query child, reviewed wire revision and refusal tests if changed. |
| [Faults] | 11,179 | Query child, physical passage and dated fault evidence. |
| [Traffic], [driver decisions], [traffic checks] | 19,857 / 6,596 / 18,360 | Query child, shared distance cursor, clearance, bounded walks, occupancy, braking and tests. |
| [Step cost] | 4,980 | Matched player-absent and player-present measurements. |
| [Game], [drive], [game checks table] | 19,460 / 19,431 / 19,973 | Query and painting children, bridge contracts, route display, marking ownership, phase and rendered evidence. |

The system page has 70 characters free, the road page 19 and the game checks page 27. Make room by moving detail to the new topic or another appropriately shaped page. Keep experimental transcripts in the review evidence. Remeasure each edited body before handoff.

Follow the [documentation rules], lines 35–53. Create the topic from the template before editing it. From repository root:

```sh
project-tracker/track docs new docs/driving-simulator/sim-world/lines.md \
    "Original lines and subdivisions" --type topic

project-tracker/track docs touch T-2309 tech docs/driving-simulator/system-model.md
project-tracker/track docs touch T-2309 tech docs/driving-simulator/sim-world/README.md
project-tracker/track docs touch T-2309 tech docs/driving-simulator/sim-world/lines.md
project-tracker/track build
project-tracker/track check
(cd project-tracker && nix develop .. --command node --import tsx scripts/docs-lint.ts)
(cd project-tracker && nix develop .. --command npm run verify)
```

Record the accepted coordinate and pilot contract in the work logs of [T-2234] and [T-2107]. Leave the public side `not-needed`. No new specification is needed for this design task.

The [review procedure], lines 35–55,128–153, and `AGENTS.md:109–131` require the plan verdict and subsequent recorded change review. Codex builds only following a `build` verdict. Claude reviews the result under the session arrangement. Include the independent evidence programs, outputs, pages and scoped changes. Test material findings and record the disposition of every review round.

Tick only demonstrated acceptance items. Record what changed, how it was verified and what was skipped in the three-part handoff. Set `status=review` and regenerate and verify the affected views again, following the [workflow], lines 202–218. No self-approval, commit or push.

## 11. Risks and open questions

1. **Arithmetic implementation.** The exact key and station result are specified. The bounded integer implementation, common-case performance, storage overhead and any dependency choice still need [T-2310]'s review and measurements.
2. **Changed continuous answers.** Promoting station arithmetic can change individual coordinates on an uncut road. Preserve the measured historical answers and identify every intentional change. No changed discrete answer can pass merely because both migrated forms agree.
3. **False agreement after folding.** Independent original records, exact occurrences, physical answers and intentional mutations are mandatory.
4. **Exceptional walk cost.** The tiny-cycle case prevents assuming that finite-state termination establishes a useful resource bound. The ordinary [T-2236] guarantee remains a separate gate.
5. **Certification.** General curves keep line-wide correspondence and offline occurrence evidence. Persisting paired-piece guarantees for multisegment originals requires a stronger reviewed proof with a cost model.
6. **Capacity.** No whole-loading linear claim and no invented resource ceilings. Measure all phases and peak live storage before selecting limits.
7. **Display.** The owner must decide the visible-distance convention after the matched measurements. The prospective transport and version change require separate technical review.
8. **Future road semantics.** Stacked ownership, general curved lateral correspondences, displaced lane-change places and scored repeated laps remain decisions for their respective designs.
9. **Outstanding evidence.** Format 3, the fold, consumer changes, binary64 walk implementation, long-route exits, matched timing and actual rendered results have not been verified. This read-only round supplies the plan and independent baseline evidence. It does not confer a build verdict.

## 12. SHA-256 prefixes

The following are the first 16 hexadecimal characters of SHA-256 over the files read in this checkout. Directory headings qualify all following names until the next heading. The proposed new files have no current digest.

```text
[repository root]
AGENTS.md                                      c6c485c020233ca0
project-tracker/track                          86b746a3ae01d63e
project-tracker/bin/plan-review                ae2a7ef612c02c3c
project-tracker/scripts/docs-lint.ts           365b916ef01e2515
project-tracker/packages/core/src/markdown.ts  effe6500b453080b
project-tracker/packages/core/src/docshape.ts  45d360bf3a92faf1

[project/tasks/]
T-2107.md  9186edf247dc17cc
T-2179.md  eb19da933df6ddd5
T-2234.md  5ef0e14b9a52cd3e
T-2236.md  9fec1b80d8ba242e
T-2266.md  b1f46d062df07318
T-2280.md  03d2967b733d28b2
T-2306.md  2766e767aeaa6c18
T-2308.md  b0f9dc0445f52ff3
T-2309.md  dedb795b53a15859
T-2310.md  23a111fa4fe1abce
T-2311.md  ffc39058450c89f8
T-2312.md  14ac851c6c12f52d
T-2313.md  63d85c87fdbfe565
T-2314.md  04c6975e99bd3072
T-2315.md  69e776ee7a335e19
T-2316.md  abeee6ab29e90376
T-2317.md  fbabb553a050abcf
T-2318.md  26669682aa1a8ee5
T-2319.md  187c7a7f01ae0981
T-2320.md  ba49bad28283fd2d
T-2321.md  5dfc37c33cf07552
T-2328.md  bbdd50e020dd170b

[project/work/]
T-2107.md  3ae60d57e81c2d95
T-2234.md  57a05deef417a720
T-2236.md  ca2d5df5e9b9626a
T-2309.md  6f0c3be876bc0f86

[project/decisions/]
D-0098.md  3a351e70029039ac
D-0184.md  c057e80e458f7fe4
D-0188.md  3debccfbcee361cf

[project/reviews/T-2309/]
plan-1.md           61daee71aa79d2e3
plan-1.answer.json  7d29b4e15685f813
plan-2.md           825f8b695b22b3b4
plan-2.answer.json  eae4d97921400321
plan-3.md           8a3238fce433bbd9
plan-3.answer.json  2337ca963459faec
plan-4.md           293e1923f268eaf6
plan-4.answer.json  6082cf32d6282582

[project/reviews/T-2107/]
plan-5.answer.json  5676512dfd00e9ea

[.git/claude-handover-2026-12-06/sim-extra/T-2309/]
plan-4.md          293e1923f268eaf6
scripts/f32.py     be9527520e913339
scripts/f32b.py    1ee96ccc4fcef036
scripts/highs.py   0310f59641b6ef7f
scripts/verify.sh  7af26d6f067721b4

[docs/tooling/]
reviews.md              9c6c4287d918630a
workflow.md             e4c9d4ad6936a351
documentation-rules.md  993573035a6ab2ae

[docs/driving-simulator/]
system-model.md             d423c6f88957012a
modules.md                  8d592ecc52860844
sim-world/README.md         6c5e158190ec8e8a
sim-world/generator.md      8c6a6e70b3179ac0
sim-core/README.md          5c22d85f56ac9457
sim-core/messages.md        dadda6cad92e3156
sim-rules/faults.md         7f22803eb2a68b35
sim-traffic/README.md       b703c6592ba7b28c
sim-traffic/driving.md      40e8b9041d0dd535
sim-traffic/checks.md       58ee70338b4a41cf
sim-traffic/step-cost.md    5b4b3e2f4425c50e
sim-game/README.md          8dd5e8027c0a399c
sim-game/drive.md           4b462f5fd605942f
sim-game/checks.md          224faed0692fad24
sim-game/screen-checks.md   bda2a82d0f1bb37d

[driving-simulator/]
city-plan.md                              42bbbcb5751171e4
run.sh                                    bc21b063514c81a4
Cargo.toml                                e6bd34d71d859b97
data/worlds/district.toml                 b2143cf3cb958361
data/vehicles/sedan.toml                  fde14d2699d58694
data/traffic/default.toml                 9288b77252541b96
data/rules/presets/default.toml           b54f5f484d4decaa
data/scenarios/district-route-clean.toml  616295cac8f6ee53
local/worlds/district.network             fc38b62172913592
target/debug/sim-headless                 ca32f97d7a438097

[driving-simulator/crates/road-network/src/]
lib.rs        c92938e7ab7494b0
pack.rs       284db918bdb4f430
transform.rs  56261ff2fc4a8086
locate.rs     6967aff8ced2bae6
tests.rs      f54037697868a050
signals.rs    7a5d4ba20211d093

[driving-simulator/crates/district-gen/src/]
lib.rs     1799a9fe48018329
main.rs    3a1024f5cec735cd
lanes.rs   3d57a63ee21dd9b2
extras.rs  f6bdb68e2bd93798
tests.rs   4a62bc34865869e6

[driving-simulator/crates/sim-core/]
build.rs                9712426fc0e0465d
src/lib.rs              05ee9e4c31b0b1de
src/road.rs             06566a618ede175d
src/route.rs            ff7b276aebb2736a
src/judge.rs            db52d0d2f0950f6f
src/rules.rs            c980b3440793fa3f
src/street.rs           ebd055373e484ef9
src/street_tests.rs     a1a02302e9f454ab
src/vehicle/params.rs   96700614ff23ff92
src/traffic_data.rs     27469c3d0bb59383
src/traffic_map.rs      6d0c3ca2260b1b9e
src/traffic.rs          c73a0eb6b1001d95
src/traffic_tests.rs    72946774ea516e8b
src/snapshot.rs         b230bcb72349bcbf
src/replay.rs           8803f3c8afe3674d
tests/world.rs          b4c1b8a7eed386b3
tests/traffic_setup.rs  d99a9fed3f6429a8

[driving-simulator/crates/sim-server/]
src/bin/sim-headless.rs          bfef682dd824b23e
src/scenario.rs                  73d6cdf27ebd06dc
src/convert.rs                   9d4a65bffa36f3ad
tests/scenarios.rs               43cc2123af59c8f7
tests/traffic_choice.rs          596d4eb5a4e245c6
examples/contact_replay.rs       5d5957390793c2e6
examples/replay_after_a_fault.rs 0b7253e6a9e814cf
examples/route_display.rs        61e467688b66ac12

[driving-simulator/crates/sim-protocol/src/]
lib.rs    b0b9d7ef3d7d45e3
codec.rs  bf8612a000e4ccfd

[driving-simulator/crates/godot-bridge/src/]
lib.rs         30885a8b903979d5
streets.rs     cd569c0c7c8999ff
route_work.rs  cfe41b26b45b1203

[driving-simulator/game/]
streets.gd                       9637556578eb046e
tests/street_drawing.gd          9bb6415c5238af20
tests/route_display_queries.gd   d19ff4f0c8d26d51
main.tscn                        182b3989c0f1b294

[driving-simulator/game/tests/]
street_drawing.tscn         61d4b63e8545db0e
row_gone.tscn               14864e3ccdb010c1
contact_details.tscn        b0ffb273135882d8
traffic_frames.tscn         8fd3e4b9d6a6100c
traffic_pictures.tscn       e2c6d27c2e0fdb29
zebra_follows_road.tscn     ae1fddcb24a61a5d
picture_output.tscn         68efed5eba0036e2
paths.tscn                  b8c10c663b0b3f7e
screen_sizes.tscn           8c2bdf62216c65d6
route_display_queries.tscn  da51e660a159d9c0
```

[D-0098]: http://127.0.0.1:4400/decisions#D-0098
[D-0184]: http://127.0.0.1:4400/decisions#D-0184
[D-0188]: http://127.0.0.1:4400/decisions#D-0188
[T-2107]: http://127.0.0.1:4400/t/T-2107
[T-2179]: http://127.0.0.1:4400/t/T-2179
[T-2234]: http://127.0.0.1:4400/t/T-2234
[T-2236]: http://127.0.0.1:4400/t/T-2236
[T-2266]: http://127.0.0.1:4400/t/T-2266
[T-2280]: http://127.0.0.1:4400/t/T-2280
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
[System model]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md
[Module contracts]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md
[Road network]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/README.md
[Original lines and subdivisions]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/lines.md
[Generator]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-world/generator.md
[Simulation]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md
[Messages]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md
[Faults]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md
[Traffic]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/README.md
[driver decisions]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/driving.md
[traffic checks]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/checks.md
[Step cost]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/step-cost.md
[Game]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md
[drive]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md
[game checks table]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md
[screen checks]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md
[documentation rules]: http://127.0.0.1:4400/docs/page?file=docs/tooling/documentation-rules.md
[review procedure]: http://127.0.0.1:4400/docs/page?file=docs/tooling/reviews.md
[workflow]: http://127.0.0.1:4400/docs/page?file=docs/tooling/workflow.md