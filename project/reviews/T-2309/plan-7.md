# T-2309 plan 7

## What changed from plan 6

I accept the disagreement and all four missing items in `project/reviews/T-2309/plan-6.answer.json:1`.

| Finding | Resolution |
|---|---|
| A rounded direction can turn arrival into passage and consume a pending red prematurely | §6.2 defines one signed plane using the exact, unnormalized authored vector and the exact midpoint of the paint. Passage, crossing order, reversal, approach and paint shift share it. |
| Missing diagonal regression | §6.2 gives the positions, both endpoint orders, expected fault memory, subsequent ticks, completion and restore tests. I reproduced both arithmetic failures. |
| Undefined parallel intersections | §4.3 checks the denominator before division and covers parallel, overlapping, degenerate and mixed-incidence cases. |
| Protocol version occupied | §6.5 uses the current sources. Version 14 carries vehicle class and mirrors. The next available version is 15. |
| Stale baseline | §§1 and 9 distinguish the earlier and current binaries, output digests and page sizes. §1 gives the exact five simulation-test filters. |

I retain the stored representation, load-time fold, exact occurrence keys, single station calculation, shared traffic distance cursor, restricted neighbour certificates and rollout from plan 6.

I found one further compatibility question. Exact geometric comparisons put two historical projection fixtures precisely on their boundaries. Their original binary32 comparisons gave different answers. §3.4 preserves the historical reproductions, specifies the exact geometric answers and identifies the decision needed before changing those existing reference answers.

**[T-2309] is a design task.** Its build leaves every production answer unchanged, including the demonstrated failures. The implementation children have their own reviewed plans and build verdicts.

## 1. Still needed

**Still needed, with part of the infrastructure delivered.**

`project/tasks/T-2309.md:5–30,59–67` is an in-progress, medium-sized design task. Technical documentation is pending, public documentation is unnecessary and there is no linked specification. `project/work/T-2309.md:5–15` records rounds 1–4 without a build verdict. Rounds 5 and 6 also returned `revise`.

[D-0184], `project/decisions/D-0184.md:30,38–44,86–87`, settles the target and the interim treatment of discrepancies.

[T-2328] is done. The cutter now matches complete intersection lists across neighbouring lanes, reverses opposing lists, filters whole rows, measures materialized pieces and names corresponding neighbours (`R/transform.rs:96–108,204–359`).

It still selects interior vertices by rounded binary32 station (`R/transform.rs:212–223,332–337,471–476`). A cut just beyond a corner can delete that corner from both pieces.

Other outstanding evidence:

- `R/lib.rs:25–30,49–90,112–122,252–279` has no persistent original-to-piece correspondence.
- `R/transform.rs:9–33,35–201` materializes new geometry and rewrites references and route positions.
- `R/locate.rs:37–151,197–211,443–513` accumulates binary32 distances and uses station differences as geometric segment lengths.
- `R/pack.rs:9–12,36–75` persists format 2.
- `R/tests.rs:900–926` still expects the known bend discrepancy.
- The [system model], lines 191–218, requires subdivision independence, one ahead walk and checked ownership. Rule 13's gap list names only the painter.

[T-2236] is done. Its ordinary shortest-distance walk and cost regression must survive the migration (`R/locate.rs:329–369,538–610,650–746`, `project/work/T-2236.md:14–22`).

### Baselines

I independently decoded the existing district pack and recomputed its fingerprint. It is format 2, 12,598 bytes with a 12,581-byte body, FNV-1a `c8d40bfd0edbb880`, 47 lanes, 62 connectors and 11 junctions.

The following are prebuilt evidence, without a rebuild.

| Executable under `A/target/debug/` | Plan 6 baseline | Current SHA-256 prefix | Current result |
|---|---|---|---:|
| `deps/road_network-96e2c65d59836d98` | `dc3d5493946a12df` | `dc3d5493946a12df` | 24 passed |
| `deps/district_gen-294aed6c0c884dd3` | `2e328123ebba32bb` | `2e328123ebba32bb` | 25 passed |
| `deps/traffic_setup-9a9a119740c242b8` | `a1e12922b0cc3e26` | `5fb45807f0eac337` | 7 passed |
| `deps/sim_core-66555dde34081c18` | `f0ee97a37f913d68` | `799ac9fdc98b0bd0` | 59 passed |
| `sim-headless` | `ca32f97d7a438097` | `580ff13d4728f9fc` | 38 drives passed |

Run the first two test executables from their respective crate directories and the other two from `A/crates/sim-core/`, using absolute executable paths and `--test-threads=3`. Only the last test binary takes filters, all in one invocation:

```sh
--test-threads=3 \
  'route::' \
  'street::' \
  'traffic::tests::anticipation::' \
  'does_not_depend_on_how_the_lanes_are_cut' \
  'the_arrivals_routes_do_not_depend'
```

The 115 passing tests include the expected bend failure.

Both drive baselines comprise 38 sorted scenario files and 86,725 tick rows. SHA-256 over concatenated, unmodified stdout, including final state hashes:

```text
Plan 6   a9482fc5df380c64c6221ec2445ae31c2785ecda459661c4662a4a7c40b1b2a8
Current  2ed5ead90afcdc4d2cf6f64203d8af27e9a3723ce40dc76b5abd6ef92afd3070
```

The current digest matches the round 6 reviewer. Removing just ` state_hash=[0-9a-f]{16}` gives `8eb606179d45012409f4c6510442fea8829635d30b9808a5e22784f80cfa11f2` for the current run. The two full digests alone establish no physical difference.

I found 18 changed prefixes among plan 6's 142 entries. Seven documentation pages, the sedan data, seven Rust files and three executables changed. §9 gives current documentation measurements.

I independently reproduced the diagonal, lateral, coincident-station, clearance, braking and 512-graph arithmetic below. I wrote nothing, used no network and ran no build or Godot session.

**Paths throughout this plan.** `A` means `driving-simulator/`. `R`, `D`, `C`, `P` and `B` mean the respective `src/` directories under `A/crates/{road-network,district-gen,sim-core,sim-protocol,godot-bridge}`. `S` means `A/crates/sim-server/`, `G` means `A/game/`, `M` means `docs/driving-simulator/` and `Y` means `project-tracker/`.

## 2. Scope, rollout and boundaries

### 2.1 Exactly what lands

The separate review run archives this plan and its answer using:

```sh
project-tracker/bin/plan-review T-2309 --plan <plan-7-file>
```

Record the actual verdict and conditions in the work log before implementation. A further `revise` requires another planning round.

| Task | Deliverable |
|---|---|
| [T-2309] | Reviewed mapping and rollout, executable independent reference types and tests, reproduction commands and results, three technical pages, city and pilot interfaces. No production Rust, pack, protocol or game changes. |
| [T-2310] | Legacy Rust reproductions and measurement baselines first. Then production stored types, exact occurrence arithmetic, checked construction, format 3, generator and transforms, validation, preparation, load-time fold, required caller migrations and regenerated pack. |
| [T-2311] | Original-line queries and consumer migration under §6. Resolve structural and numerical cases, route and traffic behavior, judgement, recording compatibility and reviewed bridge changes. |
| [T-2312] | Marking ownership, runs, cycle origins, bridge drawing records and rendered evidence, coordinated with [T-2179] and [T-2266]. |
| [T-2308] | Integrated evidence and closure of every outstanding subdivision discrepancy. |

These assignments follow `project/tasks/T-2308.md:65–68`, `T-2310.md:63–67`, `T-2311.md:75–79` and `T-2312.md:66–69`. Each implementation child records its own reviewed plan and `build` verdict.

[T-2306] owns the numerical discrepancy register. Structural cases retain their individual tasks and unconditional physical answers.

### 2.2 Boundaries under [D-0098]

Apply `project/decisions/D-0098.md:26–35` and the [module contracts], lines 113–145,184–234.

| Owner | Owns and supplies | Consumes |
|---|---|---|
| `road-network` | Original geometry, checked correspondence, storage, stations, `Point`, `Link`, `Location`, `RoadMap`, physical ordering, distance queries and drawing facts | Authored records and bounded stored records |
| `district-gen` | Canonical description, genuine changes, routes and construction of checked stored roads | Road-network construction and coordinate interfaces |
| `sim-core` | Vehicle matching state, progress, judgement, faults, traffic decisions and snapshots | Prepared map, `Location`, original references and queries |
| `traffic_map` | Immutable entries, exits, crossing stretches, curves, priority and clearance checks | Road-network, `Profile`, `TrafficConfig`, `DT` |
| `traffic_data` | Versioned driver data | `serde` and `toml` only |
| `sim-server`, `sim-protocol` | Translation of selected state, deliberate wire contracts | Public simulation readings and protocol-owned types |
| `godot-bridge` | Cached route plan, drawing conversions, read-only answers and test counters | Simulation, protocol and server interfaces |
| Godot | Meshes, labels, display formatting and input | Bridge readings |

Keep the mapping private to road-network, initially in `mapping.rs` with tests beside it. Apply the simulator's single-file module exception and size rules. Keep `R/../Cargo.toml:1–12`'s independence from generation and Godot. No new crate is necessary for the design.

A replacement map must reproduce checked ownership, original references, distance and geometric-order contracts, drawing results and named refusals. A replacement renderer needs the drawing records, selected state and route answers. Rust remains the sole authority for driving, progress and faults.

The persistent migration is the road pack. Saved simulation layouts change where consumer fields change. Existing build and world safeguards reject incompatible recordings. A changed wire shape requires an explicit protocol version change.

The blast radius includes generation, pack readers and writers, geometry-dependent fixtures, map matching, route display, judgement, traffic, painting, city-road design and the lane-change pilot. Vehicle physics, input authority, country rules and driver policy stay unchanged.

## 3. One original line, one coordinate

### 3.1 Records

An original is a directed lane or junction path with its complete authored centre and tagged `Link`. Preserve every authored vertex in order, including repeated nonconsecutive coordinates.

A real change of speed, marking, street, direction, neighbour or connectivity remains authored. An artificial boundary creates no driving event.

These are proposed production types and the corresponding reference types built in [T-2309]'s evidence.

| Type | Meaning |
|---|---|
| `Key { segment, parameter }` | Exact position in one original's travel order |
| `Occurrence { on, key }` | Original `Link` and key |
| `Station` | Finite binary64 metres along that original |
| `PieceId(u32)` | Stored lane-piece identity, distinct from `LaneId` |
| `Span { owner, from, to }` | Ordered keys on one original lane |
| `PathSpan` | Ordered keys nested under one original connector |
| `Sample` | Additional key and role |
| `RawHit` | Cutter, incident authored segment, exact parameter, physical intersection |
| `StoredSide` | Marking and complete boundary or neighbour facts |
| `Visit` | Original link, covered range, endpoint references and following transition |
| `Stored` | Immutable checked wire representation |
| `PreparedLine` | Authored geometry, segment geometry and cumulative stations |
| `StopPlane` | Authored final vector, squared length and doubled paint midpoint |
| `Checked` | Validated correspondence, folded network, prepared data and verified fingerprint |

Store each authored centre once. Require exactly one lane-facts record per lane span. A connector retains one junction, control, turn, width, centre and logical movement regardless of its spans.

Only the private decoder holds unchecked records. No consumer receives an incomplete `Network`, empty centre or unchecked piece lookup.

### 3.2 Exactly one station calculation

Treat each binary32 coordinate as an exact dyadic value when establishing an occurrence.

Prepare segment geometry and cumulative stations once in travel order. Promote endpoints before subtraction. Use IEEE binary64 round-to-nearest, ties-to-even after each elementary operation, without reassociation or fused multiply-add.

```text
S[0] = +0
e = B - A
g = sqrt(e.x * e.x + e.z * e.z)
S[i+1] = S[i] + g
```

Prepare the metric direction from `e/g`. Retain the authored interval `[S[i],S[i+1]]`. Never use the difference between rounded cumulative stations as a geometric divisor.

For an exact parameter `p/q` use one interpolation:

```text
station(i,p/q) = RN64(((q-p) * S[i] + p * S[i+1]) / q)
```

The expression inside `RN64` is the exact affine combination of the two stored binary64 values. Return the array entries directly at endpoints.

Every producer uses this function.

1. Authored vertices use their array entries.
2. Projections supply the exact clamped ratio `dot(P−A,E)/dot(E,E)`.
3. Cutters supply `cross(C−A,D−C)/cross(E,D−C)` after §4.3's intersection checks.
4. Samples supply `k/n`.

Here `E` means the **exact** dyadic endpoint difference. Keep it distinct from the rounded metric vector `e`.

