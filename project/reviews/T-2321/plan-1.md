# Plan: T-2321, an unchanged speed limit does not trigger braking during a lane change (plan 1)

**Task:** [T-2321](http://127.0.0.1:4400/t/T-2321), "Keep an unchanged speed limit from triggering braking during a lane change". It is sized m, in area sim-traffic, with parent T-2085, and its status is todo.

**This plan is stage A of T-2107's plan 5, taken out to stand alone.**
- It builds on today's code and needs nothing from stage B.
- It records nothing against [T-2107](http://127.0.0.1:4400/t/T-2107): no work log entry, no review file, no field.
- The admission halves of T-2321's boxes 1 and 2 need lane changes, which do not exist yet. Those boxes stay open (section 10).

## Round-5 points taken in

Round 5 is `project/reviews/T-2107/plan-5.answer.json` (5676512d…).
- **Stage A is sound and needs its own verdict.** This plan goes to review as T-2321's plan 1. Its verdict is recorded under `project/reviews/T-2321/` and on T-2321's work log only (step A0).
- **The same physical quantity on both sides.** TD and TB compare the planner's raw demand with `anticipation_share × decel`, strictly, in both the reference and the simulation. Neither compares an integrated speed change (section 4).
- **A lower limit's error is measured to the event itself.** In TB the event lies inside the line. Its error is +3.967 mm, not the whole line's +5.432 mm (section 4).
- **The original diagonal reproduction is kept.** TD runs the original place, 948.918932984 m, beside the critical distance and both sides of it (section 4).
- **No literal thresholds.** Stage A reads no tick count and adds no data value. Every threshold a test uses comes from the loaded data (section 4).
- **The direct `Traffic::check` caller is untouched.** `traffic_tests.rs:2325` stays as it is, because no signature changes.
- **The system model's gap references.** Rule 13's "Not kept yet" gains the rounding case at the handoff, with T-2306, T-2308 and T-2311 named (section 7).
- **A claim corrected.** "Stage A changes only cars above their own desired speed" was false. The exact case where a front sits exactly at a link's end is now named and tested as TE (section 2).
- **Hashes are fresh, and the tree is moving** (Base).

## Level, roles, base

**Level: key.** D-0160 says an area without a mark is key (`project/decisions/D-0160.md:120,130-132`). sim-traffic has no mark (`project/areas.yaml:738`).

**Roles** are those of plan 5.
- **Plan:** Claude Opus 5.5 at max, in Fable's place. The owner wrote on 2026-12-12: "For this and nested sessions yes, opus 5.5 max may do it".
- **Plan review:** Codex gpt-6.3-astra at max.
- **Build:** Codex gpt-6.3-astra at max. The owner said: "Delegate most of work to codex astra 6.3 max".
- **Build review:** a Claude model, when the owner asks: "I'll ask you to run cross-review later". By D-0154 the reviewing model differs from the builder (`project/decisions/D-0154.md:18`).
- **Registry writes** belong to the sim-extra session. The builder writes code, tests, pages and evidence.
- **The task ends in review.** Nobody approves it and nobody commits.
- **If Codex runs out mid-build,** the last complete step stands and the task is marked not reviewed.

**The tree is moving.**
- The fingerprint (`project/reviews/T-2151/baseline/README.md:16`) was 6ae12490b96d061b at 01:33Z. It was fef8d1cc448bde44 at 02:26Z and eaebb4e5351452fe at 02:35Z.
- Another lane's files moved it: `crates/sim-server/examples/*.rs`, `data/text/texts.csv`, and outside the fingerprint `game/main.gd` (T-2264) and `game/tests/district.gd`.
- No traffic file changed. F0 is therefore taken only at a quiet point (step 0).

Hashes, read 2026-12-13 from 02:20Z to 02:35Z:

| file | sha256 |
|---|---|
| driving-simulator/crates/sim-core/src/traffic.rs (2,235 lines; 2,031 production by `count()`) | efb62af4562dd571736502ee48f0cf6755befd57609ccaeba950465ea1009f00 |
| driving-simulator/crates/sim-core/src/traffic_tests.rs (6,316 lines) | 08add5d6c9eb65533193e0d4bfe12bce97bbc7b1505241606427db1f3f9dac00 |
| driving-simulator/crates/sim-core/src/traffic_map.rs | 0cd281d787479010bedbabac30e2a808cba17a89db7d33daf25815fc1ea9a81a |
| driving-simulator/crates/sim-core/src/traffic_data.rs | abba2de95440fb9b47cda315214ba1560800f0f4351d0ba78c5226fb59cba4ae |
| driving-simulator/data/traffic/default.toml | 9288b77252541b9613f5c0e7e89243eba08610774f6d9ead4646148ca15b2252 |
| driving-simulator/crates/road-network/src/transform.rs | b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248 |
| driving-simulator/crates/road-network/src/locate.rs | 5aa3056ae6bdd025e8ad9b78a61a9b703df538c6d1fa085974156cb399902bbf |
| driving-simulator/crates/road-network/src/lib.rs | 3bae1ff4f967fce75fb2b1840c33922073f268246ad42c6a76357fd9934541b9 |
| driving-simulator/crates/district-gen/src/lib.rs | 1799a9fe48018329a2e547f7164990b3ff4d45be75072731fa0a97a20bd91dd1 |
| driving-simulator/crates/sim-core/tests/traffic_replay.rs | 3d97ae4be66fd7490919d631cd9bec7f68c757158bc3a6406ed5e5344c328f11 |
| driving-simulator/game/tests/traffic_frames_data.toml | df7cd3ffe164645576e52a590153c3810d167592b3d2d436d64a52aab719b683 |
| driving-simulator/game/tests/traffic.gd | f80ab749ab80964e913c27412747d32785dbfe739a5b62deca53ccce06d08340 |
| driving-simulator/game/tests/district.gd (changed 02:24Z) | 9b2cb095e90f941800f3e5df782de2afaea3c5ec2704715d2f601962772127a4 |
| driving-simulator/game/main.gd (T-2264) | 8d02d4fb9def6dbdf35efcc45ce112ae3f07c1a56c0e44a96ea206ea1db20f6c |
| driving-simulator/run.sh | ebfb3de7fd235d0c748e9f74d2c6b97c3057d9d8f7055d0887670edd21504fb8 |
| docs/driving-simulator/sim-traffic/README.md | 8ddd71bad221166360e63587bd8a15fa4b7756a1f7fb76b5518a971143d834fa |
| docs/driving-simulator/sim-traffic/driving.md | 63f01d3a2f581c33524c1b7af9b52e18f9d27d14c93cebc92a6b9b0bbde44c13 |
| docs/driving-simulator/sim-traffic/checks.md | 3ea34c62521a114cde94b3ef094dbc19062b9de8e04b3896ae3381787685796e |
| docs/driving-simulator/system-model.md | 38c3d86e38ec175a7c36edfdaa420d44c2cfa8a20c64036a7c91c99b854cdbf3 |
| project/tasks/T-2321.md | d3fffc31374a684bf091b4540a5ef5675ccab75c2a07db6475f761518ff04766 |
| project/work/T-2321.md | 1637221a5a4887296b9d7e300bf336660bf30031f97a3616ff38becfecd1c8dc |
| project/tasks/T-2306.md | 2766e767aeaa6c186712b165448b0cdc09fe6d6dc5da5266edbfe2141005d127 |
| project/decisions/D-0184.md | c057e80e458f7fe4fa3184dba52647ca112ce07ea13333809298a8ea86769614 |
| tools/module-graph.py | 1a9f4b6fe9253b63829d967fb081cd9a85f6dc88fabf599a21bd91fb10dd3dc8 |
| .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/game.sh | ce2849612ab587e0333bf699178415a17080e0acfb7f0cf9a09a90bfd977e082 |
| .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/runc.sh | 13f9443a12e158c17c98dcd91c6af6b729997cbe5a121a98dd6a0037881c63a8 |

## 1. Is it still needed

**Yes.** Nothing has delivered any part of it.
- The loop at `traffic.rs:1621-1635` brakes for every link ahead whose desired speed is below the car's speed (:1627-1632), whether or not that speed changed.
- A cut piece is a clone of its lane, limit included (`transform.rs:35-89`). A cut ahead is therefore a braking event today.
- T-2321's filed scene, worked out:
  - A car at 11 m/s on a 36 km/h lane has a free acceleration of 1.8 × (1 − (11/10)⁴) = −0.83538 m/s².
  - A cut 4 m ahead makes the loop ask for (121 − 100)/8 = 2.625 m/s², above 0.3 × 2 = 0.6, so the car brakes at −2.625.

**Partly overtaken.** Box 1's "admit on the same tick" and box 2's admission check need T-2107's lane changes, which are paused for the owner. This plan builds and proves the planner part and box 3. Boxes 1 and 2 stay unticked until T-2107's admission test runs (section 10).

## 2. The change

**The rule.** The planner brakes for a link ahead only where that link's desired speed differs from the link before it on the route. The first comparison is with the car's own link.

**What it removes.** A cut adds a link whose desired speed equals the link before it, so it adds no braking event and moves none.

**What it keeps.**
- A real lower limit, and a curve that lowers `v0_of` (`traffic.rs:1600-1607`), still differ from the link before. Each is braked for at the same distance and with the same demand as today.
- Equal desired speeds compare equal bit for bit. Each is the same expression: `limit[id] × speed_factor` (`traffic_map.rs:333-337`). A connector's speed is `min(limit[from] × factor, curve)`.

**Exactly where it changes today's answer.**
- Take two events in a row with the same target speed t, at distances 0 < d1 < d2. The later one needs less, (v² − t²)/(2·d2) < (v² − t²)/(2·d1). Correctly rounded division keeps that order.
- So a later equal event never lowers the acceleration below the earlier one's, and never fires when the earlier one did not.
- The new rule therefore differs from the old in two cases only:
  - **(a) A car faster than its own link's desired speed,** with an equal-speed boundary within 150 m whose demand passes the threshold. The boundary can be a cut, an authored marking boundary or a straight path that keeps the lane's speed.
  - **(b) A front exactly at its link's end.** The step keeps such a front on its link (`traffic.rs:354`, `while car.s > …`). The next link's event, at distance zero, is skipped (`:1628`, `distance > 0.0`), and a following equal-speed link no longer fires.
- Case (b) also covers a car below its own desired speed: the round-5 point. After the change, the cut network answers as the uncut one does in both cases.
- Not anticipating a lower limit that begins exactly at the front is today's rule. It is kept, and named as a limit (section 8).

**Rule 25.** The builder lists every walk over route links in `traffic.rs` that reads a value per link, in `class-FA.txt`. For each one it says why a boundary with equal values adds no event, or reports it as a finding without fixing it here.

The walks to cover:
- the anticipation loop (:1621-1635);
- the leader search (:1638-1681), which measures to road users;
- the crossing walk (:1685-1701), which merges stretches across joined lanes;
- `next_path` (:1744 onward);
- the registration and body walks;
- `room_after` and `free_beyond`;
- `along_route` (:1050).

## 3. The code, by file

**`driving-simulator/crates/sim-core/src/traffic.rs`** changes only in the loop at :1621-1635, which becomes:

```rust
    // Lower speeds ahead (a curve, a lower limit): brake in time to reach them, only where the desired speed changes
    // from the link before, so a cut between pieces with one limit is no braking event (T-2321).
    let mut before = v0;
    let mut distance = link_length(map, here) - car.s;
    for &ahead in &car.route[car.step as usize + 1..] {
        if distance > look {
            break;
        }
        let target = v0_of(ahead);
        if target != before && target < car.v && distance > 0.0 {
            let needed = (car.v * car.v - target * target) / (2.0 * distance);
            if needed > config.driver.anticipation_share * car.driver.decel {
                accel = accel.min(-needed);
            }
        }
        before = target;
        distance += link_length(map, ahead);
    }
```

- `v0` is `v0_of(here)` (:1608).
- If clippy flags the float comparison, the builder adds `#[allow(clippy::float_cmp)]` on the statement. Its comment says the two values come from one expression.
- Production lines go from 2,031 to about 2,035, counted at the first compile.

**`driving-simulator/crates/sim-core/src/traffic_tests.rs`** gains about 600 lines:
- the header paragraph, "Since T-2321: …", in two sentences;
- `mod record`, the harness, at file level beside `Checks`;
- `mod anticipation`, with every test of section 4.

**Nothing else changes.**
- No `Car` field, no public type or function, no `Traffic::check` signature.
- No snapshot format: `FORMAT_VERSION` stays 11. No traffic data value: the data stays at version 3.
- `traffic_frames_data.toml`, `tests/traffic_replay.rs` and the game stay as they are.

## 4. The tests

Every test first asserts its scene in a message that starts "scene:". A failure there means the fixture is wrong, never the build.

**Every threshold comes from the loaded data, never a literal:**
- `config.driver.anticipation_share × driver.decel`;
- `tmap.limit[...] × speed_factor`;
- `config.driver.look_ahead_m`.

The hand figures (−0.83538, 2.625, 51.083676) are checked against the data. If the data changes, the scene fails loudly.

### The record (D-0184 (2))

`mod record` holds each difference a test reproduces.

**A row has these fields:**
- `task`, `test`, `version` (the cuts and densification, in order), `case` (seed, offset or place) and `tick`;
- `predicate`, `expected` and `observed`;
- `demand_error_mps2`, and `distance_error_m: Option<f64>`.

**`hold_to(rows, outcomes) -> Result<(), String>`:**
- agreement with no row passes;
- a difference equal to its row passes, every field equal. The errors are written in Rust's round-trip form `{:?}`, so they are compared exactly;
- a difference with no row fails, and prints the row it would need;
- a row that matches no difference fails with "exact agreement is now required: remove the row".

**Every row must be pure rounding.** For a numerical row the test asserts both of these:
- the observed demand equals (v·v − t·t)/(2.0·d_obs) bit for bit, where d_obs is the version's own summed distance;
- its distance error equals that version's own error at the event.

Any other difference is a finding, and the build stops.

**H1** (`the_record_fails_an_unlisted_difference_and_a_listed_row_that_agrees`) feeds the harness three cases: an unlisted difference, a listed row that agrees, and a row whose observed value differs. All three must fail.

### Worlds

**W2: two parallel lanes, from district-gen TOML.**
- One street "M": kind main, one-way, two lanes along +x, from x = 0.
- One side street "S" crosses it at a junction with `control = "stop"` and `minor = ["S"]`. M's paths then have priority.
- X is sized so that M's run before the junction is 200 m to within 1 m.
- Before `RoadMap::new` the test sets `speed_limit_kmh` on each lane of the run, as the scene needs. The car's lane is "the target" and the lane beside it "the source".
- **Scene asserts:**
  - the plain target run is one piece;
  - the two lanes are beside each other, going the same way;
  - the run's length;
  - the limits read back from `tmap.limit`.
- Routes come from `straight_on` (`traffic_tests.rs:4679`). Cars are placed by progress from the run's start, with a helper that walks the route's pieces.
- The car is `Traffic::place`'s: factor 1, a = 1.8, b = 2 (`traffic.rs:2057-2063`). The config is `quiet()` (`traffic_tests.rs:58`).
- Cuts are lines across the road at a distance along the target: `across(map, lane, s)` (:255), then `cut_across`. The test asserts the piece count after each cut, so the 0.5 m minimum (`transform.rs:341`) dropped none.

**D: a hand-built diagonal.**
- Built as `Network { name, streets: vec!["D"], lanes, ..Default::default() }`, since `Network` derives `Default` and its fields are public (`road-network/src/lib.rs:262-279`).
- district-gen makes only streets along x or z (`district-gen/src/lib.rs:1-2,57`).
- Each lane has:
  - width 3.25, kind Main, street 0;
  - kerbs on both sides with no line;
  - `next` and `previous` chained.
- **D1, for TD:** L0 = [(0,0), (800,600)] at 50 km/h, then L1 = [(800,600), (880,660)]. The test sets `run.tmap.limit[L1] = 3.0` (the field is `pub(crate)`, `traffic_map.rs:230`).
  - So the event's desired speed is exactly 3 m/s, the original's curve speed.
  - The planner reads a curve and a limit through one function (`traffic.rs:1600-1607`). TA's curve control covers a real path.
- **D2, for TB:** L0a = [(0,0), (736,552)] at 50 km/h, L0b = [(736,552), (800,600)] at 20 km/h, and L1 after it.
- The config is `quiet()` with `anticipation_share = 0.9`, which `TrafficConfig::check` allows (`traffic_data.rs:115-145`). With the placed b = 2, the threshold is 0.9 × 2 = 1.8 exactly. With 0.3 × 6 it would be 1.7999999999999998.
- The car sits at its own desired speed: v = `tmap.limit[L0]` = 50/3.6. So its free acceleration is 0, which the scene asserts.
- If `Network::check` or `TrafficMap::new` refuses the hand-built network, the builder fixes the fixture, never the check, and reports it.

### TA: the structural case (red first, linked to T-2321)

`an_unchanged_limit_after_a_cut_is_no_braking_event`, two scenes, both on W2.

- **Scene 1, T-2321's own.** The source is at 45 km/h and the target at 36 km/h throughout. The car is at 20 m on the target at 11 m/s.
  - **Versions:**
    - plain;
    - both lanes cut at 24 m;
    - four seeds, `Seeded(0x2321_0A01..=04)`, each with three cuts across the road: one in [2, 18] m (behind), one in [21, 37] m (ahead, inside the old loop's 17.5 m reach) and one in [40, 170] m. Seeds 2 and 4 are then densified at 1 m.
  - **It asserts** `run.decide(None, 1)`'s acceleration in every version equals the test's own free acceleration, a·(1 − (v/v0)⁴), within 1e-12 m/s². The scene asserts that figure is −0.83538 within 1e-9.
- **Scene 2, TE, the front at a limit's start.** The target is 45 km/h over [0, 30] m and 25 km/h from 30 m, authored by a cut at 30 m. The car's front sits exactly at the first piece's end: step 0, s = `map.length` of that piece.
  - The car is at 11 m/s, below its own 12.5 m/s.
  - **Versions:** plain, and with a cut at 33 m that keeps 25 km/h.
  - **It asserts** the acceleration equals the free acceleration, 1.8 × (1 − (11/12.5)⁴) = +0.72055, in both versions. The scene asserts the planner's distance to the 25 km/h piece is exactly 0.0.
- **On FT** the test carries `#[ignore = "T-2321: a cut with one limit brakes the car; exact agreement once the fix lands"]`.
  - Run with `--ignored`, it fails on every cut version.
  - Beside it, an ordinary test, `an_unchanged_limit_after_a_cut_brakes_the_car_today`, holds the rows naming T-2321 through `hold_to`, and passes.
  - **The predicted rows**, at tick 1, with predicate "a braking event at a link whose desired speed equals the link before":
    - cut at 24 m: expected −0.83538, observed −2.625, demand error −1.78962 m/s², no distance error;
    - TE cut at 33 m: expected +0.72055, observed −12.12912, error −12.84967 m/s²;
    - each seed: observed −21/(2·(c − 20)) for its nearest cut c ahead. On the densified seeds this is from the 1 m pieces, so it is −10.5 or less.
  - The builder writes the seeds' rows from FT's output.
- **On FA:**
  - The rows test is first run once and must fail with "exact agreement is now required" (`record-switch-FA-pre.txt`).
  - It is then deleted, and TA's marker is removed. TA passes in the ordinary suite.
  - Box 3 asks for exactly this: a seeded expected failure first, then exact agreement and its before and after.

### The positive controls (pass on FT and on FA)

- **The lower limit:** `a_real_lower_limit_ahead_is_braked_for_however_the_lane_is_cut`.
  - On W2, the target is 36 km/h with a 25 km/h piece from 30 m. The car is at 20 m, at 11 m/s.
  - **Versions:** plain, a cut at 24 m (36 km/h kept) and a cut at 31 m (25 km/h kept).
  - **It asserts** −(121 − (25/3.6)²)/(2·10) = −3.6387346 m/s² in every version. The test computes this itself.
  - The old loop also passes, since its artificial events need less.
- **The curve:** `a_curve_ahead_is_braked_for_however_the_lane_is_cut`.
  - On W2, the target is 36 km/h. The straight path at the run's end has `run.tmap.curve[c] = 3.0`, and the car is 50 m before the run's end, at 11 m/s.
  - `explain` must show the junction letting it go.
  - **Versions:** plain, and a cut 10 m before the run's end.
  - **It asserts** −(121 − 9)/100 = −1.12 m/s² in both.

### TD: the original diagonal reproduction (record rows naming T-2306)

`the_braking_for_a_lower_speed_after_a_long_diagonal_is_held_to_the_original_line`, with its ignored twin `…_exactly` (`#[ignore = "T-2306: exact agreement once T-2308, then T-2311, lands"]`).

- **The scene asserts the lengths first,** each to 1e-9 m:
  - L0 plain: 1000.0;
  - densified at 1 m: 1000.0054321289062;
  - split at (296, 222), hand-built, then densified: 369.9998474121094 + 629.9999389648438 = 999.9997863769531.

  I reproduced these figures with an f32 emulation of `densify` (`transform.rs:11-33`) and the map's sums (`locate.rs:53-61,540-543`). A cut through `cut_across` would add its own rounding of the cut point, so the split is built by hand.
- **The places:**
  - x = 1000 − (d\* + δ), with d\* = (v·v − t·t)/(2·threshold) = 51.08367626886145 m, for δ ∈ {−20, −6, −5, −1, −0.1, 0, +0.1, +1, +5, +6, +20} mm;
  - and the original place, x = 948.918932984 m.
- **Equal inputs** means the same progress from the line's start, as a vehicle that drove the same distance carries. In the split version the car is on the second piece, at x − (first piece).
- **The reference** is the plain network's own arithmetic: r = 1000.0 − x, demand (v·v − t·t)/(2.0·r), and the answer "brakes" if the demand is above the threshold, strictly.
  - This is the quantity the planner compares (`traffic.rs:1629-1630`), not an integrated speed change. T-2107's admission must hold its own reference to its own quantity.
  - The plain version must agree with the reference bit for bit at every place, before any other version is judged.
- **Observed:** the acceleration from `decide` (0, or −demand when it brakes), and d_obs, summed by the test from `map.length` in the planner's order.
- **Versions:**
  - plain;
  - densified;
  - split, then densified;
  - control: L1 alone cut at (840, 630), after the event, which must agree with no row.
- **Predicted rows** (`demand error` = observed − reference demand; `distance error` = d_obs − r):
  - densified, at −5, −1 and −0.1 mm and at the original place: expected brakes, observed none, demand error about −1.914e-4 m/s², distance error +0.005432 m;
  - split then densified, at 0 and +0.1 mm: expected none, observed brakes, about +7.527e-6 m/s², −0.000214 m;
  - at 0 mm the reference demand is 1.7999999999999987, so it says none;
  - no row for the plain version or the control.
- **On FT and on FA the rows are the same.** The car is at its own desired speed and the event is a real change, so stage A cannot move them. Showing that is part of the evidence.

### TB: a lower limit inside the line (error to the event)

`the_braking_for_a_lower_limit_inside_a_long_diagonal_is_held_to_the_original_line`, with its ignored twin `…_exactly` under T-2306.

- **The event:** L0b's start at 920 m, with t = `tmap.limit[L0b]` (20 km/h) and d\*_B = 45.01028806584362 m.
- **The reference** distance is 920.0 − x. L0a's plain length is exactly 920.
- **The places:** δ ∈ {−20, −6, −1, −0.1, 0, +0.1, +1, +6, +20} mm from d\*_B.
- **Versions:**
  - plain;
  - densified;
  - four seeds, `Seeded(0x2321_0B01..=04)`, each with two cuts on L0a in [100, 820] m, then densified;
  - control: cuts on L0b and L1 only.
- **The distance error is measured to L0b's start,** never taken from the line's total. Densified, L0a sums to 920.0039672851562, so the error is +0.003967 m where the whole line's is +0.005432 m.
- **Predicted rows for the densified version:** at −1, −0.1 and 0 mm, expected brakes, observed none, about −1.586e-4 m/s². There are none at ±6 or ±20 mm. A prediction from the line's total would wrongly add −6 mm.
- The seeds' rows are written from the first run's output, under the harness's rule.

### Mutants, each run once and reverted with `mutant.py`

| mutant | change | turns red |
|---|---|---|
| M-anticip | the condition back to `if target < car.v && distance > 0.0 {` | TA, both scenes |
| M-flat | `accel = accel.min(-needed);` becomes `let _ = needed;` | both controls, TD and TB: the plain version leaves the reference |
| M-before | `before = target;` removed | TE alone |

## 5. Drives, long runs, replay and the game

- **The scripts** are T-2250's, copied into `.git/claude-handover-2026-12-06/sim-extra/T-2321/scripts/` (step 0).
  - Their paths are redirected, `runc.sh`'s `here` included, and `grep -n T-2250` over the copies must print nothing.
  - `game.sh`'s `inputs()` gains `-o -name '*.toml'`, so `traffic_frames_data.toml` is hashed.
- **What runs, at F0 and at FA:**
  - the workspace suite;
  - all 38 drives, two of which carry traffic: `district-contact`, seed 7, and `district-route-traffic-clean`, seed 1;
  - the district's two-hour runs, the several-seed runs, and the large grid in release (five seeds of 2,000 vehicles, 33 to 75 minutes);
  - the replay twin;
  - the game's traffic check (B1, of 540 s) and its district check (DISTRICT OK).
- **Comparisons:**
  - drives file by file with `compare-drives.py` F0 → FA, then `baseline.py` and `added.py`;
  - long runs seed by seed with `longrun-compare.py`. The large grid is compared field by field.
- **Expected:** few or no differences, since cases (a) and (b) are rare in driving. That is a guess, not a measurement.
- **Every difference is explained before anything is recorded again.** `stage-A-diff.txt` names, for each one:
  - the first divergent tick;
  - the vehicle;
  - the boundary of equal desired speed it no longer brakes for.

  To find the vehicle, the builder may add a temporary ignored probe. At that tick it lists each vehicle whose old condition would brake and whose new one does not. The probe is removed afterwards, and the manifest diff shows it gone.
- **Re-recording,** if needed, comes only after the explanation. It follows `project/reviews/T-2151/baseline/README.md`. F0's and FA's captures are kept, and the re-recorded drive is captured again.
- **The game's inputs** (`*.gd`, `*.tscn`, `*.godot`, `*.toml`, `run.sh`, `rustc -vV`) are compared between the F0 and FA game runs.
  - If another lane changed them in between, B1 is reported beside the changed files, not as a difference made by T-2321.
  - The two windowed checks are not run.

## 6. Performance, authorization, boundaries, size

- **Performance:** one f64 comparison per link already walked, within the 150 m look-ahead. There is no new walk and no allocation.
- **Authorization:** no new input, message, field, data value or public function. The game and the snapshot are unchanged.
- **Boundaries:**
  - Only `plan` in `traffic.rs` changes. No module's contract changes, and `traffic_map` and `traffic_data` are untouched.
  - The upward-edge test is unaffected.
- **Size: m**, as filed: about 4 lines of code, about 600 lines of tests, four pages and the runs.
- **The size table** in `project/module-sizes.yaml` still says 2,006 production lines for `traffic.rs`. This task does not refresh it: the table is dated as a whole.

## 7. The pages and their budgets

Page sizes were measured with `docshape.ts`'s rule. My Python copy gives 19,829, 19,828, 6,420 and 15,665, which matches the reviewer's figures. The budget is 20,000 characters.

**The README** (`sim-traffic/README.md`) is at 19,828. With this edit it comes to about 19,966. In the cut paragraph (:170-172), the sentence "So a cut changes nothing, as rule 13 … asks." becomes:

> A driver brakes for a lower speed ahead only where its desired speed changes, so a cut adds no such braking. Each distance is still a sum of rounded piece lengths, which [rule 13](../system-model.md#the-road-network) lists as not kept yet.

**`system-model.md`** is at 19,828. With this edit it comes to about 19,986. Rule 13's "Not kept yet" (:195-197) gains one sentence after T-2179's:

> Rounded sums of piece lengths can move a comparison at its threshold: [each case](sim-traffic/checks.md#the-record) is an expected failure under T-2306 until T-2308, then T-2311.

- The structural gaps of D-0184 (3), T-2313 to T-2320, are T-2306's acceptance 4 to list. They also need room this page does not have.
- If either page passes 20,000 after the edit, the builder stops and reports. A split is not this task's.

**`driving.md`** is at 6,420. With this edit it comes to about 6,614. After "…passes 0.3 times its comfortable deceleration." (:38) comes:

> It does so only where the desired speed changes from one link of its route to the next: a cut between pieces with one limit, or a straight path that keeps the lane's speed, is no braking event.

**`checks.md`** is at 15,665. With these edits it comes to about 17,500.
- **A new section, `### The record`:** what a row holds; that an unlisted difference and a stale row both fail; the ignored twins; and that today's records name T-2306 until T-2308, then T-2311.
- **Rows in "The walking tests"** for TA, the two controls, TD, TB and H1, each naming rule 13.
- **Rows in "Run by hand"** for the two twins.

**After each page** the builder runs the docs lint. Sentences are at most 35 words. After the last page it runs `pagesize.ts` over all four.

## 8. Limits, risks, not in it

**Limits, kept and named:**
- A lower limit that begins exactly at a driver's front is not braked for in advance (`traffic.rs:1628`). This is today's rule, and the next step's free term slows the car.
- I propose, without filing, "A lower limit that starts exactly at a driver's front is braked for in advance". Filing waits for the owner's word.

**Risks:**
- **The tree moves.** F0 is taken at a quiet point, and earlier evidence is reused only when every input matches (step 0).
- **Today's traffic may change** in cases (a) and (b). Every difference is explained first.
- **The hand-built network** may need fields I did not foresee. The builder fixes the fixture and reports.
- **A row outside the predictions** is analysed before it is written.
- **B1 is noisy:** T-2250 measured it between 395.8 s and 440 s.

**Not in it:**
- lane changes and their admission;
- the record rows of any other case T-2306 lists;
- structural defects T-2313 to T-2320;
- module-table refreshes;
- the windowed game checks.

## 9. The runs, in order, with exact commands

**Conventions.**
- Everything runs from the repository's root.
- `S=.git/claude-handover-2026-12-06/sim-extra/T-2321/scripts` and `B=.git/claude-handover-2026-12-06/sim-extra/T-2321/build`.
- Each cargo run goes through `runc.sh`, which runs `quiet.sh` first and appends `exit=` and the wall time.
- `fp=$(bash $S/fp.sh)` before each run labels the files.
- A code change after a step's runs reruns that step and every later one.

**A0. The session, before the first edit.**

```
project-tracker/bin/plan-review T-2321 --plan .git/claude-handover-2026-12-06/sim-extra/T-2321/plan-1.md
project-tracker/track log T-2321 --kind progress --as claude "Plan review round 1 … verdict build …"   # only on a build verdict
project-tracker/track start T-2321 --as claude
project-tracker/track set T-2321 links.code=driving-simulator/crates/sim-core/src/traffic.rs links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs
```

Nothing is written to T-2107.

**Step 0. The builder sets up, with no cargo.**

```
mkdir -p $S $B
cp .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/{quiet.sh,fp.sh,power.sh,runc.sh,mancheck.sh,drives.sh,game.sh,longrun.sh,mutant.py,compare-drives.py,longrun-compare.py,testsum.py,pagesize.ts} $S/
sed -i '' 's#sim-extra/T-2250/#sim-extra/T-2321/#g' $S/*.sh $S/*.py
# edit game.sh's inputs(): add  -o -name '*.toml'  to its find; then:
grep -n 'T-2250' $S/* > $B/scripts-grep.txt; echo "grep_exit=$?" >> $B/scripts-grep.txt      # must be 1
diff .git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/game.sh $S/game.sh > $B/scripts-diff.txt
bash $S/quiet.sh; bash $S/fp.sh > $B/fp-1.txt; date -u +%FT%TZ >> $B/fp-1.txt
# ten minutes later, with no edit by this task in between:
bash $S/fp.sh > $B/fp-2.txt; diff $B/fp-1.txt $B/fp-2.txt   # the fingerprints must be equal; else wait and repeat
fp=$(bash $S/fp.sh); bash $S/fp.sh $B/manifest-F0-$fp.txt
cp -p driving-simulator/local/worlds/district.network $B/district.network-before; shasum -a 256 $B/district.network-before > $B/district.network-before.sha256
bash $S/power.sh $B/power-step0.txt
```

- The builder also writes `step0.txt`: the statuses of T-2321 and T-2107, the hashes of the six files this task edits, F0, the game inputs and the machine.
- The game's inputs are listed once more just before the first game check.
- **Reuse:** F0's befores are reused from earlier evidence only if F0 equals that evidence's fingerprint and every input matches. T-2250's F2, 19ec28163d2ab015, does not, so everything runs.

**Step 1. Befores, on F0.**

```
bash $S/runc.sh $B/suite-F0-$fp.txt test --manifest-path driving-simulator/Cargo.toml --workspace --no-fail-fast
bash $S/runc.sh $B/replay-F0-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --test traffic_replay -- --ignored
bash $S/drives.sh F0
bash $S/game.sh F0 traffic
bash $S/game.sh F0 district
bash $S/longrun.sh hours F0 $B/manifest-F0-$fp.txt
bash $S/longrun.sh full F0 $B/manifest-F0-$fp.txt
bash $S/longrun.sh grid F0 $B/manifest-F0-$fp.txt
```

**Step 2. FT: the tests, with the code unchanged.**

Add `mod record`, H1, TA (ignored) with its rows test, both controls, TD and TB, and their twins. `traffic.rs` must still be efb62af4….

```
fp=$(bash $S/fp.sh)
bash $S/runc.sh $B/red-FT-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation -- --include-ignored
python3 -B $S/testsum.py $B/red-FT-$fp.txt > $B/red-FT-summary-$fp.txt; echo "exit=$?" >> $B/red-FT-summary-$fp.txt
shasum -a 256 driving-simulator/crates/sim-core/src/traffic.rs >> $B/red-FT-summary-$fp.txt
```

- The exit must be 101.
- The failures must be exactly TA, `…long_diagonal…_exactly`, and TB's twin if TB has rows.
- No failure line may start with "scene:".
- H1, the rows test, both controls, TD and TB must pass.

**Step 3. FA: the fix.**

```
# edit the loop (section 3); then, with TA's rows test still present:
bash $S/runc.sh $B/record-switch-FA-pre.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib an_unchanged_limit_after_a_cut_brakes_the_car_today   # must fail: "exact agreement is now required"
# delete that test and TA's ignore marker; then:
fp=$(bash $S/fp.sh); bash $S/fp.sh $B/manifest-FA-$fp.txt
bash $S/runc.sh $B/green-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation              # exit 0
bash $S/runc.sh $B/twins-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation -- --ignored  # exit 101: the T-2306 twins only
for m in anticip flat before; do python3 -B $S/mutant.py driving-simulator/crates/sim-core/src/traffic.rs $S/m-$m-old.txt $S/m-$m-new.txt $B/mutant-$m-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation; done
bash $S/runc.sh $B/fmt-FA-$fp.txt fmt --manifest-path driving-simulator/Cargo.toml --all -- --check
bash $S/runc.sh $B/clippy-FA-$fp.txt clippy --manifest-path driving-simulator/Cargo.toml --workspace --all-targets -- -D warnings
bash $S/runc.sh $B/suite-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml --workspace --no-fail-fast
python3 -B -c "import importlib.util as u; s=u.spec_from_file_location('mg','tools/module-graph.py'); m=u.module_from_spec(s); s.loader.exec_module(m); print(m.count(open('driving-simulator/crates/sim-core/src/traffic.rs').read()))" > $B/size-FA-$fp.txt
diff $B/manifest-F0-*.txt $B/manifest-FA-$fp.txt > $B/manifest-diff-F0-FA.txt   # only traffic.rs and traffic_tests.rs
```

- `m-<name>-old.txt` and `m-<name>-new.txt` hold section 4's exact lines.
- Each mutant must exit 101 on its named tests only, with the sum after equal to the sum before.
- TD's and TB's rows must equal FT's (`rows-FT-FA.txt`).
- The class list goes to `class-FA.txt` (section 2).

**Step 4. Afters, on FA.**

```
bash $S/drives.sh FA
python3 -B $S/compare-drives.py $B/drives-F0-<F0 fp> $B/drives-FA-$fp > $B/drives-diff-FA.txt; echo "exit=$?" >> $B/drives-diff-FA.txt
bash $S/longrun.sh hours FA $B/manifest-FA-$fp.txt
bash $S/longrun.sh full FA $B/manifest-FA-$fp.txt
bash $S/longrun.sh grid FA $B/manifest-FA-$fp.txt
for r in hours full grid; do python3 -B $S/longrun-compare.py $B/$r-F0-<F0 fp>.txt $B/$r-FA-$fp.txt > $B/$r-compare-FA.txt; done
bash $S/runc.sh $B/replay-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --test traffic_replay -- --ignored
bash $S/game.sh FA traffic
bash $S/game.sh FA district
```

Then `stage-A-diff.txt`: each difference explained, or "none". Any re-recording comes only after that (section 5).

**Step 5. The pages.** These run in `project-tracker/`, after each page.

```
nix develop --command node --import tsx scripts/docs-lint.ts > ../$B/docs-lint-<n>-<page>.txt 2>&1; echo "exit=$?" >> ../$B/docs-lint-<n>-<page>.txt
```

After the last page:

```
nix develop --command node --import tsx ../$S/pagesize.ts ../docs/driving-simulator/sim-traffic/README.md ../docs/driving-simulator/system-model.md ../docs/driving-simulator/sim-traffic/driving.md ../docs/driving-simulator/sim-traffic/checks.md > ../$B/page-sizes-FA.txt
```

**Step 6. The session.**

```
bash $S/quiet.sh
project-tracker/track docs touch T-2321 tech docs/driving-simulator/sim-traffic/README.md
project-tracker/track docs touch T-2321 tech docs/driving-simulator/sim-traffic/driving.md
project-tracker/track docs touch T-2321 tech docs/driving-simulator/sim-traffic/checks.md
project-tracker/track docs touch T-2321 tech docs/driving-simulator/system-model.md
project-tracker/track log T-2306 --kind comment --as claude --file <rows note>   # TD's and TB's rows, test names, reproduction command, output path (T-2306 acceptance 2)
project-tracker/track tick T-2321 3
project-tracker/track log T-2321 --kind done --as claude --file <handoff>
project-tracker/track set T-2321 status=review
project-tracker/track check > $B/track-check.txt 2>&1; echo "exit=$?" >> $B/track-check.txt
```

- The session confirms that rule 13's "Not kept yet" names T-2179 and the rounding case with T-2306, T-2308 and T-2311.
- It confirms that no page still says a cut changes nothing.
- `review.external` stays open until the Claude cross-review the owner asks for. Nobody approves or commits.

## 10. The handoff (draft; the session fills in the brackets)

**What.**
- A driver now brakes for a lower desired speed ahead only where it changes from one link of its route to the next (`traffic.rs`, `plan`, about four lines). A cut between pieces with one limit is no longer a braking event.
- Real lower limits and curves are braked for as before.
- Tests:
  - TA, with its front-at-a-limit's-start scene;
  - two positive controls;
  - TD, the original diagonal at 948.918932984 m and at its critical distance;
  - TB, a lower limit inside the line;
  - the record harness and H1.
- Pages: the README's cut paragraph, the driver model on `driving.md`, a record section and rows on `checks.md`, and rule 13's "Not kept yet". Each page's size is given.

**How verified.**
- **Red and green:** red on FT ⟨fp⟩, with the T-2321 rows ⟨list⟩, and green on FA ⟨fp⟩. The rows test then failed with "exact agreement is now required" and was removed.
- **Mutants:** M-anticip, M-flat and M-before each turned their named tests red.
- **Checks:** fmt, clippy and the suite ⟨counts⟩.
- **Runs:** drives ⟨same or explained⟩; the long runs and the large grid ⟨seed by seed⟩; the replay twin; the game's checks ⟨B1⟩.
- **Records:** TD's and TB's T-2306 rows were equal on FT and FA, and are logged on T-2306.
- **Size:** `traffic.rs` has ⟨n⟩ production lines.

**Skipped, and why.**
- **Boxes 1 and 2 are open.** Their admission halves need T-2107's lane changes and its admission test. The planner evidence above is their first half.
- **Other things not done:**
  - the windowed game checks;
  - the module-size table;
  - the exact-end anticipation, named as a limit and proposed, not filed.
- **External review:** a Claude model reviews the build when the owner asks.
- **Box 3** is ticked.