Never recover a station from a rounded intersection, sample point, piece-length sum or local round trip. Store raw cutter geometry separately.

This replaces the competing calculations at `R/locate.rs:61–73,197–211,443–513` and `R/transform.rs:319–359,467–503,513–527`.

### 3.3 Exact domain, endpoints and conversion

Use reduced nonnegative rationals with positive denominators and exact comparison. Canonicalize `t=1` to the following segment's `t=0`, except at the line's final endpoint. Retain incident segment identity separately for tangents and witnesses.

Scaling finite binary32 coordinates by `2^149` makes them integers below `2^277` in magnitude. Differences need at most 278 magnitude bits. Dot and cross products need at most 557. Allow 576-bit geometric components. Comparing products requires wider intermediates.

With `u32` vertex counts, total length stays below `2^163`. Scaling binary64 station inputs by `2^1074` therefore permits 1,280-bit metric-ratio components. These are bounds on stored components. [T-2310] must prove intermediate widths for mixed products, reduction, comparison and correct rounding.

The reference uses arbitrary-precision integers and fractions. For production measure a checked small-integer path with exact fallback. A failed fast-path bound transfers the calculation to the fallback before any decision. No platform-dependent transcendental operation enters the simulation.

Require finite points, at least two vertices, positive geometric lengths, finite derived geometry and strictly increasing authored stations. Name the original and segment on failure.

Exercise `(0,0),(1024,0),(1024,0.00005),(1024,1)`, a first segment of `1e−23` m, opposite extreme coordinates and a positive segment too small to advance a large binary64 prefix. The first two survive station preparation. Distinguish representability failures from loading-resource refusals.

For a span `[a,b]` in exact key order:

- `Owner::Start` uses `[a,b)`, with the final endpoint on the last piece.
- `Owner::End` uses `(a,b]`, with zero on the first piece.
- Require strictly increasing coverage keys. Never merge nearby keys by distance.
- Samples may share rounded stations. A positive metric span also requires `station(a)<station(b)` or a named `UnrepresentableSpan` refusal.
- One-ULP metric spans remain legal, including spans whose two physical points round alike.

`to_local(occurrence,owner)` returns the piece, tagged original occurrence, authoritative station and local `s−station(a)`. Its inverse recovers the original occurrence exactly.

A bare metric lookup uses the stored authored interval and the exact ratio of the binary64 inputs. A bare local lookup returns the stored boundary key at either endpoint and otherwise performs a checked conversion, rejecting an interior value that cannot be represented inside that span. Identity-sensitive operations retain the tag.

Test distinct keys rounding to the same station on opposite sides of a boundary. Retain the lossy binary32 inverse `6.224050521850586 + 43.562889099121094 → 49.78694152832031` for an original `49.78693771362305`.

### 3.4 Projection, incidence and physical order

`Location` stays a road-network type. The simulation saves it in `C/road.rs:10–33,49–75`. Retain original link, occurrence, station, incident tangent, signed offset and endpoint classification sufficient for restore and ownership.

Replace the common selection behind `project`, `locate_on`, `locate_lane`, `locate_connector` and `locate_along` (`R/locate.rs:214–265,373–513`).

For every authored segment compute exact `V=P−A`, `E=B−A`, `N=V·E`, `Q=E·E` and `X=cross(E,V)`.

| Predicate | Exact calculation |
|---|---|
| Incidence | `X=0` and `0≤N≤Q` |
| Projection | `clamp(N/Q,0,1)` |
| Before or beyond | Compare `N` with zero and `Q` |
| Squared gap | `V·V` before, `(P−B)·(P−B)` beyond, `X²/Q` inside |
| Signed side | Sign of `X`, with collinear exterior using the existing nonnegative convention |
| Width, nearest, equal gap | Compare nonnegative squared quantities by cross multiplication |
| Direction order | Compare signed components of `E/√Q` by signs and squared cross-products |

An exact hit has zero offset and returns its input point. A rounded zero never establishes incidence.

Coalesce adjacent endpoint projections of the same authored vertex before ranking distinct occurrences. Preserve the outside-bend bisector (`R/locate.rs:414–451`). For displacement `V`, compare the sign of `V·E₁/√Q₁ + V·E₂/√Q₂`. Equal signs settle it. Opposite signs require comparing the squared numerators times the other denominator. A negative result selects incoming, otherwise outgoing.

Among eligible distinct occurrences compare exact squared gap, existing signed-side preference, direction, complete directed original geometry and earliest occurrence along that original.

Apply these rules across joined originals too. Preserve later-lane ownership at a genuinely shared plain endpoint, the outside-bend rule and before/after exclusions. A displaced join within the connection allowance creates no artificial incidence. A nonincident candidate cannot displace a true hit.

`point_at` retains the incoming tangent at an interior vertex. A metric request uses the stored interval. An occurrence request uses the exact parameter. Return authored endpoints directly. Round a returned drawing point only at the public point boundary.

**Historical lateral compatibility.** `R/locate.rs:29–34,473–499` currently makes nonzero lateral comparisons in binary32. Preserve that reference explicitly in the evidence, including the uncut calculation and the historical cut calculation. Round subtraction, division, multiplication, addition and square root individually to binary32, with the original operation order:

```text
u = (B−A)/length
v = P−A
along = v.x*u.x + v.z*u.z
foot = endpoint if clamped, otherwise A + u*along
across = u.x*v.z − u.z*v.x
r = P−foot
gap = sqrt(r.x*r.x + r.z*r.z)
```

Also reproduce plan 6's corrected geometric divisor with its explicitly rounded binary32 lateral operations.

I obtained the following results independently.

| Fixture | Original binary32 | Historical subdivision | Exact geometry |
|---|---|---|---|
| Width 3.25, `(0,0)→(9,12)`, insert `(3,4)`, query `(2,5.375)` | `1.6250001192092896`, outside | `1.6249998807907104`, inside | `1.625`, inclusive edge |
| Width 3.75, `(0,0)→(12,9)` and `(−2.25,3)→(9.75,12)`, split at 5, query `(3.375,4.875)` | First wins at `1.874999761581421` versus `1.875` | Second wins the signed-side tie | `+1.875` and `−1.875`, second wins by signed side |

`project/tasks/T-2306.md:70–82` asks to preserve the original owner. The [road network], lines 136–142, gives the signed-side rule for equally near lanes. The general exact-predicate direction and those two historical classifications cannot all be obtained from exact Euclidean distance with the current inclusive-width and tie rules.

**Decision needed before changing these classifications.** I recommend the exact geometric predicates above, preserving the historical results as separate diagnostic evidence. The alternative is an explicitly approved compatibility rule for nonzero lateral comparisons, specifying its exact binary32 semantics and consequences. Record the choice with the affected tasks before [T-2311] changes the answers. Until then preserve the existing assertions, report the conflict and prohibit automatic rebaselining. Never permit either answer within a margin.

**Competing projection regression.** Use binary32 `P=(0.6,0.8)` and:

```text
(0,0) → (3,4) → (P.x−0.5,P.z) → (P.x+0.5,P.z)
cutter = P−(3/32,4/32) → P+(3/32,4/32)
```

Segment 0 misses by exactly `1/83886080` m but produces a binary32 zero gap. Segment 2 contains P at `t=1/2`. I reproduced the required station `9.818564551494314`, bits `4023a31ae494aa7d`.

Require segment 2, direction `(1,0)`, zero offset, the unique cutter hit, coincident sample, forward owner on the second piece at zero and end owner on the first at its length. Preserve the rejected first candidate at `1.0000000238418578` as evidence. Test lanes, connectors, candidate permutations, both transform orders and checked decoding.

On `[(0,0),(2,0),(0,1),(0,0),(2,0)]` at `(1,0)`, keep both genuine occurrences and select the earlier one when the remaining preferences tie.

At `(0,0)→(1024,0)→(1024,0.1)` require the exact unjoined endpoint, tangent `(0,1)`, zero offset and no past-end result. Today's tangent magnitude is about `1.00024426`. Test both incident sides and every district vertex. The proposed final station of district connector 16 is `15.925372801269447` m.

### 3.5 Tolerance

For equivalent accepted subdivisions require bit-identical stations, returned points, directions and offsets, and exact discrete answers under the original bijection.

The single interpolation rounds once to binary64. Its error relative to the exact affine combination of the stored endpoints is at most half the applicable spacing. Test ties, exponent transitions and subnormals with exact rational arithmetic.

No separate continuous measurement allowance is requested. There is no universal error bound against an arbitrary mathematical polyline. A later allowance requires a documented coordinate, count and length domain, measurement algorithm and tested bound in the compared units.

The 5 cm join allowance and physical safety clearances remain model predicates.

## 4. Validation, transforms and folding

### 4.1 Independent equivalence

Two representations correspond when a supplied bijection preserves directed authored vertices, meaningful transitions and ordering, widths, kinds, limits, streets, no-entry flags, complete sides, connectivity, movement controls, junctions, conflicts, plans, signs, zones, bays, crossings, areas and ordered route occurrences.

Piece counts, identifiers, artificial sample sets and corresponding piece references may differ.

Test separately:

1. Repartitioning and renumbering pieces.
2. Renumbering originals with every reference remapped.
3. Independently authored geometry, including a dense curve, which receives its own validation and no subdivision-equivalence guarantee.

Construct expected originals independently of the fold. Check stored facts, keys and witnesses against those records. Compare the normalized folded `Network` with the independently expected records, followed by physical query and downstream verdict comparisons.

Mutate an authored vertex, marking, real edge and route visit independently. Each mutation must fail the relevant comparison even when two folds agree.

### 4.2 Validate before discarding information

Extend `R/lib.rs:281–374,397–466,499–741`.

| Invariant | Check |
|---|---|
| Shape | Representable counts, exact vector correspondence, one facts record per lane span, nonempty original covers, typed references checked before dereference |
| Coverage | First key exactly zero and last key exactly the final endpoint for **every** lane and path. Forward finite intervals, in supplied travel order, exact adjacency, no gaps, overlap or duplicate intervals |
| Artificial chain | One chain per original, inverse predecessor/successor references, every piece visited once, no branch, orphan, foreign edge or internal cycle. A declared genuine return remains legal |
| Facts | Equal normalized attributes throughout a lane. Distinguish `Kerb`, `Median` and neighbour, including orientation and marking. Preserve differing facing markings |
| Connectivity | Genuine links leave last pieces and arrive at first pieces. Validate reciprocal references, connector endpoints, stop-line carriers, junction ownership, conflict pairs, controls and signal groups |
| Attached objects | Validate original ownership and supplied piece references, crossing membership and orientation, polygon and signal facts. Deduplicate crossing references by first original occurrence. Preserve the 5 cm and 12 m checks |
| Samples | Canonical ordered keys within the original. Merge roles only for identical occurrences. Preserve every authored vertex |
| Routes | Validate both endpoint types, key ranges, visit covers, real transitions and lateral correspondence under §5.2 |

Use exact orientation and interval predicates for geometric ownership and intersection checks, including `R/lib.rs:745–783` and `R/locate.rs:633–648`. Keep the existing alignment threshold and polygon inclusion convention. Avoid computing an approximate intersection before testing a side.

Negative cases include a single interval `[next_up(0),L]` for each original kind, wrong final endpoint, reversed or overlapping intervals, noncanonical ratios, zero denominator, bad segment, collapsed or overflowing stations, unequal vectors, invalid indices in each chain direction, hidden limit changes, `Kerb`/`Median` substitution and inconsistent route ownership.

Run `Network::check` through an identity subdivision. Check direct construction and decoding through the same applicable invariants. Test malformed serialized bodies with **correctly recomputed fingerprints**.

The checked constructor prepares original lines once, validates correspondence against their arrays, folds and transfers those arrays to `RoadMap`. Move each centre into its original `Lane` or `Connector`, restore real references and meaningful ordering, and retain compact interval, witness and sample indexes for inspection and drawing.

Eliminate the generator's discarded complete map construction at `D/lib.rs:188–201`.

### 4.3 Grouped cutting

Preserve [T-2328]'s group behavior at `R/transform.rs:243–359,365–400`.

For lane segment `A→B` and cutter `C→D`, compute exact `E=B−A`, `F=D−C`, `W=C−A` and `den=cross(E,F)`.

- `den=0` returns no transverse hit before division. This includes parallel disjoint segments, collinear overlap and a zero-length cutter.
- Otherwise compute `t=cross(W,F)/den`, `u=cross(W,E)/den`, normalize the denominator sign and require both ratios in `[0,1]`.
- Retain the incident segment, exact ratio and exact intersection. Round each physical coordinate once to binary32 for the raw point. Preserve an authored endpoint directly when the hit is at one.

`parallel_cutter_has_no_certificate` exercises all three zero-denominator cases, reversed endpoints and a shared vertex with one collinear incident segment and one transverse segment. Count only the transverse report in the last case. Coalesce two transverse reports of the same authored vertex once. A collinear report never manufactures a certificate.

For each requested cutter:

1. Establish orientation parity over the reciprocal beside component, using canonical physical orientation.
2. Find every intersection in authored order. Preserve genuinely repeated occurrences.
3. Reverse opposing lists, require equal counts and zip the **complete lists before filtering**.
4. Visit candidate rows in canonical physical order. Retain a row only when it is strictly interior and ordered, survives the skew check and leaves sufficient room on every member.
5. Check both the authoritative metric interval and the physical geometry made from raw endpoints and strictly interior authored vertices.
6. Assign neighbours by corresponding ordinal, reversed where necessary.

Use exact differences of stored stations for the metric minimum. For the physical minimum use squared distance on a single segment. For several segments the offline reference bounds the sum of square roots with rational intervals and resolves equality explicitly. The materialization audit supplies no driving distances.

Keep the default 0.5 m minimum (`R/transform.rs:465`). Explicit subdivisions have no cutter minimum.

**Remaining corner loss.**

```text
original = [(0,0),(1024,0),(1024,1)]
cutter   = [(1023,2^-15),(1025,2^-15)]
```

The raw intersection is `(1024,2^-15)`. Its current binary32 station is 1024, the corner's station. Both pieces pass the minimum. The strict partitions at `R/transform.rs:218–222` omit `(1024,0)` from both.

The new ordering is `(1,0)<(1,1/32768)`. The hit's station is `1024.000030517578125`, bits `4090000008000000`. Require the actual materialized sequences:

```text
[(0,0),(1024,0),(1024,2^-15)]
[(1024,2^-15),(1024,1)]
```

Assert these before folding, after decoding the correspondence and independently of the retained original centre. Add cuts on both sides of vertices, exact vertex cuts, repeated cuts, nearby representable values and both transform orders.

**Neighbour proofs.**

| Wire form | Meaning |
|---|---|
| `LineWide(LaneId)` | General reciprocal original neighbours with orientation. Unequal partitions and multisegment originals are legal. No paired-piece claim |
| `CertifiedPair(PieceId)` | Entire reciprocal component of single-authored-segment originals, with a unique intersection on every member for every retained common row |

For certification validate uniform mode, component membership, common minimum, ordered cutter rows, one witness per member per boundary, raw point and key, reciprocal piece references, orientation and ordinal. Reject missing, extra or nonunique witnesses and every certified multisegment member. Never downgrade a bad certificate silently.

General cutter-created pieces retain indexed raw witnesses. Validate each on its named segment. Complete repeated-occurrence correspondence remains an offline transform obligation.

Retain the repeated-intersection fixture:

```text
A = [(-10,0),(10,0),(10,10),(-10,10),(-10,20),(10,20)]
B = [(-10,3),(7,3),(7,7),(-13,7),(-13,23),(10,23)]
cut = [(0,-5),(0,30)]
```

The station pairs are `(10,10),(40,28),(70,70)`. Authentic A10 and B70 witnesses cannot establish a pair. Exercise a minimum that drops rows, prove complete matching offline, round-trip line-wide records and refuse the false certificate with a valid fingerprint. Even the correct multisegment pairing is outside the certified representation.

Preserve `D/tests.rs:509–557`'s district witness. Zero-based cutter 237, seed `0x5EED_2280`, count 240, hits lanes 37 and 38 at common raw `x=−51.99472427368164`. Historical station reconstruction gives `−51.994720458984375` and `−51.99472427368164`. Assert the common raw x before and after decoding.

An editing operation retains its entire requested cutter set, including rejected candidates, and the common minimum. Recompute from the deduplicated union in canonical order. Serialization retains accepted boundaries. Further subdivision of a loaded partition preserves those boundaries. Reoptimizing with previously rejected candidates requires the editing history.

### 4.4 Densification

For each authored segment use `n=max(1,ceil(length/step))`, with the ceiling determined by exact squared comparisons against multiples of the positive binary32 step. Preflight representable counts, output bounds and allocation. Use exact `k/n` keys for `1≤k<n`. Merge sample and cut roles by key.

Test repeated operations, candidate permutations, cut-then-densify and densify-then-cut. Preserve all original vertices and compare complete corresponding key and role sets.

Retain seed 39 and the skew case at `R/tests.rs:626–713`. Retain the twelve seeds from `0x5EED_2280` in steps of two, counts 60, 240 and 600 and both orders. Keep the full quiet-route comparison at `S/tests/scenarios.rs:511–589`.

## 5. Worked coordinates

### 5.1 Lane and junction path

Build a complete checked network with reciprocal connections, a valid junction, an adjoining lane and a crossing.

| Original | Authored points | Stations m | Facts |
|---|---|---|---|
| A | `(0,0)→(800,600)` | `0,1000` | 50 km/h, broken boundary |
| B | `(800,600)→(800,700)` | `0,100` | 30 km/h, solid boundary |
| J | `(800,700)→(800,703)→(804,706)` | `0,3,8` | Left turn from B to C |
| C | `(804,706)→(904,706)` | `0,100` | Departure |

The route `[A,B,J,C]` starts at A20 and ends at C50. The junction instruction is `1000−20+100 = 1080` m ahead, excluding J (`C/route.rs:203–225`).

Use these exact perpendicular cutters on A, extending along the same lines where required to cover a neighbour:

```text
251       (202,149)         → (199,153)
370       (299,218)         → (293,226)
370.25    (299.125,218.25)  → (293.125,226.25)
```

Their equations satisfy `4x+3z=5s`.

At minimum 0.1 m the intervals are `[0,251]`, `[251,370]`, `[370,370.25]`, `[370.25,1000]`. Only the last has genuine successor B. At minimum 0.5 m the two close cuts cannot both survive.

At 370 the forward owner starts at zero and the end owner ends at local 119. A370.5 is local 0.25 on the final fine piece. Convert each tagged result back to its original occurrence. At 1 m sampling A has 999 additional integer stations. Samples 251 and 370 coincide exactly with the corresponding cut keys.

Keep the historical cutters separately. I reproduced:

- `(208,141)→(193.60000610351562,160.20001220703125)` has exact parameter `197394487/786432200`, station `251.00000610351407`. Its rounded intersection equals the exact 251 m cutter's point. Their keys differ.
- `(303.3999938964844,212.54998779296875)→(288.9999694824219,231.75)` gives `370.2499816894562`, compared with the historical `370.2499694824219`.

On J cut through the authored vertex `(800,703)` and across `x=802` at `(802,704.5)`. Require `[0,3],[3,5.5],[5.5,8]`. J4 is local 1 on the middle interval, J6 local 0.5 on the last. Assert both ownership conventions at 3 and 5.5 and the outer endpoints.

J's complete station union at 1 m sampling is `0,1,2,3,4,5,5.5,6,7,8`. Preserve one authored vertex at 3. J5.5 projects with zero offset. `point_at(J,4)` gives `(800.7999877929688,703.5999755859375)` at binary32 point precision.

Check one `paths_ahead` result for J at 1080, the left instruction, radius about `5.540264835` m and curve speed about `3.328742956` m/s from J0, J4 and J8 with lateral acceleration 2 (`C/traffic_map.rs:340–364`, `A/data/traffic/default.toml:52`).

Keep A and B distinct. Reject artificial limit or marking changes. Preserve original neighbours under unequal explicit subdivision. Normalize a crossing naming several pieces.

**Coincident occurrences.** Test each geometry as a lane and connector, with horizontal cutters through the indicated hit.

| End from `(0,0)` | Exact hit at `t=3/4` | Sample | Rejected plan 4 projection/cutter bits | Required binary64 station |
|---|---|---|---|---|
| `(6,23)` | `(4.5,17.25)` | 18 of 24 | `418e9e4d / 418e9e4e` | `4031d3c9b3d77f00` |
| `(5,71)` | `(3.75,53.25)` | 54 of 72 | `4255870c / 4255870b` | `404ab0e168cbf6fc` |

Require one key with projection, cutter and sample roles, both ownership conventions, immediate neighbouring keys, repetition, both orders and checked round trips. Today's projection arithmetic gives `418e9e4e` and `4255870a` respectively. Record those separately from the rejected formulas.

### 5.2 Visits and lateral transitions

`R/lib.rs:499–510,690–733` currently accepts more than the generator intends.

Use one validator for generated, direct and decoded routes. Require a nonempty route, lane endpoints, in-range occurrences and strictly forward progress for a single visit. The single-visit condition is a new whole-line restriction. Validate compact first/last piece references against owner ordinals, and explicitly expanded covers where supplied.

Classify each transition once.

- A declared real end link takes precedence, including a genuine return to the same original.
- A connector must name the stated incoming and outgoing original.
- A lateral transition requires reciprocal same-direction neighbours, a proved forward cross-section correspondence and permissive departure-facing markings throughout the crossed sides.

For generated straight lanes derive the common directed axis and corresponding coverage from the authored geometry (`D/lanes.rs:279–344`). Intersect it with route start, end and genuine-transition constraints. Reserve `MOVE_OVER_M=20` m per move in route order, without backward or overlapping windows. Preserve the latest eligible stretch rule at `D/extras.rs:611–719`. Replace its independent length calculations at `:576–608,680–691` with the shared preparation.

For more general lateral geometry require explicit validated monotone correspondence. Refuse an unsupported move by name. Unequal neighbouring coverage remains legal on the road.

Parallel 60 m lanes with cuts at 20 and 40 on A and at 25 on B provide the worked example. A10→B50 has shared travel `[10,50]`. Draw the move over `[20,40]`, reaching B50 after 40 m. Preserve two logical visits. Their full available covers expand to three and two pieces respectively. Count the lateral travel once.

Reject A30→B10, equal endpoints, insufficient shared room, prohibited moves, omitted correspondence and impossible successive moves. Test starts and ends at cuts.

Retain `[R,R]` as two visits on a genuine declared return. Scored multi-lap progression needs separately defined semantics.

### 5.3 Repeated-vertex cycle

Use `project/tasks/T-2312.md:69`.

| Original | Vertices | Length m |
|---|---|---:|
| L1 | `(0,0),(15,−8),(15,0)` | 25 |
| L2 | `(15,0),(0,0),(15,8)` | 32 |
| L3 | `(15,8),(0,8),(0,0)` | 23 |

Cut at binary32 `x=0.00005`, across `z=−1…1`. The stations are approximately `0.0000566666652` on L1 and `14.9999500000013`, `15.0000566666652` on L2.

At minimum 0.5 m only the first L2 hit survives. At `0.00001` m all three survive. The tiny L2 interval retains its authored vertex at 15. Test both minima, repetition and permutations.

Binary32 `(1.5,0.8)` projects to L2 at approximately `16.70000000561` m. The chosen cycle origin in §6.6 gives phase approximately `1.70000000561` m and paint. Preserve the historical `5.69991` m gap reproduction.

### 5.4 City design and lane-change pilot

[T-2234], `project/tasks/T-2234.md:62–66`, `project/work/T-2234.md:5–9` and `A/city-plan.md:111–143`, needs an oriented coordinate for independent height, width and border profiles.

Supply `(Link,Key,Station)`, point, tangent, signed offset, original directed vertices and borrowed vertex stations. A future common road reference line must map explicitly to those coordinates. Levels, stacked ownership, curved cross-sections and visibility remain city-design decisions.

[D-0188], `project/decisions/D-0188.md:76–77`, fixes the lane-change direction. `project/work/T-2107.md:35–39` retains the pilot and waits for this series.

I decoded these district runs from the existing pack:

| Run coordinate `u`, m | Left, `x=1.625` | Right, `x=4.875` |
|---|---|---|
| `0≤u<40` | Lane 20, `s=u` | Lane 21, `s=u` |
| `40≤u≤85.125` | Lane 22, `s=u−40` | Lane 23, `s=u−40` |

Both follow `z=−408.25−u`. The inner marking stays broken. The 40 m join is genuine. Connector 16 turns left from 22, 14 goes straight from 22 and 15 goes straight from 23.

Supply paired ordered original ranges and checked run prefixes. At `u=40` forward owners are 22/23 at zero and end owners are 20/21 at 40.

A 4.5 m vehicle centred at `u=39.75` covers `[37.5,42]`, hence `[37.5,40]` and `[0,2]` on the two originals. Its nose is **43.125 m** from the junction. Test player and traffic footprints on both runs during a change.

The pilot's join endpoints coincide. The 5 cm connection allowance contributes no hidden distance. Displaced joins require validated cross-sections and a continuous clearance envelope before a place can use them. Artificial short pieces cannot change eligibility.

[T-2311] supplies coordinates and conversion fixtures. [T-2107] owns placement, place storage, indexed admission, intended turns, movement, interacting places, safe gaps until rear clearance, blocked fallback and restore. Its district and grid pilot must prove finite fallback, independence from storage and arrival order, no swaps, overtaking or overlap, and measured attempts, completions and misses with 100, 500 and 2,000 vehicles.

Pilot planning resumes against the interface when [T-2311] lands. The registered dependency on [T-2308] remains.

## 6. Consumer contracts and required tests

These are acceptance contracts for the implementation children. Their reviewed plans select the consumer algorithms.

### 6.1 Location and physical order

Normalize signed zero for comparison. Prepare physical ranks from complete finite original geometry. Use IDs only for addressing, deduplication and remapping.

| Query | Independent evidence |
|---|---|
| `length`, vertex stations, `point_at`, `project` | §§3 and 5, endpoints, repeated vertices, geometric tangents, competing projection and tagged local conversion |
| `locate_lane`, `locate_connector`, `locate_on` | Whole-original band and beyond-end semantics. Exhaustive versus grid search, exact incidence, bend, width and signed-side cases |
| `locate_along`, `run_around` | Independent shortest reach in each direction, strict expansion reach, one result per physical lane, asymmetric fork and loops |
| `on_carriageway`, `junction_at` | Original bands and actual areas. Pavement, training ground, median, bays and overlapping junctions |
| `plan_of`, light, limits and controls | Same original ownership, first applicable authored signal plan, amber, red-amber, signed limits and actual changes |
| `paths_ahead`, `stop_lines_ahead` | One walk, shortest qualifying results, full inclusive horizon and physical order |
| Labels and overlay | Original midpoint, geometric tie, genuine visits and exact endpoint clips |

Replace the ID-based exhaustive reference at `R/tests.rs:145–178` with the independent physical key. Retain its seeded 20,000 points and add connector, cell-edge and extreme arithmetic cases.

The spatial index must conservatively include every potentially eligible original. Evaluate the full projection of shortlisted originals. Verify every shortlist against exhaustive projection, including the exact probe cases in §6.2. Any later segment-shortlisting optimization needs an equivalence proof.

For equally distant paths use entry point, descending squared end displacement, directed centre geometry and incoming/outgoing geometries. For stop lines use the canonical endpoint pair followed by carrier geometry. Resolve equal entry starts by complete lane geometry while retaining meaningful authored movement order. Rank overlapping junction candidates by canonical polygon geometry with rotation and winding normalization.

**Genuinely ambiguous originals.** During setup sort complete keys and compare adjacent equal groups. When indistinguishable original owners make a consequential single choice impossible, return `AmbiguousOriginal` with the conflicting records before making a drivable map. Keep checked storage and drawing access available, including reciprocal coincident centres.

Test coincident originals with different controls, turns, limits and routes. Identical artificial pieces never trigger this gate. Multi-result queries preserve each logical item, comparing fully tied physical groups as multisets under the bijection.

### 6.2 Distance walks and faults

`R/locate.rs:267–292` shares first-visit state across directions. `:294–369,538–610` implements the bounded nearest-lane-end walk but still uses index order.

[T-2311] supplies one shared `ahead` traversal for paths and paint, original distances, shortest qualifying results, inclusive horizon and physical order. Keep the separate strict expansion convention for `run_around`.

Process the source's remaining distance as a partial visit. Permit genuine returns, including to a starting connector. Handle positive lengths that do not advance a binary64 sum. Replace the lower-index API comments and corresponding ring assertions at `R/locate.rs:294–329` and `R/tests.rs:1048–1110` together.

#### One signed plane for every stop-line predicate

The current shift uses a first paint endpoint (`R/locate.rs:120–128`). Validation permits either endpoint order and displacement within `JOIN_M` (`R/lib.rs:588–609,739–741`). Passage, reversal and approach currently perform separate arithmetic (`C/street.rs:224–305,757–806`).

For final authored segment `A→B`, paint endpoints `U,V` and front position `P`, prepare:

```text
E = B−A                     exact authored difference
Q = E·E                     positive
M2 = U+V                    twice the exact paint midpoint
H(P) = E·(2P−M2)            twice the signed numerator
J(P) = E·(P−B)              signed carrier-end numerator
```

Use exact subtraction, addition and products on the stored binary32 inputs. The paint plane passes through the **exact midpoint**, perpendicular to the authored approach. This gives one anchor for accepted displaced or slightly skew paint, independent of endpoint order. Keep both physical endpoints for drawing and validation.

| Question | Contract |
|---|---|
| Before, on, beyond | `H(P)<0`, `=0`, `>0` |
| Forward passage | `H(last)≤0<H(front)` |
| Crossing fraction | `−H(last)/(H(front)−H(last))`, positive denominator, exact rational comparison |
| Pending red reversal | After passage processing, consume a pending red on return to `H(front)≤0`, retaining today's equality convention |
| Remeasured distance to paint | `−H(front)/(2√Q)` |
| Paint shift from carrier end | `E·(M2−2B)/(2√Q)` |
| In the displaced-end region | `J(front)≥0` together with the qualifying paint-distance comparisons |

Never normalize `E` for a signed predicate. Neither `point_at`'s returned tangent nor a rounded metric distance establishes a plane side.

For an approach on the final authored segment use the same signed plane directly. For earlier segments and other originals, combine the shared cursor's distance to the carrier end with the signed shift. Keep genuine return occurrences distinct from the partial source. Apply nonnegative, stop-zone, amber and horizon checks before discarding occurrence information. Rank remeasured qualified paint by distance and physical order.

Compare `a+b/√Q` against a threshold by signs and squared integer products. Differences involving two such terms can be decided by isolating one radical and squaring with sign checks, then resolving the remaining one. Round metric output separately. Keep the shared `amber_needed_m` rule and its strict comparison (`C/street.rs:735–751`).

For ownership interpolate the crossing point at its exact fraction. Use the existing `PROBE_M=2×JOIN_M` behind it in the final authored direction. Normalize separately for this displacement. The exact probe has coordinates of the form `a+b/√Q`. Use these transient algebraic coordinates for `lane_under`'s geometric comparisons, with sign-aware squaring as above. They need no persistent occurrence encoding. A conservative shortlist includes the probe's enclosing coordinate interval. Rounded drawing coordinates cannot select a different owner.

Retain one `lane_under` and the common `approach_lines` walk. Include the local displaced-paint candidates before eligibility and shortest-result filtering, including a front between an end and its paint. Keep the same-direction stop entitlement of `one_line` (`C/street.rs:725–733`). Avoid an additional independent search for stop lines.

#### Diagonal regression

`diagonal_stop_plane_survives_endpoint_order_and_restore` belongs in the independent design reference, then `R/tests.rs` and `C/street_tests.rs` before the fold and after migration.

Use seed `0x5EED_2309`, a width-2.5 lane `(-3,-4)→(0,0)` and paint `(1,−0.75)→(−1,0.75)`, in both orders. Give it a valid matching control, connector, departure and junction as required by the case.

The approach vector is `(3,4)`. Its midpoint plane is `3x+4z=0`.

| Front | Exact `H/2` | Required result |
|---|---:|---|
| `(−3/64,−4/64)` | `−25/64` | Before |
| `(δ,−δ)` | `−δ` | Before |
| `(0,0)` | 0 | Reached |
| `(−δ,δ)` | `+δ` | Beyond |

Here `δ=2^-23`.

I reproduced the four front positions exactly with the binary32 arithmetic of `C/street_tests.rs:39–54`. The centre coordinates for the last three are respectively `(-1.4099998474121094,-1.880000114440918)`, `(-1.409999966621399,-1.8799999952316284)` and `(-1.4100000858306885,-1.8799998760223389)`.

At the centre, dotting the displacement from the first paint endpoint against the rounded binary64 unit vector gives `+2^-54`. Reversing the endpoint order negates it. At the beyond position the existing binary32 reverse dot returns zero.

Pin these two rejected calculations separately from the following physical assertions.

1. Move from before to the centre. No crossing, stop fault, red or cleared stop entitlement. Stand for the required time. Proceed legally after a stop.
2. Without a stop, moving from the centre to beyond raises exactly one `StopSignNotStopped`. Remaining beyond raises none.
3. Reach the centre on green, wait until red and proceed. Judge the passage color.
4. After a qualifying stop at a conditional red, cross to the beyond position. Set `red_turn` at that tick and centre. No immediate dated red. Keep it pending on subsequent beyond ticks.
5. Reverse genuinely through the plane. Consume the pending state once and issue `RedLight` dated at the original passage tick and place. Test return exactly onto the plane separately.
6. In independent runs complete a legal kerb-side turn, go straight, re-enter the approach and pass another line. Assert resolution, fault order, dates, places, points, events and attempt completion.
7. Restore immediately before arrival, at the centre, while pending, after reversal and after completion. Compare subsequent ticks and final state to uninterrupted runs.

Exercise adjacent representable positions, translations, sign and axis permutations, exact and displaced paint, skew endpoints within the existing allowance, cuts through the approach, densification, both orders and renumbering. Verify actual binary32 fronts after outline construction.

Keep `C/street_tests.rs:444–466,523–559,597–638` and the [fault rules], lines 62,188–203.

#### Crossings within one tick

`C/street.rs:224–274` currently mutates fault memory in storage order. The tick-start `stopped_at` is captured at `:174–177`. `C/judge.rs:597–628` emits dated faults before current faults and contacts.

Require this sequence:

1. Freeze tick-start stop and amber eligibility.
2. Collect all forward passages satisfying the exact plane test, the behind-probe ownership and `run_around` eligibility without mutating fault memory.
3. Order them by exact crossing fraction along the front's movement, then canonical stop-line geometry and carrier geometry.
4. Process that order, consuming any pending conditional red before considering the next crossed line, applying the signal or stop rule, and clearing `stopped_at`. Preserve the frozen `stopped_for` lookup.
5. Apply the same-plane reversal and stopped-line checks, passage handling and existing dated/current/contact ordering.

Sorting emitted faults afterwards cannot repair a different pending state.

Construct width-3 eastbound originals A from `x=−10` to 0 and B from 0 to `1/16`, both at `z=0`, with reciprocal plain links. Give A a red signal, a matching signal-controlled outgoing connector and a valid junction plan. Give B a stop sign. Place each line across its lane's end.

Move the front from `−1/64` to `5/64` in one tick. Fractions are **1/6 and 5/6**. Both behind-probes land on A. Keep the midpoint on A, no unrelated faults and a nonterminating preset for subsequent-tick checks.

| Initial condition | Required dated faults | Required current faults | Pending red afterwards |
|---|---|---|---|
| No previous stop, unconditional red | None | `RedLight`, `StopSignNotStopped` | None |
| Stopped at signal only, conditional turn permitted | `RedLight(now, centre)` | `StopSignNotStopped` | None |

Reversed legacy storage reverses the unconditional sequence. In the conditional case it emits only the stop fault on that tick and leaves the red pending.

Permute line records with references and saved memory remapped. Compare every tick through further movement and restore. Add equal fractions with both paints at `x=1/32`, still within `JOIN_M`. Carrier A wins the geometric tie. Include near-equal fractions, exact arrival, reverse movement, earlier pending red, amber, green, give-way and a probe outside the eligible run.

#### Shifted paint and passage

A minimum arrival alone can miss the nearest nonnegative paint occurrence.

- Let `d=1/128`. Start `d` before `(0,0)`. Reach `(d,0)` directly or via `(0,2d),(d,2d)`, then take two further eastbound originals of length `d`. Final paint is at `x=−2d`, a permitted `−5d` shift. Paint distances are `−d` and `3d`. At horizon `3/128` require the line once at `3/128`, with both adjacent horizon controls.
- Add a return of length `d`, then `d/4`, at the merge. The nearest eligible paint at zero requires one and four laps respectively.
- On `R/tests.rs:951–1086`'s ring, shift lane 0's paint 0.03125 m before its end. At station 49.984375 the first occurrence is behind. The next is `356.984375` m ahead.
- Keep the shifts at `R/tests.rs:813–841`, equal arrivals, no-progress additions, permutations and multiple merges.

A candidate proof for exceptional work uses entry thresholds. For full original `v`, let `T_v(a)=RN64(a+L_v)`. Seed each painted lane with the least nonnegative representable arrival at which its signed shifted end becomes nonnegative. For every positive threshold `b` on a successor propagate the least nonnegative `a` satisfying `T_v(a)≥b` to each predecessor. Find preimages by ordered-bit bisection and deduplicate to closure.

Within a threshold class all continuations agree on paint eligibility. Monotonicity then permits retaining the minimum actual arrival per class. Treat the partial source separately and allow full returns. Prove pruning against the exact signed shifts, rounded cursor arithmetic and inclusive horizon.

§8.3 supports this direction on a small integer domain. [T-2311] must establish the binary64 proof, resource bound and refusal behavior before adoption.

For passage prefer the exact outgoing lane, then its plain run, then its same-direction family, with physical path order within each class. Retain `turn_between` only when no path qualifies (`C/street.rs:581–667`). Evaluate geometric direction thresholds with exact signed comparisons.

Seed equal-entry, equal-exit paths with equal controls and distinct turns. Give the left path earlier intermediate geometry. Remap connectors, membership and conflicts. With no observation or signal and a pending conditional red in a right-hand profile, require the same dated `RedLight`, `ObservationTurning`, `SignalTurning` and no `WrongLaneForTurn`. Check actual order, position and tick. Include observed/signalled, straight, kerb-turn and absent-turn controls.

### 6.3 Route progress, guidance and finish

`C/route.rs:110–255,257–392` advances from the saved step, treats neighbouring stations as interchangeable and separately measures drawing distances. `C/judge.rs:773–796` consumes the matched lane's raw station and recreates the plan during evaluation.

Prepare immutable visit data at setup and restore. A shared Rust operation resolves the judged outline midpoint into:

```text
OnVisit { visit, occurrence, station }
PastEnd { visit, overrun }
Off
Hold
```

Save actual visit identity. No progress decision uses a piece index.

For every neighbouring match, including neighbours of plain continuations past the end, require common longitudinal coverage through every traversed reciprocal same-direction neighbour. Derive straight parallel correspondence from the directed axis and extents. Require a validated monotone mapping for other shapes. Check coverage before clamping. Convert into the **target** original's coordinate.

Preserve whole-original membership before the drawn start and after the drawn end. Off every lane or inside a junction, hold progress and the previous off-route indication. On a nonmatching lane report `Off`.

Keep the first eligible forward visit and existing two-junction search limit. Follow every eligible plain continuation after the final original, measuring shortest distance from the actual route end. Count a lateral stretch once. A continuation beginning in the finish zone may still be matched beyond it.

**Reversal across a real join.** Prepare preceding visits of the final leg whose travel overlaps the last 15 m before its endpoint. Walk backward over the validated visit sequence, clipping lateral stretches once. Stop at the last required junction or route beginning. Bound work by the finite visit sequence.

After reaching that leg, allow an earlier eligible suffix visit when forward matching misses the actual occurrence. Resolve repeated candidates by actual visit order relative to saved progress. Restore the earlier visit and compute its remaining distance through genuine transitions. Never search arbitrary predecessors or skip an outstanding junction.

The actual judge finishes only when stopped, no required junction remains and absolute signed remaining distance is at most 15 m. Presentation may clamp a negative reading to zero.

Required tests:

1. [T-2316] and [T-2317] in §8.
2. A eastbound `x=0…60`, B `60…120`, genuine limit change at 60, end B5. Advance to B25 without stopping, reverse and stand at A55. The old forward search from B returns `Off`. Require visit A, on route, `route.end`, 10 m remaining and completion on the first qualifying stopped tick. Approaching directly gives the same answer. Test A50 and adjacent values, the real join, B20 and adjacent values, an outstanding junction, unrelated predecessor, branch, hold and restore.
3. A `(0,0)→(60,0)`, reciprocal B `(−20,3)→(60,3)`, single visit A10→A50. At `x=−1` there is no shared coverage. At 0, 30, 35, 50 and 60 require remaining distances 50, 20, 15, 0 and −10 m.
4. Continue A→C `(60,0)→(90,0)` and B→D `(60.03125,3)→(90,3)`. At `x=65`, D4.96875 corresponds to C5. Overrun is `10+5=15`. Require completion at rest and exclusion at the next representable x above 65. Add unequal extents, a shorter middle neighbour and a disjoint continuation.

At `x=30`, the old judge consumes B50 as A50. The station error is 20 m. The incorrect finish is **5 m before the permitted zone**. Use a symmetric vehicle with equal axle load shares so centre of mass and outline midpoint both lie at x=30. The current bridge reads exactly 20 m there.

Then use the actual sedan. `A/data/vehicles/sedan.toml:35–40,59–61,76–80`, `C/vehicle/params.rs:650–695,931–943`, `C/vehicle/mod.rs:375–384` and `C/lib.rs:596–610` place the outline midpoint about 0.27 m behind the centre of mass. With midpoint at 30 the idealized centre-of-mass reading is `19.729999542236328` m. With centre of mass at 30 the idealized midpoint reading is `20.270000457763672` m. Capture the actual transformed corners and four-corner sum separately.

`C/judge.rs:362–377,773–796`, `C/rules.rs:306–309` and `A/data/rules/presets/default.toml:28` require 0.5 s of rest at 60 Hz. Start with a moving tick so the rest counter is zero. Assert no completion through 29 consecutive resting ticks, then check the 30th, its exact simulation tick and later readings.

Overlay construction clips ordered authored visits using borrowed vertex stations and `point_at`. Preserve the exact final clip after lateral movement. Replace unbounded backward drawing searches. Retain the genuine fork at `z=29`, the first tick at 0.15 m past a 0.02 m endpoint and the one-junction success/two-junction refusal at `C/route.rs:438–566`.

### 6.4 Traffic

**Shared clearance arithmetic.** `C/traffic_map.rs:371–380,397–498` projects crossings separately and narrows the walk and horizon. `C/traffic.rs:1043–1062,1685–1717,1777–1866` uses other origins and sums.

Store each projected crossing's near and far occurrence and station once. For combined stretches retain the actual first and last edges. Use the start of the departure lane as a junction's clearance origin and the crossing's actual far edge as its clearance origin.

Road-network exposes a shared distance cursor over prepared original lengths. Initialize at the specified occurrence. The first remaining distance is `L−s`. Append each subsequent original length in travel order with one binary64 addition per link. Intermediate targets use that same cursor and target station. No independent sums, narrowed horizons or global prefix subtraction.

`paths_ahead` uses the cursor over branches. `room_after` and `free_beyond` use it on the driver's selected route from the same origin. Rebase crossing clearance at the actual far edge, replacing the independent `d_out+need` comparison. Retain near-edge and occupied-span checks.

An empty-route clearance comparison for a particular path consequently uses identical distance bits in setup and runtime. Nonnegative lengths and monotone addition ensure the shortest setup path cannot exceed the corresponding driver's path. Setup considers every branch.

Preserve the conservative setup refusal `d≤longest+largest_gap+0.001` and its discrete and diagnostic tests. Document the millimetre as a conservative setup reserve. Remove the unsupported claim that it covers arbitrary sums. Keep running junction and crossing equality rules, queues, occupants, `through` and `may_stop_any_time`, including signal and priority treatment.

**Clearance fixture.** One 8 m vehicle kind, fixed 2 m gap. After a junction use a first original of length `8.001220703125` ending at zero, then 4,096 genuine straight originals each `0.00048792362213134766` m long, with alternating authored attributes, then a stop-controlled connector.

| Measurement | Metres |
|---|---:|
| Historical setup sum | 10.001220703125 |
| Historical running sum | 9.999755859375 |
| Difference | 0.00146484375 |
| Required shared result | 9.999755859375 |

The shared result's binary64 bits are `4023ffe000000000`. The first divergent verdict is the setup check against 10.001 m. Require refusal.

Repeat with a crossing ending at the same origin, an interior far edge, genuine short originals, artificial partitions and mixed forms. Exercise the runtime clearance predicate independently of the expected setup refusal. Include the six-metre vehicle and two-metre gap at exactly eight metres after a crossing (`A/crates/sim-core/tests/traffic_setup.rs:348–363`), neighbouring thresholds, branches, queues, green, red and priority controls.

**Other traffic queries.**

- `C/traffic.rs:1391–1432,1988–2036` must terminate over plain continuations on every accepted graph. Find the shortest first junction per reachable approach and the nearest eligible occupied rear on all entry branches, including the first lane. Test the inclusive entry horizon and negative rears across joins.
- A 10 m entry feeding `(0,0)→(0,1e−18)→(0,0)` gives an original return of about `2.00000009162741e−18` m. Adding it to 2.75 or 10 does not advance binary64. Guard the legacy reproduction against hanging. Require bounded visits, no approach when none exists and desired-speed entry when empty. Include reachable junction, occupant and one-ULP controls.
- Measure player and traffic vehicles' entire occupied extents across genuine joins. Never clamp nose or rear to the centre's current lane. Retain sibling-path following, hard clearance, arrival order and conflicts.
- `C/traffic_map.rs:140–194` and `C/traffic.rs:1873–1895` remain the priority authority. With equal controls test `(0,1)` against normalized `(0.6999,0.71424085)`. The erroneous scaled tangent crosses the strict 0.7 comparison. Evaluate normalized direction comparisons from authored vectors by sign and squares. Exercise equality and both sides of crossing and oncoming predicates.
- Keep the desired-speed-change guard and independent anticipation and admission checks in §8. Preserve keyed draws, the common starting snapshot and existing driver settings.

### 6.5 Bridge, guidance and recordings

`C/lib.rs:272–275,426–433,596–610` uses the outline midpoint for the road match. `B/lib.rs:1136–1159` supplies the centre of mass to `B/streets.rs:124–155`.

The judge remains authoritative. The bridge consumes the selected state's route position. It cannot infer new progress from the displayed car or advance the timeline.

Propose a reviewed simulation reading carrying resolved visit and coordinate or overrun, with held and finished states represented explicitly enough to reproduce the selected state. Cache immutable plans independently of saved progress. Validate variants, visit bounds, station ranges, world identity and consistency on restore. Initialize from the actual starting state without judging a synthetic tick.

Because `C/judge.rs:362–364` returns immediately once finished, persist the final resolved reading at completion. Later frames use that saved answer. A held state retains preceding progress and off-route status. Keep lane-end fallback for a held location without usable projection, subject to the reviewed display convention.

**Open owner UX decision.** Measure both alternatives before adopting a visible change.

1. Preserve the current centre-of-mass display where the selected visit can be projected, including lane-end fallback.
2. Display the judged midpoint's resolved coordinate, including genuine-join and neighbouring conversions.

Record per-tick key, raw distance bits, displayed text, first difference, count and maximum difference on both recorded route drives, the off-route and cut drives, balanced fixture and sedan. Separate corrections to wrong progress from changes on otherwise unaffected drives. Present the matched evidence in an owner decision brief. Preserve the existing display trace until that decision.

**Wire contract.** `P/lib.rs:454–455,516–522,859–862` currently carries only step and off-route. `S/src/convert.rs:209–212` casts the step to `u32`. Use a protocol-owned reading and checked conversion if the reviewed transport changes. Use the next free version, **15 against this checkout**. `P/codec.rs:8–19,50–62` already assigns 14 to vehicle class and mirrors. Test round trips, trailing bytes, bad positions, incompatible versions, restart, replay, seek and take-over. Preserve the class and mirror checks.

**Migrate the test-support reference and counters.** `B/route_work.rs:13–60,63–132` currently compares a fresh plan's centre-of-mass calculation against the cached answer.

- Build an uncounted fresh plan and independently calculate expected answers from the approved convention and selected-state facts.
- Preserve mutually exclusive outcomes `no_route`, `no_state`, `no_progress`, `off_route`, `no_plan`, `no_lane`, `answered`. Keep `plans` independent and `beyond_lane` as the actual fallback subset.
- Add explicit held and finished subsets of `answered`. A previously off-route hold still counts as `off_route`. Preserve `route.off`, −1 and the empty, −1 absent answer.
- Preserve the original `60 × steps + 4` sweep, with `30 × steps` answered, `30 × steps + 2` off-route, two invalid-lane queries, zero counted plans and independently expected fallback count.
- Add a separately counted group for ordinary visits, neighbouring matches, past-end, held with and without usable projection, previously off-route hold, completion, already-finished, invalid step and all absent branches. Pin each expected branch and subset count before comparing raw readings.

Update `G/tests/route_display_queries.gd:18,245,476–485,573–579,758–778` alongside these counters.

Retain [T-2280], `project/tasks/T-2280.md:104–106`. One immutable plan serves the active road/route. One `route_next` serves each newly drawn state. An unchanged pause or refusal adds no query. Keep individual getters and ordinary trace comparison. Verify selected replay state after seek and takeover, including a finished attempt.

### 6.6 Markings and labels

[T-2312] consumes prepared geometry and declared connectivity through `B/streets.rs:49–66,90–115` and the drawing getters.

Build marking runs once. Continue across unambiguous end-to-end continuations of the same marking, including separately authored metre-long lines. Start another run at genuine changes, branches and merges. Reuse connectivity with [T-2179] and [T-2266]. The game does no second graph search.

- Pair reciprocal facing sides. For equal nonempty markings choose the canonical directed run by complete centre geometry, then actual offset stroke geometry. Fully identical traces are interchangeable. Emit once.
- For reciprocal coincident eastbound centres at `z=0`, width 3 on the right-facing side and width 4 on the left-facing side produce candidates `z=1.5` and `z=−2`. Choose `−2` by the geometric trace key. Check absence at 1.5 under renumbering.
- Preserve different facing markings 0.1 m inward, medians, kerbs and `None` behavior (`G/streets.gd:62–84`).
- For a cycle use a linear minimum-rotation comparison of the whole directed sequence, with least vertex, descending outgoing successor coordinates and the remaining sequence. A periodic tie permits one traversal. Never restart at a subsequent occurrence of the anchor.
- §5.3 chooses L2's `(0,0)→(15,8)` over L1's `(0,0)→(15,−8)`. Accumulate phase using prepared distances in run order.

`G/streets.gd:20–23,143–203` receives selected strokes, original vertex stations and phase origins. Preserve 3 m paint and 3 m gap.

Extend `G/tests/street_drawing.gd:23–61,95–151` with checked real packs and a drawing-only path for reciprocal identical centres. Compare **each of 116 answers** at `x=0`, `z=−1.25−0.5k`, `k=0…115`. With the canonical western southbound centre, station `60+z` and paint `[0,3)` modulo 6, 58 samples are painted. Keep the 35–65% check too. The reverse orientation gives a different vector with the same count.

Count actual emitted strokes separately. Exercise both one-sided markings, metre-long pieces, authored metre continuations, cuts, samples, reversed numbering, both cycle minima, repeated anchors and high-degree joins. Check mesh positions, labels, kerbs, bays and crossings.

## 7. Format, performance and authorization

### 7.1 Format 3

Retain `DNET`, the `u16` version field and FNV-1a 64 over the entire serialized `Stored` body. Include every original, mapping, sample, certification mode, witness and route correspondence. `pack(&Stored)` accepts checked construction only.

Decode a bounded borrowed envelope. Reject bad magic, version 2, damaged contents, truncation, outer trailing bytes and inner trailing bytes. Require complete body consumption and checked construction before access. Provide a checked drawing view before the driving ambiguity gate.

An identity subdivision constructed directly has the same fingerprint as its equivalent generated identity subdivision. A loaded map retains the verified **stored** fingerprint. A mapping-only change can legitimately change world identity while preserving all physical answers.

`D/lib.rs:180–244` retains canonical description order. `D/lanes.rs:208–251,279–344` retains real breaks. `D/extras.rs:495–520,576–608,680–691` consumes the shared preparation. `D/main.rs:13–33` writes and reports the actual stored fingerprint.

Regenerate from `A/data/worlds/district.toml:35–44,152–158`. Record versions, byte sizes, fingerprints, original counts and span counts. Require deterministic bytes under shuffled descriptions and equivalent width declarations (`D/tests.rs:698–735,1143–1159`). Include genuine limit and marking changes authored before subdivision in a generated fixture.

**Migration inventory.**

| Current locations | Required change |
|---|---|
| `R/tests.rs:145–203,626–841,869–926,1048–1115` | Physical search reference, stored round trips, raw/certified correspondence, crossing mutations, reversed stop lines, bend and ring tests |
| `D/tests.rs:243–245,418–469,509–557,566–695` | Inspect pieces in storage, original geometry and complete physical answers after load |
| `S/tests/scenarios.rs:42–47,457–589`, `S/tests/traffic_choice.rs:24–28`, `S/examples/contact_replay.rs:17–21` | Migrate pack writers and preserve scenario inputs |
| `S/examples/route_display.rs:31–48,180–196`, `G/tests/route_display_queries.gd:184–196,771–777` | Manifest counts logical loaded visits. Preserve the 600-cut pack and add a genuinely long authored workload |
| `C/route.rs:438–566`, `C/street_tests.rs:995–1004,1122,1291–1365` | Author genuine branches first. Preserve short-piece, amber and shifted-line physical checks |
| `C/traffic_tests.rs:859–904,2041–2124,2490–2529,3117–3197,3955–4011,4755–4758,5157–5166` | Explicit one-lane subdivision without artificial median isolation or repair. Separate storage counts from occupancy, arrival and room |
| `C/traffic_tests.rs:6433–6507,6604–6777` | Author the lower limit at 30 m before cutting. Verify artificial 24 m boundary in storage and physical free acceleration after load |
| `A/crates/sim-core/tests/traffic_setup.rs:250–363` | Stored counts and independent physical room, equality and refusal tests |

Recheck all call sites at implementation time.

The build ID includes simulation and road-network sources (`A/crates/sim-core/build.rs:37–65`). Preserve `C/snapshot.rs:19–26,106–142`, `C/lib.rs:224–249,321–349` and `C/replay.rs:233–293`. Current snapshot and replay format versions are 12 and 6. Version any changed layouts independently of the road pack and protocol.

Extend `A/crates/sim-core/tests/world.rs:93–151` and `S/tests/replay.rs:489,639,712` for wrong build alone, different world alone including mapping-only changes, header/body disagreement, missing world, worldless restore and matching restore. Preserve preset, exercise, dimensions, class and mirror refusals. Include seek, replay and takeover. Require exact restored state hashes within the same build and world. Compare physical state separately across equivalent representations.

### 7.2 Cost model

Let `P` count authored points, `K` pieces and samples, `E` links and other supplied references, `R` route visits, `X` explicitly supplied expanded or lateral references and `W` witnesses and certification membership records.

The incremental ordered correspondence validation and fold require **O(P+K+E+R+X+W)** operations and storage with bounded-width arithmetic. Decode and fingerprint add linear work in serialized bytes.

- Dense owner, ordinal and visitation arrays check chains once.
- Merge ordered vertices, spans and samples using cursors.
- Evaluate each indexed witness once on its segment. Certified members have one authored segment. Check membership and ordinal with indexed arrays.
- Bucket real-edge requests by source. Mark its destinations with an epoch array, answer its requests and advance.
- Prepare component orientation and allowed lateral coverage once. Charge explicit traversals to `X`. Compact visits use endpoint ordinals without re-expanding each lap.
- Deduplicate crossing membership by epoch stamps.

Count operations on doubling fixtures with unequal partitions, many laps, high-degree joins, repeated crossing references and adversarial repeated-intersection polylines. Demonstrate indexed loader work growing with supplied witnesses without searching all segments per witness.

Instrument the 60 Hz step to require zero station-array construction, correspondence reconstruction and route-plan rebuilding.

**Other costs are separate.** Offline candidate discovery and sorting, whole-network checks, geometric ranking, exact arithmetic, grid references, traffic exit preparation, crossing preparation and exceptional walk setup require their own measurements. `R/locate.rs:74–119` allocates the bounding rectangle of 8 m cells. `C/traffic_map.rs:304–333` can make repeated graph passes.

Measure input bytes, decoded records, preparation, ranking and proof scratch, folded output, serialization, cells and cell references, crossing and traffic indexes, walk state and peak resident memory by phase.

Measure projection throughput and candidates per query on the district, stress grids and long polylines. Separate ordinary, near-collinear, repeated-vertex, exact-incidence, wide-product, diagonal-plane and algebraic-probe cases. Count fallback frequency, operations and temporary bytes. Report median, p99 and worst costs. The component-size proof alone cannot establish suitability for 60 Hz.

### 7.3 Walk and route limits

Preserve [T-2236]'s regression at `R/locate.rs:650–746`, seeds `0x5EED_2236…2239`, 8, 64 and 512 forks. Retain the ordinary bound in the [road network], lines 150–160.

A fixed-width radix representation can use nonnegative binary64 cursor bits plus precomputed physical ranks and logical addressing. Prove the actual width and operation bound, including exact shifted-result ordering. For algebraic distances, prove a bounded separation or equivalent radix encoding before relying on constant-width ordering. Keep one ordinary finalization per reachable lane, including rings. Test zero, infinity as an unrestricted horizon, invalid negative inputs and no-progress additions.

For exceptional paint, count threshold states, propagated edges, queue operations, setup time, query time and peak bytes. A self-return of length `2^-29` m with shift `−1/32` m can produce over eight million consecutive reverse thresholds on one original. Include it before selecting budgets.

[T-2311] must establish the binary64 correctness, pruning and resource proof, or a named pre-drive resource refusal for unsupported exceptional work. Never truncate a search, impose an arbitrary lap count or omit qualifying paint. A new restriction on road geometry or the existing join allowance requires a separate decision.

`C/traffic.rs:137–149,354–358,773–784,901–1041,1369,1569,1934` uses `u16` cursor and grant fields and increments before exit testing. Give [T-2311] three independent gates:

1. `measured_grid(2)`, seed 3393, entry 0, arrival 0, 11,000 artificial intervals per internal run. The old 66,009-link construction at `project/reviews/T-2107/plan-5.answer.json:358` must fold to the original movement sequence and restore and exit correctly.
2. Genuinely authored routes of 65,535 and 65,536 links. Test final connector grant, last lane, restore immediately before exit, one exit event and no wrap or stale grant. Include a longer grant-index control. Run debug and ordinary release tests.
3. Long stored exercise routes with repeated visits and crossing references. Count validation separately from dynamic traffic route construction.

### 7.4 Security and privacy

Packs are local simulation inputs. No new remote endpoint, authority, user data or personal information is required. Preserve fixed simulation time, deterministic order, plain arithmetic, keyed traffic draws and the common starting snapshot. The renderer cannot authorize or modify driving state.

FNV identifies contents. It does not authenticate a pack.

Bound file reads at `S/src/scenario.rs:144–154` and `B/lib.rs:1271–1284`. Before allocation check decoded counts, aggregate bytes, canonical integer sizes, ID conversions, transform output, geometric extents, grid products, total cell references and signal arithmetic (`R/lib.rs:432–466`, `R/signals.rs:20–35`). Use checked reservations and named errors.

[T-2310] sets concrete byte, count, grid and output ceilings from measurements of supported worlds and stress grids. [T-2311] sets walk-work limits. Test immediately below, at and above each ceiling. Include tiny correctly fingerprinted packs with enormous finite extents and malformed integer components. No practical loading ceiling has been established by the current baseline.

## 8. Red-first evidence

### 8.1 Acceptance and order

| Acceptance in `project/tasks/T-2309.md:64–67` | Required design evidence |
|---|---|
| 1. Ownership and rollout | Recorded reviewed plan and actual `build` verdict, §2 contracts, links from the city and pilot work logs |
| 2. Worked geometry | Executable A/B/J/C, competing projections, retained corner, repeated cycle, unequal neighbours, route clips, pilot ranges, both transform orders and exact ownership transcripts |
| 3. Validated equivalence | Independent expected originals, positive and negative correspondence tests, malformed mutations, ambiguity and numbering permutations |
| 4. Format, arithmetic and cost | Version and migration record, executable arithmetic and graph evidence, validation counters, consumer test contracts and explicit implementation gates |

After the build verdict, create `mapping_evidence.py`, `graph_evidence.py`, inputs, results and reproduction commands under `project/reviews/T-2309/`. Archive matching executable evidence and the exact generator under `.git/claude-handover-2026-12-06/sim-extra/T-2309/scripts/`. Preserve the historical scripts.

Use standard-library exact integers and fractions. Specify ties-to-even rounding explicitly, including binary32 arithmetic in both historical lateral references. Use independently checked square-root rounding where the last bit affects the answer. Keep inputs repository-relative.

```sh
python3 -B project/reviews/T-2309/mapping_evidence.py
python3 -B project/reviews/T-2309/graph_evidence.py
```

Use `0x5EED_2309` for new fixture families with deterministic recorded subcase numbers. Retain every existing fixture's original seed. Print the seed on failure.

First demonstrate the historical and rejected-plan divergences against independent physical answers. Then run the proposed reference successfully. Include an intentionally introduced unlisted discrepancy that fails and a corrected case that passes.

For round 6 capture exact signed numerators, both endpoint orders, actual fronts, crossing fractions, pending-state transitions, dated faults and zero-denominator outcomes. For previous rounds retain opposing station roundings, clearance, genuine-join reversal, competing projections, raw corner sequences and simultaneous crossings.

**Before the fold**, [T-2310] adds or incorporates the test-only stages of the owning Rust tasks while the old cutter and pack still exist. Capture actual legacy manifestations, the old route-display trace and matched timings then. Guard known nonterminating reproductions with explicit test-only iteration detection.

After migration exercise generated, direct, serialized and decoded equivalents. Preserve historical reproductions even when the fold removes an earlier manifestation.

For every reproduced discrepancy record task, seed, equivalent inputs, transform order, first differing query or tick and predicate, expected reference, observed answer, error with units, command and output. Under [D-0184] and [T-2306], permit only a specifically identified executable expected failure with its exact signature. Every unlisted difference fails. Arbitrary panics, hangs, structural alternatives and relaxed safety assertions are forbidden.

Promote each case to a passing regression at its fix or series closure, whichever comes first.

### 8.2 Required physical answers

The line ranges in this table refer to the corresponding `project/tasks/*.md` files.

| Task | Independent answer |
|---|---|
| [T-2313], 64–66 | Longer branch first, 10 m via `(3,4)` versus 6 m direct, then 3 m. At reach 12 find the following lane once at 9. Split only the longer branch. Test strict expansion around 9, both directions, loops, `locate_along` and fault families |
| [T-2314], 65–68 | Seed `0x5EED_2106`. Lane 0 at 20 gives straight then left once each at 30. Lane 1 at 10 gives both paths and their line at 327, absent at 326.5. Swap physical indices and test equidistant distinct lines |
| [T-2315], 63–65 | A `(0,0)→(10,0)` beats B `(4,0)→(20,0)` at `(8,0)`. Require A8, local 6 after cutting A at 2. Include identical local suffixes and original permutations |
| [T-2316], 62–64 | `A/data/scenarios/district-route-clean.toml:6–19`, seed 1, stationary northbound sedan at `(4.875,−170)`, no traffic. Cut at 19.875 between midpoint about 19.730 and start 20. Immediately on route, `route.straight.junction`, drawing starts at 20. Wrong direction remains off |
| [T-2317], 63–65 | Single 60 m lane, end 30, cut at 25. Advance to 50, reverse and stand at 20. Finish on the last leg. Include §6.3's genuine join and both ±15 m edges |
| [T-2318], 63–65 | Stationary rear at 200 on a 300 m entry, look 150, cut at 175. Enter at desired speed on the same tick. The rear at 150 counts. Test both sides, player and traffic, blocked and clear |
| [T-2319], 64–66 | Main road paths 47 and 56. Player `4.5×1.9` at `(4.875,−157.5)`, north at 5 m/s, cut at `z=−157.75`. Front distance 32 m, arrival 6.4 s, driver waits at the 6.5 s gap. Preserve historical 34 m/6.8 s. Test equality |
| [T-2320], 63–65 | Cut western South street at `x=−80`. Keep `(-76.625,-198.375,1,0)`, one label per street, empty result and actual map transform |
| [T-2321], 70–72 | Parallel 200 m runs, source 45 km/h, target 36, front 20, speed 11, factor 1, acceleration 1.8, comfort braking 2. Cut at 24. Free acceleration `−0.83538`, no artificial `−2.625` deadline. Retain real lower-limit and curve braking. The planner guard exists. Admission remains [T-2107]'s gate |

**Numerical register.** Preserve `project/tasks/T-2306.md:70–82`, §3.4's two lateral fixtures and the following cases.

| Fixture | Independent test |
|---|---|
| Bend | `R/tests.rs:900–926`, `cut_at_bend(-1)`, cutter `[[-2,2],[2,-2]]`, seed `0x5EED_2307`, query 3 `[-2.0792851,-0.26437002]`. Preserve the original binary32 answer `[-2.0792847,0]` and cut discrepancy. Query both folds at `12.07928466796875` and require that original point. Separately test full-precision projection at `12.079285144805908`, returning the query's x. Never regenerate the query from a folded line |
| Horizon | `(0,0)→(90,120)`, 1 m samples and split at `(45,60)`. Historical `149.999969482` versus `150.000015259`. Original result exactly 150, included |
| Accumulation | `(0,0)→(998,63)`, retain actual historical dense vertices and split at `(499,31.5)`. Historical `999.9987182617188` versus `999.9841003417969`, a `14.6179199` mm discrepancy. The two-point original's proposed length is `999.9864999088737`. Evaluate a separately authored dense original once in its own order |

**Braking.** At progress `948.918932984` on A with `v=50/3.6`, target 3, demand `(v*v−9)/(2*d)`, preserve:

| Historical input | Length m | Demand m/s² |
|---|---:|---:|
| Original | 1000 | 1.800091945126 |
| Dense | 1000.005432129 | 1.799900537775 |
| Split at 370 then dense | 999.999786377 | 1.800099473213 |

Require the original answer across corresponding partitions. Record historical demand errors of approximately `−0.000191407351` and `+0.000007528087` m/s².

`C/traffic.rs:1621–1638` anticipates a real change when `needed > anticipation_share × decel`. With share 0.3 and decel 1.8 the threshold is 0.54. Both historical demands trigger anticipation.

The separate lane-change admission limit is `needed≤1.8`. Its critical distance is `51.08367626886145`. I reproduced predecessor, exact and successor demands `1.8000000000000003`, `1.8`, `1.7999999999999998`. Require reject, admit, admit. Test the predicate directly and on a 64 m final link preserving equality, then bracket the representable progress transition on the kilometre diagonal. Include `51.083676` and both sides.

### 8.3 Reproducible graph experiment

Retain the reproducible replacement experiment from plans 5 and 6. Earlier totals without a surviving generator remain withdrawn.

Use a continuous unsigned 32-bit stream initialized to `0x5EED2309`, never reset between graphs.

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

Start both searches at `(source,arrival=0)`. Pop by increasing `(arrival,vertex)`. Set `end=arrival+L[v]` and `paint=end+S[v]`. Keep the nearest paint in `[0,horizon]` per vertex. Enqueue all successors at `end` when `end≤horizon+12`.

- Exhaustive reference finalizes each distinct `(vertex,arrival)`.
- Class reference starts `B[v]` with positive `−S[v]−L[v]`. For each newly inserted threshold `b` at `w`, insert positive `b−L[v]` at every predecessor `v`. Deduplicate until closure. Finalize `(v,count(b in B[v] where b≤arrival))` at its first pop.

Count each unique finalized state once, including sources and states whose paint is outside the horizon. Count maximum threshold-set size over every vertex. Compare the full per-vertex vector, with missing results represented by −1.

| Result | Independently reproduced this run |
|---|---:|
| Graphs / vertices / edges | 512 / 2,062 / 2,278 |
| Exhaustive states | 6,542 |
| Class states | 1,252 |
| Largest threshold set | 11 |
| Different answer vectors | 0 |
| Final PRNG state | `0x7856e1da` |

Archive the executable generator and result during the design build. This demonstrates agreement on the specified small integer domain. Extend with perturbed binary64 inputs, geographic fixtures and the exceptional cost gate in §7.3.

## 9. Regression and measurement sessions

### 9.1 Required coverage

Keep and extend all three rule 13 suites.

- `D/tests.rs:566–695`. Seeds from `0x5EED_0500`, 24 cuts and 1,500 extra points. Remove the 1 mm permission and `<149` filter at lines 625 and 685 when the corrected query lands. Compare complete ordered horizons and every query in §6.1.
- `S/tests/scenarios.rs:457–589`. Seeds `0x5EED_0501` with 60 cuts and `0x5EED_2280` with 600. Compare physical ownership, progress, guidance, faults, attempt and finish at every tick.
- `C/traffic_tests.rs:859–904,2099–2124,3955–4011`. Seeds `0x5EED_4301/4302` and `0x5EED_4901…4903`. Compare keyed arrivals, entry and exit ticks, occupied ranges, priority, amber onset, stop and decision distances, following, braking and poses, including the player.

Use direct, generated, stored and reloaded forms, unequal partitions, both transform orders, original renumbering with remapped references and description permutations. Preserve every existing discrete equality and unconditional clearance, conflict, no-overtaking and no-overlap assertion.

Before production edits add a player-present counterpart to `C/traffic_tests.rs:5734–5852`'s ignored measurement, named `one_step_of_the_traffic_measured_with_player`. Preserve grids 10/24/72, seeds `0x2105_0100`, `0x2105_0500`, `0x2105_2000`, counts 100/500/2,000, warm-up, 3,600 settling steps and 10,800 measured steps. Supply and verify a deterministic participating on-road player throughout.

Measure both variants before and after on the same host, compiler, traffic data and build mode. Record command, date, machine, load phases, peak memory, median, p99, worst, physics time, actual vehicle counts, entries, exits, queues and standing share. Repeat runs. Keep timing instrumentation outside production.

### 9.2 Workspace and drives

The following commands belong to authorized build sessions, from `driving-simulator/`. Rebuild matched baselines before attributing changes to the migration. Run the workspace gate before and after implementation children and on the integrated checkout.

```sh
nix develop .. --command cargo fmt --all -- --check
nix develop .. --command cargo test --locked --workspace --no-fail-fast
nix develop .. --command cargo test --locked --workspace --all-targets --no-fail-fast
nix develop .. --command cargo build --locked --workspace --examples
nix develop .. --command cargo clippy --locked --workspace --all-targets -- -D warnings
nix develop .. --command cargo test --locked --release -p sim-core --lib --no-fail-fast
nix develop .. --command cargo test --locked --release -p sim-core --lib \
    one_step_of_the_traffic_measured -- --ignored --nocapture --test-threads=1
```

The ordinary release test covers dynamic route exits. The separate timing invocation selects both matched benchmarks.

Capture each side of the drive comparison in a fresh directory:

```sh
mkdir -p local/checks
out="$(mktemp -d "$PWD/local/checks/road-lines.XXXXXX")"
mkdir -p "$out/worlds"
nix develop .. --command cargo build --locked -p district-gen -p sim-server --bins
target/debug/district-gen data/worlds/district.toml "$out/worlds/district.network"
export LC_ALL=C
count=0
for f in data/scenarios/*.toml; do
    target/debug/sim-headless "$f" --check --worlds "$out/worlds" \
        > "$out/$(basename "$f" .toml).csv" || exit 1
    count=$((count + 1))
done
test "$count" -eq 38
cat "$out"/*.csv | shasum -a 256
awk '/^[0-9]+,/{n++} END{print n}' "$out"/*.csv
shasum -a 256 target/debug/sim-headless "$out/worlds/district.network"
printf '%s\n' "$out"
```

Preserve both packs, build identities and output directories. Compare every tick row, fault, stop signal, finish and final tick. Compare the final hash independently where build or world identity changed. The CSV rounds pose values (`S/src/bin/sim-headless.rs:120–178`), so retain Rust state comparisons. Explain every change before updating any expected result.

After format migration regenerate the ordinary local pack:

```sh
target/debug/district-gen data/worlds/district.toml local/worlds/district.network
```

### 9.3 Headless game checks

For bridge or game changes run all applicable rows of the [game checks table], lines 43–138, with their individual frame counts, fresh folders, replay preparation and both drawing rates. Include the vehicle-model regression, screen-size checks and geometry runs. Require each positive scene's printed success marker. Reaching the frame limit with exit zero is insufficient.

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

Preserve the ordinary trace directory. On the final ordinary run append `--baseline="$before/files/route-trace.txt"` with `before` set to the earlier ordinary run. Classify every difference independently. Preserve the approved trace and compare it exactly.

Serialize bridge builds and restore the ordinary library afterwards (`A/run.sh:20–29`).

```sh
unset BRIDGE_FEATURES
run="$(mktemp -d "$PWD/local/checks/street_drawing.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/street_drawing.tscn --quit-after 600

run="$(mktemp -d "$PWD/local/checks/vehicle_model.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/vehicle_model.tscn --quit-after 3000 -- --run-dir="$run"

run="$(mktemp -d "$PWD/local/checks/picture_files.XXXXXX")"
./run.sh --headless --log-file "$run/check.log" \
    res://tests/picture_output.tscn --quit-after 30000 -- \
    --run-dir="$run" --case=files
```

Require `PICTURE FILES OK`. The following controls must fail for the wrong scene and early termination respectively, as specified by the [game checks table], lines 211–224.

```sh
run="$(mktemp -d "$PWD/local/checks/wrong.XXXXXX")"
./run.sh --headless res://tests/paths.tscn --quit-after 60 -- \
    --screenshots="$run/pictures"
run="$(mktemp -d "$PWD/local/checks/early.XXXXXX")"
./run.sh --headless res://main.tscn --quit-after 1 -- \
    --screenshots="$run/pictures"
```

### 9.4 Window session

No window is required for the design child. For drawing and route-display changes run these commands from `driving-simulator/` with an unlocked desktop and ordinary bridge.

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

Check marking vectors and stroke counts, actual map labels and route endpoint. Require `ZEBRA FOLLOWS ROAD OK`, verified `main-road.png` and `cross-street.png`, matching `SCREENSHOTS OK` and `PICTURE OUTPUT OK` counts and the fault and contact checks' success markers. Inspect district views at both sizes.

For traffic verify all five pictures, measured views and ≥80% qualifying frames with at least 50 nearby road users ([game checks table], lines 149–169).

For changes affecting route or map layout use the following session from the repository root, following [screen checks], lines 24–48,75–83.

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

### 9.5 Documentation and handoff

I measured the present bodies with `splitFrontmatter` and `pageSize` in `Y/packages/core/src/markdown.ts:14–21` and `docshape.ts:39,844–849`. The limit is **20,000 characters**, excluding generated blocks and reference paths.

| Page | Plan 6 | Current | Change |
|---|---:|---:|---|
| [System model] | 19,930 | 19,894 | [T-2309] compacts evidence at lines 191–199. Preserve rule 13's promise verbatim. Name [T-2308], [T-2306], [T-2179] and every outstanding [T-2313] through [T-2321] gap |
| [Road network] | 19,981 | 19,981 | [T-2309] replaces repeated explanation with a topic link and preserves the current walk guarantee. Children update geometry, cost, validation, routes and gaps |
| [Original lines and subdivisions] | 0 | 0 | New [T-2309] topic covering the current cutter, design, worked cases, contracts, costs and rollout |
| [Generator] | 7,251 | 7,251 | Pack child, authored breaks, correspondence, deterministic regeneration |
| [Module contracts] | 14,847 | 15,097 | Implementation children, ownership, exposed types, dependency and replacement contracts |
| [Simulation] | 19,292 | 19,135 | Pack/query children, compatibility, saved progress and positions |
| [Messages] | 9,200 | 9,404 | Query child, reviewed wire revision and refusal tests if changed |
| [Fault rules] | — | 19,993 | Preserve strict passage, stop entitlement and conditional-red rules. Link detailed evidence elsewhere |
| [Faults] | 11,179 | 11,179 | Query child, signed plane, crossing and passage order, dated fault and restore evidence |
| [Traffic] | 19,857 | 19,857 | Query child, shared cursor and clearance |
| [Driver decisions] | 6,596 | 6,596 | Occupancy, bounded walks and braking |
| [Traffic checks] | 18,360 | 18,360 | Seeded regressions and physical comparisons |
| [Step cost] | 4,980 | 4,980 | Matched player-absent and player-present measurements |
| [Game] | 19,460 | 19,445 | Bridge and drawing contracts |
| [Drive] | 19,431 | 19,771 | Approved guidance and route-display behavior |
| [Game checks table] | 19,973 | 19,860 | Query and painting children, counters, marking ownership, phase and rendered evidence |
| [Screen checks] | 8,240 | 8,240 | Update only if the corresponding screen checks change |

The system page has 106 characters free, the road page 19 and the fault-rules page 7. Move detail to an appropriately shaped topic where needed. Keep experimental transcripts in review evidence. Distinguish present behavior from the proposed mapping. Retire a gap only on passing evidence. Remeasure each edited body before handoff.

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

Record the accepted coordinate and pilot contract in the work logs of [T-2234] and [T-2107]. Leave [T-2309]'s public documentation `not-needed`. No new specification is required for this design task.

The [review procedure], lines 128–153, `Y/bin/plan-review:2–8,50–68` and `AGENTS.md:109–131` require the plan verdict and subsequent recorded change review.

Codex builds only following an actual `build` verdict. Claude reviews the result under the session arrangement. Include independent evidence programs, outputs, pages and scoped changes. Test material findings and record the disposition of every review round.

Tick only demonstrated acceptance items. Record what changed, how it was verified and what was skipped in the three-part handoff. Set `status=review` and regenerate and verify the affected views again, following the [workflow], lines 202–218. No self-approval, commit or push.

## 10. Risks and open questions

1. **Lateral compatibility.** The exact geometric requirement exposes the two historical classifications in §3.4. Resolve their reference policy explicitly before production migration.
2. **Arithmetic cost.** Exact keys, incidence, plane signs and ordering are specified. Intermediate widths, correctly rounded implementation, algebraic probes, common-case performance, storage overhead and any dependency choice need [T-2310]'s review and measurements.
3. **Changed continuous answers.** Promoting station arithmetic can change individual coordinates on an uncut road. Preserve historical readings and identify every intentional change. Agreement between migrated forms cannot excuse a wrong discrete verdict.
4. **False agreement after folding.** Retain independent original records, exact occurrence and raw vertex checks, deliberate mutations and downstream physical verdicts.
5. **Exceptional walk cost.** The tiny-cycle case prevents assuming that finite termination supplies a practical resource bound. The ordinary [T-2236] guarantee remains a separate gate.
6. **Certification.** General curves keep line-wide correspondence and offline occurrence evidence. Persisting paired-piece guarantees for multisegment originals requires a stronger reviewed proof and cost model.
7. **Capacity.** The linear claim covers supplied correspondence validation and folding. Measure every load phase and peak live storage before selecting ceilings.
8. **Display.** The owner must decide the visible-distance convention after matched measurements. The prospective transport and version change require separate technical review.
9. **Future road semantics.** Stacked ownership, general curved lateral correspondences, displaced lane-change places and scored repeated laps remain decisions for their respective designs.
10. **Outstanding evidence.** Format 3, the checked fold, migrated queries, binary64 exceptional walk, long-route exits, matched timing measurements and actual rendered results remain unverified. The current prebuilt binaries establish a planning baseline only.

This read-only round supplies the plan and independent baseline evidence. It confers no build verdict.

## 11. SHA-256 prefixes

First 16 hexadecimal characters, independently recomputed in this checkout. Directory headings qualify subsequent names. Proposed new files have no current digest.

```text
[repository root]
AGENTS.md                                      c6c485c020233ca0
project-tracker/track                          86b746a3ae01d63e
project-tracker/package.json                   25f0be0f0ea6f20b
project-tracker/bin/plan-review                ae2a7ef612c02c3c
project-tracker/scripts/docs-lint.ts           365b916ef01e2515
project-tracker/scripts/verify.ts              0208113c6b9e2810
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
plan-5.md           2c388aa0cc97a047
plan-5.answer.json  23b2c227afac039c
plan-6.md           e3105e52e564274e
plan-6.answer.json  daed4cbbb0cc9de9
plan-6.codex.log    855d71182b7f636e

[project/reviews/T-2107/]
plan-5.answer.json  5676512dfd00e9ea

[.git/claude-handover-2026-12-06/sim-extra/T-2309/]
plan-4.md          293e1923f268eaf6
plan-5.md          2c388aa0cc97a047
plan-6.md          e3105e52e564274e
scripts/f32.py     be9527520e913339
scripts/f32b.py    1ee96ccc4fcef036
scripts/highs.py   0310f59641b6ef7f
scripts/verify.sh  7af26d6f067721b4

[docs/tooling/]
reviews.md              9c6c4287d918630a
workflow.md             e4c9d4ad6936a351
documentation-rules.md  993573035a6ab2ae

[docs/driving-simulator/]
system-model.md             c69e5676a0873ba6
modules.md                  478687b3846d310f
sim-world/README.md         6c5e158190ec8e8a
sim-world/generator.md      8c6a6e70b3179ac0
sim-core/README.md          2f0b504cea251626
sim-core/messages.md        4048100434c914d1
sim-rules/README.md         85ca0db967c33adf
sim-rules/faults.md         7f22803eb2a68b35
sim-traffic/README.md       b703c6592ba7b28c
sim-traffic/driving.md      40e8b9041d0dd535
sim-traffic/checks.md       58ee70338b4a41cf
sim-traffic/step-cost.md    5b4b3e2f4425c50e
sim-game/README.md          2e6bdbfc5d16785f
sim-game/drive.md           569f429c5781fbe2
sim-game/checks.md          c74b301b1219ee76
sim-game/screen-checks.md   bda2a82d0f1bb37d

[driving-simulator/]
city-plan.md                              42bbbcb5751171e4
run.sh                                    bc21b063514c81a4
Cargo.toml                                e6bd34d71d859b97
Cargo.lock                                1d4c39c35a289de0
README.md                                 1b8240d505fb3869
data/worlds/district.toml                 b2143cf3cb958361
data/vehicles/sedan.toml                  411ce85e538642e1
data/traffic/default.toml                 9288b77252541b96
data/rules/presets/default.toml           b54f5f484d4decaa
data/scenarios/district-route-clean.toml  616295cac8f6ee53
local/worlds/district.network             fc38b62172913592
target/debug/sim-headless                 580ff13d4728f9fc

[driving-simulator/target/debug/deps/]
road_network-96e2c65d59836d98   dc3d5493946a12df
district_gen-294aed6c0c884dd3   2e328123ebba32bb
traffic_setup-9a9a119740c242b8  5fb45807f0eac337
sim_core-66555dde34081c18       799ac9fdc98b0bd0

[driving-simulator/crates/road-network/]
Cargo.toml        14bbe2f4efac5525
src/lib.rs        c92938e7ab7494b0
src/pack.rs       284db918bdb4f430
src/transform.rs  56261ff2fc4a8086
src/locate.rs     6967aff8ced2bae6
src/tests.rs      f54037697868a050
src/signals.rs    7a5d4ba20211d093

[driving-simulator/crates/district-gen/src/]
lib.rs     1799a9fe48018329
main.rs    3a1024f5cec735cd
lanes.rs   3d57a63ee21dd9b2
extras.rs  f6bdb68e2bd93798
tests.rs   4a62bc34869e6a
```

The district test file's full 16-character prefix is `4a62bc34869e6a` as supplied by the earlier manifest only if reproduced. The current independently computed prefix is **`4a62bc34869e6a`**.

```text
[driving-simulator/crates/sim-core/]
Cargo.toml              90234d6f9ae3358d
build.rs                9712426fc0e0465d
src/lib.rs              3fa0961673b18c9d
src/road.rs             06566a618ede175d
src/route.rs            ff7b276aebb2736a
src/judge.rs            db52d0d2f0950f6f
src/rules.rs            c980b3440793fa3f
src/street.rs           ebd055373e484ef9
src/street_tests.rs     a1a02302e9f454ab
src/vehicle/mod.rs      055eb0023eab3a05
src/vehicle/params.rs   b83638d6ea521c69
src/traffic_data.rs     27469c3d0bb59383
src/traffic_map.rs      6d0c3ca2260b1b9e
src/traffic.rs          c73a0eb6b1001d95
src/traffic_tests.rs    72946774ea516e8b
src/snapshot.rs         f1c833c3aba5bd1b
src/replay.rs           8803f3c8afe3674d
tests/world.rs          b4c1b8a7eed386b3
tests/traffic_setup.rs  d99a9fed3f6429a8

[driving-simulator/crates/sim-server/]
src/bin/sim-headless.rs          bfef682dd824b23e
src/scenario.rs                  73d6cdf27ebd06dc
src/convert.rs                   d72e6cc58a5278b1
tests/scenarios.rs               43cc2123af59c8f7
tests/traffic_choice.rs          596d4eb5a4e245c6
tests/replay.rs                  f1cd7995ec849bbb
examples/contact_replay.rs       5d5957390793c2e6
examples/replay_after_a_fault.rs 0b7253e6a9e814cf
examples/route_display.rs        61e467688b66ac12

[driving-simulator/crates/sim-protocol/src/]
lib.rs    4322e21abbf954f3
codec.rs  96f0db444285fa88

[driving-simulator/crates/godot-bridge/src/]
lib.rs         296903e6c88738d2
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
vehicle_model.tscn          f557b5a8cf93a454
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
[Fault rules]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/README.md
[Faults]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md
[Traffic]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/README.md
[Driver decisions]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/driving.md
[Traffic checks]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/checks.md
[Step cost]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-traffic/step-cost.md
[Game]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md
[Drive]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md
[Game checks table]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md
[Screen checks]: http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md
[Documentation rules]: http://127.0.0.1:4400/docs/page?file=docs/tooling/documentation-rules.md
[Review procedure]: http://127.0.0.1:4400/docs/page?file=docs/tooling/reviews.md
[Workflow]: http://127.0.0.1:4400/docs/page?file=docs/tooling/workflow.md