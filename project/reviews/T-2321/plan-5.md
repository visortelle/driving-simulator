# Plan: T-2321, an unchanged speed limit does not trigger braking during a lane change (plan 5)

**Task:** [T-2321](http://127.0.0.1:4400/t/T-2321), "Keep an unchanged speed limit from triggering braking during a lane change". It is size m, in area sim-traffic, with parent T-2085. Its status is todo.

**Scope:** what T-2321's three acceptance boxes ask, and nothing more.
- The fix of plan 1 is kept word for word, since the review judged it sound.
- The tests, the scripts, the drive evidence and the pages are reworked.
- Nothing is recorded against [T-2107](http://127.0.0.1:4400/t/T-2107): no work-log entry, no review file, no field.




## What changed from plan 4

Plan 5 is plan 4 with the round-4 review taken in (`project/reviews/T-2321/plan-4.answer.json`, verdict revise; the fix, the five predicted discrepancies, the curve fixture and the controls reproduced and judged sound). Written by the sim-extra session in the review's wording where it gives one. Each amendment is now made in the operative section itself, not only listed here.

1. **High, expected statuses under strict Bash (section 7).** The rule is `st=0; cmd || st=$?` and then a check of the exact permitted value; any other status, an execution error included, stops the step. The same guard wraps every wrapper that deliberately returns 101.
2. **Medium, one owner per result (section 7).** `expect.py` owns validation: it records the raw status in its file and returns 0 only when every expectation holds, an expected 101 included. `mutant.py` owns the raw result: after a verified restore it returns cargo's raw status, else 2 or 4. The step runs `st=0; mutant.py … || st=$?`, requires st = 101, validates the mutant's file with `expect.py --check FILE --exit 101 --failed <exact set> --passed <N>`, and checks the restore (the file's sum equals FA's) before the next mutant. `longrun.sh` is no longer described as paths-only: both manifest checks propagate their failure and cargo's result is kept.
3. **Medium, the game's clock (section 6).** B1 is recorded as two numbers: the elapsed duration (traffic.gd measures B1 and its timeout in elapsed milliseconds, traffic.gd:466-490) and the simulation ticks; a simulated duration comes from tick differences at 60 Hz. Equal elapsed times are not evidence of equal simulation; the game's success checks stay.
4. **Operative sections (5.1, 5.4).** The two-M-lane increment applies only to approach cuts; the outgoing S cut keeps its own assertions; the initial geometry is told apart from an authored limit-change reference. The claim that a control exceeds the threshold and differs from its twin is limited to C1 and C2; C3 equals its twin by design.
5. **The inventory (section 3, step 0b).** class-F0.txt is completed with the waiting routes, the player's footprint registration, the adjacent-entry groups and the setup room searches; the terminal-lane horizon is assessed against T-2311 and T-2319. Unrelated fixes stay outside this task.
6. **Order (step 3).** The permitted manifest-difference check runs before the suite comparison.
7. **The session's end (step 6).** After the tracker's writes the pages are measured again, the README carries the `<!-- T-2321 -->` marker, the handoff names all four regression functions, and `track check` runs last. `npm run verify` and `track build` are not run by this session: the owner's standing rule for it is that it runs no verify, build or push gate. The views are regenerated at the owner's next build.
8. **Boxes 1 and 2** stay open until the unconditional admission and safety checks pass before T-2107 is accepted. No migration, production module split, traffic-data change or system-model edit.

## What changed from plan 3

Plan 4 is plan 3 with the round-3 review's points taken in (`project/reviews/T-2321/plan-3.answer.json`, verdict revise; the fix and the curve fixture judged sound). Written by the sim-extra session from plan 3 and the review, in the review's wording where it gives one. The main change: the builder no longer gets exact shell lines to copy; section 7 states what every step script must guarantee, and `expect.py` runs each command itself. One line per point:

**Disagreements**
1. **High, the expected-failure sequence.** `expect.py` now executes the command itself: `expect.py --out FILE [expectations] -- <command…>`. It deletes FILE first, runs the command, appends `exit=`, and validates; it accepts 101 only with the named failures and a fresh FILE. Step scripts run with `set -euo pipefail` and call cargo only through `expect.py`. A grep or diff whose nonzero status is expected runs as `cmd; st=$?` followed by a check of that exact value (grep: 1 for no match; diff: 0 or 1 as the step says); any other status, 2 included, stops the step. Each mutant's outer status is checked before the next mutant (section 7).
2. **High, evidence safeguards in the procedure.** `longrun.sh` is changed beyond its paths so both manifest checks propagate their failure while cargo's result is kept. `drives.sh` and `game.sh` check the selected fingerprint before and after each run. Each step clears its own outputs before an attempted start. `complete.py` is written in step 0 and run at the end of step 4; it must exit 0 before the handoff (section 7, steps 0 and 4).
3. **High, the moving checkout.** The paired-before remnants are gone (the risks list, the step-3 manifest comment). Step 0 saves the original `traffic.rs` and `traffic_tests.rs` and their hashes to `$B/orig/` before any edit. Before any suite comparison the manifest diff is checked for differences beyond the two files. If unrelated inputs moved, the pair is invalidated, its evidence kept, and the build restarts from the verified pre-change sources, without overwriting another lane's edits.
4. **Medium, A0.** A0 submits plan-4.md, requires the answer's verdict to be build, and logs that verdict on T-2321's work log before the first edit. The builder follows that plan.

**Missing**
5. W2's assertions are scoped: the two-M-lane increment applies only to approach cuts; the outgoing S cut has its own assertions; an initially single-piece run is told apart from the authored limit-change reference. C2's route membership and curve-cap assertions stay.
6. The seeds are written `0x2321_0A01..=0x2321_0A04`. `complete.py` requires all eight distinct outcomes, the five confirmed discrepancy rows, mutant passing counts of 3, 2, 3 and 3, the full long-run seed sets (five, three and five), and all 38 distinct drive captures.
7. The inventory (section 3) also covers the waiting-route checks, the player's footprint registration, the adjacent-entry walk and the setup room search. Possible finding A, the player's horizon, is assessed against T-2311 and T-2319. Unrelated fixes stay outside this task.
8. The plan-1 stage-B note reference is removed (D-0188 settled it). The historical comparison of `district-route-traffic-clean` includes its changed finish digest.
9. Page sizes are measured again after the tracker's writes (`track docs touch`), and `track check` runs last. The README's braking rule carries a `<!-- T-2321 -->` marker. The handoff names each regression test.
10. No migration of any kind, no production module split, no traffic-data change, no system-model edit.

**Risks** are taken in by points 1 to 3 and 6. `mutant.py` checks the FA source immediately before replacing it and the mutant's contents before restoring. On unexpected contents or an unverified cleanup it stops, keeping the saved original. The game inputs and `rustc -vV` are compared across the selected pair. Seed 0x2321_0A02's unchanged result is intentional.

## What changed from plan 2

Plan 3 is plan 2 with the round-2 review's points taken in (`project/reviews/T-2321/plan-2.answer.json`, verdict revise). The fix (section 4) is unchanged; the review judged it sound. Plan 3 was written by the sim-extra session (Claude Opus 5.5) from plan 2 and the review, in the review's wording where it gives one, while the planner wrote T-2107's plan 6. One line per point:

**Disagreements**
1. **High, the curve control (5.1, 5.4 C2).** W2's M runs from x = −208.25 to 99.75, the reviewer's verified dimensions, and the scene asserts that the M-to-S turning path exists. The outgoing S cut has its own piece-count assertions. `route_to` is extended through the outgoing lane's plain successors, and the scene asserts the added piece is on the route within look-ahead. The curve cap and the selected acceleration must equal the uncut version's.
2. **High, failed checks unnoticed (7, 11).** Every step script runs with `set -euo pipefail`; a command whose failure is expected runs only through `expect.py`, which accepts exit 101 only for the named negative tests. A mutant whose restore is not verified (exit 2 or 4) stops the sequence before the next mutant. A refused start leaves no evidence file that a later step could read: each step deletes its own output names before it runs. Both manifest checks propagate their failure. The source fingerprint is checked before and after every drive and game run, as for cargo tests.
3. **High, the paired-before fallback (6).** Removed. If FA's manifest differs from F0's in any file other than `traffic.rs` and `traffic_tests.rs`, the build stops and reports; the session retakes F0 at a quiet point and every before is run again, F0's original evidence kept beside it. There is no comparison on FA's tree with M-anticip applied.
4. **Medium, the probe (6).** It records the scenario or seed, the winning link pair, the target and the distance where the demand is selected; it tells the first unequal planner answer from the first unequal applied acceleration or state after clamping; it keeps the comparison local to the diagnostic call, with no mutable global state; its output goes to its own file, never the drive CSV.
5. **Medium, the pages (9).** The lower-limit row is split into two sentences, each under 35 words. The README's cut paragraph is scoped to the guarantee this task gives, that an unchanged desired speed adds no braking target; it says other structural differences remain (T-2318, T-2319) and keeps the broader rule 13 gap inventory with T-2306.

**Missing**
6. TA's scene asserts that the filed 24 m cut makes a boundary exactly 4 m ahead of the front, and checks both parallel lanes with their limits and neighbours after every subdivision; a fixture failure prints the seed too.
7. Evidence completeness, checked by `expect.py` and a closing `complete.py`: all eight TA/TE outcomes; the five predicted discrepancies if the discovery run confirms them; each mutant's exact failure set and passing count; every expected long-run seed; all 38 drive captures.
8. The game's inputs and `rustc -vV` are compared across the selected before-and-after pair; any change between them is recorded before a game result is attributed to this task.
9. The handoff names D-0188 (decided 2026-12-13, delegated) for stage B, and keeps for T-2107's acceptance the same-tick admission, safe gap, no overtaking and no overlap, with the diagonal threshold and both sides.
10. Step 0's source inventory is five intended files: two Rust (`traffic.rs`, `traffic_tests.rs`) and three pages (`sim-traffic/README.md`, `driving.md`, `checks.md`). Possible finding B is already filed as T-2318 (the entry horizon on each vehicle's rear on the first lane); possible finding A, the player's horizon in `approach`, is told apart from T-2319 (giving way to the moving player across a cut) and T-2310 (original distances for projection): the builder says which, if any, holds it.
11. No migration, production module split, traffic-data change or system-model edit.

**Risks** are taken in by points 2, 3, 7 and 8, and by section 9's re-measure after every page and tracker write (the README had 57 characters of room at the review).

## What changed from plan 1

The review is `project/reviews/T-2321/plan-1.answer.json` (4f02224a…), with the verdict revise. Below is one line per review point, in the answer's order.

**Claims the review found false (verified: false):**
1. **Hashes.** Everything is re-hashed at 03:16Z. Since plan 1, `game/main.gd`, `system-model.md` and the fingerprint have moved again (Base).
2. **Densifying makes 1 m deadlines.** That was false. Densification is dropped, because it adds no link.
3. **Every seed fails before the fix.** That was false for seed 0x2321_0A02. The old answer is now worked out from the actual boundaries, every seed is kept, and the rows come from a discovery run (5.3).
4. **The 50 m curve control shows permission.** It now asserts that no junction decision applies, because 50 m is beyond `decide_m` (C2).
5. **Overwriting a straight path's curve speed.** This is replaced by a turning path's own finite curve speed (C2).
6. **The lower-limit control's exact 10 m.** The front is now placed exactly 10 m before the event, measured along the pieces, in every version (5.2, C1).
7. **TB's whole-line error and its −6 mm prediction.** TB is dropped; it is T-2306's case.
8. **The raw demand can be seen through `decide`.** No case needs that any more. Every predicate is the acceleration, each control asserts that its own event decides it, and no `#[cfg(test)]` observation is added.
9. **Only the listed reversals differ.** TD is dropped; it is T-2306's case.
10. **Expiry "T-2308, then T-2311".** It now reads "once the fix or T-2308 lands, whichever comes first", since T-2311 is inside T-2308.
11. **B1 measured 395.8 to 440 s.** B1 was 395.8 simulated seconds on both T-2250 runs; 440 s was the whole check's wall time.
12. **The scripts work as written.** They did not. Fingerprints are now compared by value with no time in the file, and every path given to a script is absolute (section 7).
13. **The wrappers pass on exit codes.** They did not. `runc.sh` now exits with cargo's code, and `expect.py` validates every run (section 7).
14. **Every changed drive can be traced to a tick.** It cannot: the build ID changes every final hash. Hash-only differences are now classified separately (section 6).
15. **The compare scripts find every difference.** They did not. They gain exit codes, and a probe finds the first divergence when there is one (sections 6 and 7).
16. **Sentence lengths and the README's distance claim.** The README's whole cut paragraph is rewritten, and the driver-model addition is one sentence of 22 words (section 9).

**The review's disagreements:**
17. **High, numerical evidence.** TD and TB are dropped as [T-2306](http://127.0.0.1:4400/t/T-2306)'s numerical cases. This task adds no numerical row and no note on T-2306.
18. **High, structural predictions and tolerance.**
    - The old answer is the minimum of the free term and every qualifying demand at the actual boundaries.
    - All seeds are kept.
    - After the fix, plain and cut versions must agree exactly.
    - Every row is structural (5.3).
19. **High, positive controls.**
    - C1 is placed exactly.
    - C2 is a genuine turn beyond `decide_m`.
    - C3 sits exactly at the threshold.
    - Each control asserts that its own event decides the acceleration (5.4).
20. **High, step 0 and failures that go unnoticed.**
    - Fingerprints are compared as values only, and F0 is kept in its own file.
    - Every path is absolute.
    - Each run's exit code, test counts and failure names are checked.
    - Each mutant's restore is verified.
21. **Medium, the expiry and TB.** Handled as in lines 10 and 7.
22. **Medium, the drive evidence.**
    - Hash-only differences are classified separately.
    - The historical reports are compared with F0's.
    - A probe finds the first changed decision.
    - Both captures are kept (section 6).

**What the review found missing:**
23. **An exact threshold case.** This is C3, with the mutant M-ge (5.4).
24. **A discovery run, then a pinned FT run.** This is step 2. The record test prints every outcome before it asserts.
25. **Synthetic targets kept identical under subdivision.** TD is gone. In C1 to C3, every piece's limit is read back from `tmap`.
26. **The route-walk inventory before the fix, including `next_signal` and `indicator`.** It is in section 3 and step 0b, with two possible findings, which are recorded and not fixed.
27. **The pages.** The README paragraph is rewritten whole, `driving.md` is shortened, rule 13's links are kept, and the system model is not edited (section 9).
28. **The admission obligations.** They stay T-2107's: boxes 1 and 2 stay open (section 12).

**The review's risks:**
29. **A record can hide an omitted event.** There are no numerical records. C1 and C2 each differ from their event-free twins; C3 equals its twin by design.
30. **Stronger braking can mask a repeated boundary.** Each control's demand is above both the threshold and the free deceleration.
31. **The checkout moves during a run.**
    - Every run records its tree before and after, and a run whose tree changed is rejected.
    - Superseded in plan 4: no paired befores; a moved tree restarts the pair from the saved originals (section 6).
32. **`mutant.py`'s restore.** It checks that the file is still the mutant, restores in `finally`, and stops if someone else edited the file meanwhile.
33. **The historical reports already differ.** F0's reports are the reference for FA's.
34. **The system model's headroom.** It is now 19,930 by `pageSize`, because another lane added about 100 characters. It is not edited.

**The coordinator's direction, beyond the review:**
- H1 is dropped. The discovery run and the record-switch run show both failure modes on real data.

## Level, roles, base

**Level: key.** D-0160 says an area without a mark is key (`project/decisions/D-0160.md:120,130-132`). sim-traffic has no mark (`project/areas.yaml:738`).

**Roles:**
- **Plan:** Claude Opus 5.5 at max, in Fable's place. The owner wrote: "For this and nested sessions yes, opus 5.5 max may do it".
- **Plan review:** Codex gpt-6.3-astra at max.
- **Build:** Codex gpt-6.3-astra at max. The owner said: "Delegate most of work to codex astra 6.3 max".
- **Build review:** a Claude model, when the owner asks: "I'll ask you to run cross-review later". Under D-0154, the reviewing model differs from the builder (`project/decisions/D-0154.md:18`).
- **Registry writes** belong to the sim-extra session. The builder writes code, tests, pages and evidence only.
- **Nobody approves and nobody commits.** The task ends in review.
- **If Codex runs out mid-build,** the last complete step stands and the task is marked not reviewed (the owner, 2026-12-11).

**The tree is moving.**
- The fingerprint (`project/reviews/T-2151/baseline/README.md:16`) has read, in order:
  - 6ae12490b96d061b at 01:33Z;
  - fef8d1cc448bde44 at 02:26Z;
  - eaebb4e5351452fe at 02:35Z;
  - f8693c6014463725 at the reviewer's check;
  - d56232bdaeccfd5f at 03:04Z and again at 03:16Z.
- Another lane's cargo test was running at 03:04Z.
- `system-model.md` changed at 03:04Z and again before 03:16Z. Rule 13 is unchanged and now sits at :190-198.
- No traffic source changed.

**Hashes, read 2026-12-13 at 03:16Z:**

| file | sha256 |
|---|---|
| driving-simulator/crates/sim-core/src/traffic.rs (2,235 lines; 2,031 production by `count()`) | efb62af4562dd571736502ee48f0cf6755befd57609ccaeba950465ea1009f00 |
| driving-simulator/crates/sim-core/src/traffic_tests.rs (6,316 lines) | 08add5d6c9eb65533193e0d4bfe12bce97bbc7b1505241606427db1f3f9dac00 |
| driving-simulator/crates/sim-core/src/traffic_map.rs | 0cd281d787479010bedbabac30e2a808cba17a89db7d33daf25815fc1ea9a81a |
| driving-simulator/data/traffic/default.toml | 9288b77252541b9613f5c0e7e89243eba08610774f6d9ead4646148ca15b2252 |
| driving-simulator/crates/road-network/src/transform.rs | b58b53b5b10b741dc2da4160a2ae7e06487f9583c9c2482fcada0d6c1df28248 |
| driving-simulator/crates/district-gen/src/lib.rs | 1799a9fe48018329a2e547f7164990b3ff4d45be75072731fa0a97a20bd91dd1 |
| driving-simulator/crates/sim-core/tests/traffic_replay.rs | 3d97ae4be66fd7490919d631cd9bec7f68c757158bc3a6406ed5e5344c328f11 |
| driving-simulator/game/tests/traffic_frames_data.toml | df7cd3ffe164645576e52a590153c3810d167592b3d2d436d64a52aab719b683 |
| driving-simulator/game/main.gd (moved) | 212c9a914b89437eaf4da01b42913febbbf02c18761c9ac1be49f2a78e07b721 |
| driving-simulator/run.sh | ebfb3de7fd235d0c748e9f74d2c6b97c3057d9d8f7055d0887670edd21504fb8 |
| docs/driving-simulator/sim-traffic/README.md | 8ddd71bad221166360e63587bd8a15fa4b7756a1f7fb76b5518a971143d834fa |
| docs/driving-simulator/sim-traffic/driving.md | 63f01d3a2f581c33524c1b7af9b52e18f9d27d14c93cebc92a6b9b0bbde44c13 |
| docs/driving-simulator/sim-traffic/checks.md | 3ea34c62521a114cde94b3ef094dbc19062b9de8e04b3896ae3381787685796e |
| docs/driving-simulator/system-model.md (moved) | d423c6f88957012acf8e76ba6b071f4c701d0221e1c823bbbcdc39667229835e |
| project/tasks/T-2321.md | d3fffc31374a684bf091b4540a5ef5675ccab75c2a07db6475f761518ff04766 |
| project/work/T-2321.md | 1637221a5a4887296b9d7e300bf336660bf30031f97a3616ff38becfecd1c8dc |
| project/decisions/D-0184.md | c057e80e458f7fe4fa3184dba52647ca112ce07ea13333809298a8ea86769614 |
| project/reviews/T-2151/baseline/baseline.py | d45133b703adc73401c7ff96502f6f461c0cf1a042be1af042c39dc82d4e59db |
| project/reviews/T-2151/baseline/added-T-2202/added.py | 572560a82278c77ee4d8988ed9f24bbbfd78a9b58e3f6bb83a96af42ad6b206e |
| project-tracker/packages/core/src/docshape.ts | 45d360bf3a92faf191fb9a5219d36646d002e4b616061f4b72f0031b93d02a1f |
| tools/module-graph.py | 1a9f4b6fe9253b63829d967fb081cd9a85f6dc88fabf599a21bd91fb10dd3dc8 |

**The T-2250 scripts copied in step 0** (first 16 digits of each hash): runc.sh 13f9443a12e158c1, fp.sh 1f855f3816b86b68, quiet.sh d7e75af5e36ac799, mancheck.sh 10f94e5fa77239a2, power.sh ea88ec7dd0e7db65, drives.sh ade56032e2036299, game.sh ce2849612ab587e0, longrun.sh 3b3931f3151e6035, mutant.py 12dc6136d01caf28, compare-drives.py 987e1b72c44d3756, longrun-compare.py af7e09d874cae9b3, testsum.py 0dcda91cd9e61bd8, pagesize.ts 87287ac678d25899.

**Task statuses:** T-2321 todo, T-2107 in progress, T-2306 todo, T-2308 todo. T-2311 is todo, with parent T-2308.

## 1. Is it still needed

**Yes.** Nothing has delivered any part of it.
- The loop at `traffic.rs:1621-1635` brakes for every link ahead whose desired speed is below the car's speed, whether or not that speed changed.
- A cut piece is a clone of its lane, its limit included (`transform.rs:46-120`).

**The filed scene, worked out:**
- The car's free acceleration is 1.8 × (1 − (11/10)⁴) = −0.83538 m/s².
- The cut 4 m ahead asks for (121 − 100)/8 = 2.625 m/s². That is above 0.3 × 2 = 0.6, so the car brakes at −2.625.

**Box 1's "admit on the same tick" and box 2's admission halves** need T-2107's lane changes. This plan builds and proves the planner halves and box 3. Boxes 1 and 2 stay unticked (section 12).

## 2. The change

**The rule.** The planner brakes for a link ahead only where that link's desired speed differs from the link before it on the route. The first comparison is with the car's own link (`v0`, `traffic.rs:1608`).

**Why equal speeds compare equal bit for bit.**
- On a lane, the desired speed is `limit[id] × speed_factor` (`traffic.rs:1601`), and every cut piece is a clone of its lane.
- On a path, it is `min(limit[from] × factor, curve)` (`:1602-1606`).
- A straight path has an infinite curve speed (`traffic_map.rs:351-355`), so its desired speed equals that of the lane before it.

**Where today's answer changes.**
- Take two events in a row with the same target speed. The later event's demand is never larger, since correctly rounded division keeps the order.
- So the new rule differs from the old in two cases only:
  - **(a)** a car faster than its own link's desired speed, with a boundary of equal desired speed within 150 m whose demand passes the threshold and wins;
  - **(b)** a front exactly at its link's end. The step keeps that front on its link (`traffic.rs:354`, strict `>`). The loop skips the next link at distance 0 (`:1628`), and an equal link after it no longer fires. This covers a car below its own desired speed too.

**What it keeps.**
- Real lower limits and curves are braked for at the same distance and with the same demand as today.
- A lower limit that begins exactly at the front is still not anticipated. This is today's rule, named in section 10.

## 3. The route-walk inventory (rule 25), before the fix

This is every walk over links in `traffic.rs`, plus `TrafficMap`'s one walk over lanes. For each, it says what a boundary between equal values does there. I read them in this session; nothing was run. The builder confirms each row, and completes the table, in `class-F0.txt` before the first edit (step 0b).

| walk | lines | what it reads per link | a boundary of equal value |
|---|---|---|---|
| the step's advance | traffic.rs:354-366 | lengths; whether a path was entered | Adds nothing. A front exactly at a piece's end stays on it, which is where case (b) comes from. |
| `next_signal` | :725-737 | the first path's control | Adds nothing: lanes are skipped and no distance is read. |
| `Traffic::check` | :775-784 | each link is valid | Adds nothing. |
| `route` | :901-1042 | lanes to each run's end, then paths | Adds nothing. T-2229's test walks it on cut lanes. |
| `along_route`, `covered` | :1050-1063, :1085-1102 | lengths back from the front | Rounding only, which is T-2306's. |
| `indicator` | :1135-1151 | the first path within `indicator_m` | Rounding only: a lane adds length and nothing else. |
| `Snapshot::of`, registration and `coming` | :1219-1246 | the body's links; paths within look | Rounding only. |
| `approach` (the player's) | :1391-1430 | lanes to the junction ahead | **Possible finding A.** |
| `plan`, speeds ahead | :1621-1635 | desired speed | This task. |
| `plan`, the leader | :1644-1681 | road users within look | Adds nothing: distances are measured to the road users themselves. |
| `plan`, crossings | :1685-1701 | crossing stretches, merged across joins | Adds nothing beyond the 1e-3 m merge. |
| `next_path` | :1746-1764 | the first path within a distance | Rounding only. |
| `room_after`, `free_beyond` | :1774-1815, :1832-1862 | road users and paths after | Rounding only. |
| `room_to_enter` | :1984-2030 | lanes from an entry | **Possible finding B.** |
| `TrafficMap`, `to_exit` | traffic_map.rs:303-332 | junction counts | Adds nothing. |

**Possible finding A, in `approach`.**
- The look check runs only while another lane follows (`:1405-1416`).
- So an uncut last lane longer than look still yields the junction, but a cut beyond look yields none.
- The result reaches `clear_to_enter` (`:1954-1968`) through the player's time of arrival.

**Possible finding B, in `room_to_enter`.**
- The walk reads every road user on each lane it visits. It stops after the first lane that holds one, or once past look (`:1993-2018`).
- On an uncut entry lane longer than look, a road user beyond look therefore lowers the arrival's speed. A cut beyond look hides it.

**How they are handled.**
- Both come from reading only; nothing was run. The builder confirms or refutes each one.
- Neither is fixed here. Possible finding B is already filed as T-2318. For possible finding A the builder says whether T-2319 or T-2310 holds it; if neither does, the session reports it, and filing waits for the owner's word.

## 4. The code, by file

**`driving-simulator/crates/sim-core/src/traffic.rs`.** Only the loop at :1621-1635 changes:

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

- If clippy flags the float comparison, the builder adds `#[allow(clippy::float_cmp)]` on that statement. Its comment says that both values come from one expression.
- Production lines go from 2,031 to about 2,034.

**`driving-simulator/crates/sim-core/src/traffic_tests.rs`:**
- The header gains a paragraph, "Since T-2321: …", of two sentences.
- `mod anticipation` holds the W2 builder, the placement helpers, TA and C1 to C3. That is about 250 lines once the fix is in (FA).
- At FT only, it also holds the record test, its `ROWS` and `hold_to`. These are about 120 lines, deleted at FA.

**Nothing else changes.**
- No `Car` field, no public type or function, no `Traffic::check` signature: the call at `traffic_tests.rs:2325` stays.
- `FORMAT_VERSION` stays 11 and the traffic data stays at version 3. The game, `traffic_frames_data.toml` and `tests/traffic_replay.rs` are untouched.

## 5. The tests

Every scene assertion's message starts "scene:". A failure there means the fixture is wrong, never the build.

### 5.1 The world W2

**District-gen TOML, as in `line_after` (`traffic_tests.rs:4634-4672`):**
- Street "M": kind main, one way east, two lanes, along z = 0, from x = −208.25 to x = 99.75 (the round-2 reviewer's verified dimensions; the generator makes M-to-S turns with them).
- Street "S": kind side, 30 km/h, one lane each way, along x = 0, from z = −100 to 100.
- One junction at (0, 0) with `control = "stop"` and `minor = ["S"]`, so M has priority.
- With these dimensions M's lanes run about 200 m to the junction; the scene asserts the length within 1 m and that the M-to-S turning path exists.

**Limits.** Before `RoadMap::new`, `speed_limit_kmh` is set on each piece as the scene needs. The car's lane is the target and the lane beside it is the source.

**Cuts.**
- Each cut is a line across the road at a distance along the target: `across(map, lane, s)` (:254-262), then `cut_across`.
- Each approach cut must add one piece to each of M's two lanes, so no cut fell to the 0.5 m minimum. The outgoing S cut has its own piece-count assertions.

**The config and the car.**
- The config is `quiet()` (:58).
- The car is `Traffic::place`'s: factor 1, a 1.8, b 2, T 1.5, s0 2 (`traffic.rs:2052-2063`), of kind 0.
- Routes come from `straight_on` (:4679-4692), or from `route_to` (:240-252) for a turn.

**The scene asserts:**
- the plain target run is one piece before any authored limit change; a scene with an authored limit-change cut (TE, C1, C3) asserts its reference geometry separately;
- the two lanes lie beside each other and go the same way;
- the run is 200 m long, within 1 m;
- each piece's limit reads back from `tmap.limit`;
- no junction decision applies: `next_path(map, car, config.gaps.decide_m)` is none (`traffic.rs:1746`; `decide_m` = 40 at `default.toml:66`);
- `decide` returns no room and no amber.

### 5.2 Placement

- **`at_progress(map, route, p)`** gives the step and the s that lie p metres from the route's start.
- **`before_event(map, route, k, d)`** puts the front exactly d metres before the start of `route[k]`, walking back over the pieces.
- **The exactness check.** The scene asserts that `link_length(here) − s`, plus the lengths between, equals d bit for bit. The sum runs in the planner's order (`traffic.rs:1622,1634`).
- Pieces are f32 lengths below 256 m, so these f64 sums are exact. If the assertion fails, the fixture is wrong.

### 5.3 TA, and the record at FT

**TA, `an_unchanged_limit_after_a_cut_is_no_braking_event`, two scenes on W2.**

**Scene 1, T-2321's own:**
- The source is at 45 km/h and the target at 36 km/h throughout. The car is at 11 m/s with its front at 20 m along the target.
- **Versions:**
  - plain;
  - both lanes cut at 24 m;
  - four seeds, `0x2321_0A01..=0x2321_0A04`. Each draws from `Seeded(seed)` (:264-275), in this order and uniformly, one cut in [2, 18] m, one in [21, 37] m and one in [40, 170] m.
- **The plain version** must be within 1e-9 of −0.83538, the hand figure 1.8 × (1 − 1.1⁴).
- **The scene asserts** that the 24 m cut makes a boundary exactly 4 m ahead of the front, and, after every subdivision, both parallel lanes with their limits and neighbours; a fixture failure prints the seed.

**Scene 2, TE:**
- The target is 45 km/h up to 30 m and 25 km/h from there, authored by a cut at 30 m with the second piece set to 25 km/h.
- The front is exactly at the first piece's end: step 0, and s equal to that piece's length. The car is at 11 m/s, below its own 12.5 m/s.
- **Versions:** plain (the authored boundary only), and the same with one more cut at 33 m that keeps 25 km/h.
- **The scene asserts** that the distance to the 25 km/h piece is exactly 0.0. The plain version must be within 1e-9 of +0.720548352.

**TA's assertion, made at FA:**
- In every version, the acceleration's bits equal those of its scene's plain version. There is no tolerance.
- TA collects every mismatch first, then fails once, listing them all.

**At FT, TA carries this marker:** `#[ignore = "T-2321: a cut with one limit brakes the car; exact agreement once the fix or T-2308 lands, whichever first"]`. This is D-0184 (2)'s seeded executable expected failure.

**The record test, `an_unchanged_limit_after_a_cut_brakes_the_car_today`.** It exists at FT only and runs in the ordinary suite.

- **It uses TA's versions.** For each one it prints a line starting `T-2321 outcome`, with these fields:
  - the version, the seed and the drawn offsets;
  - each actual boundary's distance from the front;
  - expected (the plain version's answer), observed, and the old model's answer.

  Every line prints before any assertion.
- **The old model:**
  - It starts from the plain version's acceleration, the free term. The scene asserts that the car's own limit is equal in every version.
  - It then walks the route as the loop does today (`traffic.rs:1621-1635`). It stops past look, and takes each lane piece with t < v at distance d > 0.
  - Each such piece demands (v·v − t·t)/(2.0·d). The model keeps −demand wherever the demand is above share × decel.
  - The scene asserts that no junction path lies within look, so lanes are enough.
- **A row holds:**
  - the task, "T-2321", and the test;
  - the version, with its seed and offsets;
  - the equivalent inputs: "front 20 m along the target, 11 m/s, factor 1, a 1.8, b 2", or, for TE, "front at the 25 km/h piece's start";
  - the query: "the plan for tick 1 (`Run::decide`)";
  - the predicate: "the acceleration equals the uncut network's";
  - expected and observed, and the error, observed − expected, in m/s².

  Values are compared through `{:?}`, exactly.
- **`hold_to(ROWS, differences)` checks in this order:**
  - a listed row that matches no difference fails with "exact agreement is now required: remove the row";
  - an unlisted difference fails, printing the row it needs as `T-2321 row …`;
  - a row that differs from its difference in any field counts as both;
  - then the model must equal the observed answer bit for bit, in every version.
- **Every row is structural and names T-2321.** None survives the fix, and this task adds no numerical row.

**Predicted rows.** The discovery run decides; any other row is analysed before it is written.
- **The cut at 24 m:** observed about −2.625, within 1e-5 of the hand figure, since the cut point rounds to an f32. The error is about −1.78962.
- **Seeds 0A01, 0A03 and 0A04:** observed about −1.30618, −1.37727 and −0.95038. These figures are the reviewer's reconstruction.
- **Seed 0A02: no row.** Its demand, about 0.71950, passes 0.6, but the free term −0.83538 is lower.
- **TE with the 33 m cut:** observed about −12.12912, with an error of about −12.84966.
- No row for either plain version.

### 5.4 The positive controls, which pass at FT and at FA

**Common to all three:**
- Each control is on W2, with no other car, and asserts 5.1's scene.
- Each has a free twin: the same front and speed with the event removed. For C1 and C3, the lane is left uncut at the car's own limit; for C2, the route goes straight on.
- The twin's acceleration is the free term at both FT and FA. The scene asserts it within 1e-9 of the hand figure.

**C1, `a_lower_limit_ahead_is_braked_for_however_the_lane_is_cut`:**
- The target is 36 km/h up to 30 m and 25 km/h from there. The car is at 11 m/s, with its front exactly 10 m before the 25 km/h piece (`before_event`).
- **Versions:** plain; a cut 4 m ahead of the front, keeping 36; a cut 5 m into the 25 km/h piece, keeping 25. The front stays exactly 10 m before the event in each.
- **It asserts:**
  - the acceleration equals −(v·v − t·t)/(2.0·10.0) bit for bit in every version, with t taken from `tmap.limit`;
  - it is within 1e-12 of −3.638734567901234;
  - the demand is above share × decel, and −demand is below the twin's −0.83538. So the event decides the acceleration.
- **The old loop passes too:** the 4 m cut asks for only 2.625.

**C2, `a_curve_ahead_is_braked_for_however_the_lane_is_cut`:**
- The car is on a lane of M that has a turning path into S. The lane is at 36 km/h, and the car is at 11 m/s with its front exactly 50 m before the path's start.
- **The scene asserts:**
  - the M-to-S turning path exists, its turn is not straight, and its centre line has more than two points;
  - `route_to` is extended through the outgoing S lane's plain successors, and the piece the outgoing cut adds is on the route within look-ahead;
  - the outgoing S cut has its own piece-count assertions;
  - `tmap.curve[c]` is finite and below 10 m/s, so it is `v0_of`'s value (`traffic.rs:1602-1606`);
  - 50 m is more than `decide_m` (40 m), so no junction decision applies.
- **Versions:** plain; a cut 20 m before the path; a cut 5 m into the lane after it. The front stays exactly 50 m before the path in each.
- **It asserts:**
  - the acceleration equals −(v·v − c·c)/(2.0·50.0) bit for bit in every version, with c read from `tmap.curve`;
  - the demand is above both share × decel and the twin's free deceleration;
  - the curve cap and the selected acceleration equal the uncut version's.
- The builder records c and the demand. With the data's 6.6 m right-turn radius, c ≈ 3.63 m/s and the demand ≈ 1.08; that is a guess until read.
- **The old loop passes:** the 20 m cut asks for 21/60 = 0.35, below 0.6.

**C3, `braking_that_needs_exactly_the_threshold_is_not_asked_for`:**
- The target is 45 km/h up to 30 m and 36 km/h from there. The car is at 11 m/s, with its front exactly 17.5 m before the 36 km/h piece.
- **The scene asserts** that (v·v − t·t)/(2.0·17.5) equals share × decel bit for bit. Both 21/35 and 0.3 × 2.0 give the double nearest 0.6; both were checked in Python.
- **It asserts** that the acceleration equals the twin's bit for bit, so there is no braking, because `>` is strict (`traffic.rs:1630`). The value is within 1e-9 of +0.720548352.

### 5.5 Mutants, at FA, each run once through `mutant.py`

| mutant | old text → new text | must turn red |
|---|---|---|
| M-anticip | `if target != before && target < car.v && distance > 0.0 {` → `if target < car.v && distance > 0.0 {` | TA |
| M-flat | `accel = accel.min(-needed);` → `let _ = needed;` | C1, C2 |
| M-before | the line `        before = target;` → nothing | TA, through TE's cut version only |
| M-ge | `if needed > config.driver.anticipation_share * car.driver.decel {` → the same with `>=` | C3 |

- Each mutant must exit 101, with exactly its named failures.
- Its restore must be verified: the sum afterwards equals the sum before.

## 6. Drives, long runs, replay and the game

**What runs, at F0 and at FA:**
- the workspace suite and the replay twin;
- all 38 drives, two of which carry traffic: `district-contact` (seed 7) and `district-route-traffic-clean` (seed 1);
- the game's traffic check (B1, with its 540 s limit, recorded as elapsed duration and simulation ticks separately) and its district check;
- the long runs `hours`, `full` and `grid`, in release.

**Comparisons:**
- **Drives, F0 against FA,** with `classify-drives.py`. Each drive is one of three classes:
  - same bytes;
  - hash-only: ticks, path, faults with the finish, and final tick all equal, with only the state hash different;
  - changed.

  Hash-only is expected for all 38, because the build ID enters the state hash (`sim-core/build.rs:37-54`). T-2250 saw 38 of 38 hash-only.
- **Historical reports.** F0's reports from `baseline.py compare` and `added.py compare` are the reference. FA's must match them line for line (`samebody.sh`).
  - They already show T-2250's two traffic differences, which are not T-2321's: `district-contact` (path and faults) and `district-route-traffic-clean` (path and finish digest, 17185 → 17080 ticks; `T-2250/build/drives-added-compare-F2-19ec28163d2ab015.txt:4-15`).
  - F0's reports are also set beside that T-2250 report. This is recorded, but it is not a bar.
- **Long runs,** seed by seed, with `longrun-compare.py`.
- **The game:** B1's elapsed duration and its simulation ticks (simulated duration from tick differences at 60 Hz), and DISTRICT OK, at F0 and FA. Equal elapsed times are not evidence of equal simulation. The game's inputs are compared before and after each check.
- **Expected:** no path, fault, finish or long-run line changes, because cases (a) and (b) are rare in driving. That is a guess, not a measurement.

**A changed drive or long-run seed is explained before anything else.**
- **The probe** is temporary code in `Traffic::step`, applied and removed through `mutant.py`.
  - It plans each vehicle twice, once with the old condition, the comparison local to that diagnostic call, with no mutable global state.
  - Where the answers differ it records the scenario or seed, the tick, the identity, the winning link pair, the target and the distance where the demand is selected, and both accelerations.
  - It tells the first unequal planner answer from the first unequal applied acceleration or state after clamping.
  - Its output goes to its own file under `B`, never into the drive CSV.
- **Applying and removing it.** A long run is run with the probe in place. A drive is built with the probe, the source restored and verified, then `target/debug/sim-headless` runs that scenario; the drive is then rebuilt without the probe and captured again, and that capture must equal FA's.
- **`stage-A-diff.txt`** records, for each change, the probe's fields and the boundary: a link pair with equal desired speed, or a front exactly at a link's end.
- **No table is re-recorded by this task.** The session decides after reading the explanation.

**If the tree moves.** If FA's manifest differs from F0's in any file other than `traffic.rs` and `traffic_tests.rs`, the build stops and reports. The session retakes F0 at a quiet point and every before runs again; F0's original evidence is kept beside the new one, and every later comparison points at the new F0. There is no paired run on FA's tree with a mutant applied.

## 7. The scripts

All scripts live in `S`. They are copied from T-2250's folder, and `T-2250` is replaced by `T-2321` in every path.

**Plan 4, what every step script guarantees** (this replaces plan 3's failure-handling paragraph where they differ):
- `set -euo pipefail`; cargo only through `expect.py --out FILE [expectations] -- cargo …`, which deletes FILE, runs, appends `exit=`, and validates (exit, passed, ignored, exact failure names, contains, tree before and after). 101 is accepted only with the named failures.
- grep, diff and any wrapper with an expected nonzero status: `st=0; cmd || st=$?`, then a check of the exact permitted value; any other status, an execution error included, stops the step.
- One owner per result: `expect.py` validates and returns 0 only when every expectation holds (an expected 101 included), recording the raw status in its file; `mutant.py` returns cargo's raw status after a verified restore, else 2 or 4. A mutant runs as `st=0; mutant.py … || st=$?`; the step requires st = 101, then `expect.py --check FILE --exit 101 --failed <exact set> --passed <N>`, then the restore check (the file's sum equals FA's), before the next mutant.
- `mutant.py`: checks the FA source immediately before replacement and the mutant's contents before restoring; restores in `finally`; exits 2 or 4 when the restore is not verified; the step checks each mutant's outer status before the next.
- `longrun.sh`: both manifest checks propagate their failure; cargo's result is kept.
- `drives.sh`, `game.sh`: the selected fingerprint is checked before and after each run; a moved fingerprint fails the run.
- Every step clears its own output names before it starts.
- Step 0 saves the original `traffic.rs` and `traffic_tests.rs` and their hashes to `$B/orig/`, and writes `complete.py`; step 4 ends by running `complete.py`, which must exit 0 (point 6 of plan 4's changes).

**Failure handling, for every step script.** Each runs with `set -euo pipefail`. A command whose failure is expected runs only through `expect.py`, which accepts exit 101 only for the named negative tests and their exact failure names. Each step deletes its own output names before it runs, so a refused start leaves nothing a later step could read. A mutant whose restore is not verified (exit 2 or 4) stops the sequence before the next mutant. Both manifest checks propagate their failure. The source fingerprint is checked before and after every cargo, drive and game run, and a moved fingerprint fails the step. A closing `complete.py` checks the evidence is complete: the eight TA/TE outcomes, the discovery run's rows, each mutant's failure set and passing count, every long-run seed, the 38 drive captures, and the game's inputs and `rustc -vV` equal across the before-and-after pair (or the change recorded).

**Unchanged:** `quiet.sh`, `fp.sh`, `power.sh`, `testsum.py` and `pagesize.ts`.

**Changed:**
- **`mancheck.sh`:** paths only. **`longrun.sh`:** its `B` becomes absolute; both of its manifest checks propagate their failure, and cargo's result is kept.
- **`runc.sh`:** also writes `# tree after <fp>`, and exits with cargo's code.
- **`drives.sh`:** `B` becomes absolute. It exits 1 if the capture fails or the pack differs. It still writes both historical reports, whose exit codes are not the bar.
- **`game.sh`:** `inputs()` adds `-o -name '*.toml'`. It exits nonzero unless all four hold:
  - `run.sh` exited 0;
  - the success line (TRAFFIC OK or DISTRICT OK) is present;
  - the district pack is unchanged;
  - the game's inputs are unchanged.
- **`mutant.py`:**
  - Before restoring, it checks that the file's sum is still the mutant's. If not, it stops without restoring and exits 4.
  - It restores in `finally`, which covers a refused start and an interruption too.
  - It exits with cargo's code when the restore is verified, and with 2 otherwise.
- **`longrun-compare.py`:** exits 0 when every seed agrees, 1 when a seed's summary differs, and 2 when a run failed or a seed is missing.
- **`compare-drives.py` becomes `classify-drives.py`:**
  - It prints the three classes and their counts.
  - It exits 0 only when the drive sets match and no drive is changed.

**New:**
- **`expect.py`** takes `<output> --exit N [--passed N | --min-passed N] [--ignored N] [--failed a,b | --failed ''] [--contains TEXT] [--tree FP] [--like <F0 output> --plus-passed N]`.
  - It reads `exit=`, the `test result:` lines summed across binaries, the names under `failures:`, and the trees before and after.
  - Any line starting "scene:" fails it.
  - It exits 0 only if every expectation holds.
- **`samebody.sh A B`** compares two reports, ignoring lines that start with `#` or `warning:`. It exits 0 when they are equal.

**Checks on the copies:** `grep -n T-2250 $S/*` must print nothing. The diff of each copied script against T-2250's original is kept.

## 8. Performance, authorization, boundaries, size

- **Performance:** one f64 comparison per link the loop already walks, within the 150 m look-ahead. There is no new walk and no allocation.
- **Authorization:** no new input, message, field, data value or public function.
- **Boundaries:**
  - Only `plan` in `traffic.rs` changes. No module's contract changes.
  - `traffic_map` and `traffic_data` are untouched, and the upward-edge test is unaffected.
- **Size: m, as filed.** That is about 4 lines of code, about 250 lasting lines of tests, three pages and the runs.
- **The size table** in `project/module-sizes.yaml` still says 2,006 lines for `traffic.rs`. This task does not refresh it, since the table is dated as a whole.

## 9. The pages and their budgets

Sizes were measured with the tracker's `pageSize`, through `pagesize.ts` inside `nix develop`, at 03:05Z and again at 03:16Z. The budget is 20,000 characters.

**`sim-traffic/README.md`, now 19,828.** The whole cut paragraph at :170-172 becomes the text below. It adds about 115 characters, to about 19,943. Its sentences are 13, 27 and 23 words long.

> A driver brakes for a lower speed ahead only where the desired speed changes from one link to the next, so a cut between pieces with one limit adds no braking target. Other structural differences from cuts remain (T-2318, T-2319), and the rounding of piece lengths is tracked with the rest of [rule 13](../system-model.md#the-road-network)'s gaps under T-2306.

**`sim-traffic/driving.md`, now 6,420.** After "…passes 0.3 times its comfortable deceleration." (:37-38) comes the sentence below. It is 22 words, and brings the page to about 6,532.

> Only a change from one link to the next counts, so a cut between two pieces with one limit asks for no braking.

**`sim-traffic/checks.md`, now 15,665.** Four rows join "The walking tests", bringing it to about 16,800. "Run by hand" gains nothing, since no ignored test remains.

| Test | What it walks |
|---|---|
| `an_unchanged_limit_after_a_cut_is_no_braking_event` | Rule 13 of [the system model](../system-model.md#the-road-network): two parallel 200 m lanes at 45 and 36 km/h, and a driver at 11 m/s with its front 20 m along the slower one. Cut at 24 m, or at three seeded places behind and ahead of the front on four seeds, its acceleration is bit for bit the uncut one's. So is that of a front exactly where a 25 km/h piece begins, with that piece cut 3 m on. |
| `a_lower_limit_ahead_is_braked_for_however_the_lane_is_cut` | A 25 km/h piece lies exactly 10 m ahead of a driver at 11 m/s on a 36 km/h lane. The braking it needs decides the acceleration, bit for bit the same with a cut before it and after it. |
| `a_curve_ahead_is_braked_for_however_the_lane_is_cut` | A turn 50 m ahead, farther than its junction is judged from: its curve speed decides the acceleration, bit for bit the same with the lane before it and the lane after it cut. |
| `braking_that_needs_exactly_the_threshold_is_not_asked_for` | A lower limit 17.5 m ahead that needs exactly 0.3 times the comfortable braking: the driver does not brake, since only more than that share counts. |

**`system-model.md` is not edited.**
- It stands at 19,930, which leaves 70 characters, and another lane is editing it.
- Rule 13's "Not kept yet" stays, with its link to the road network's known gaps (T-2179).
- The README carries the statement, and keeps its link to rule 13.

**If any page passes 20,000** after its edit (others may edit it meanwhile), the builder stops and reports.

**After each page,** the docs lint runs. After the last page, `pagesize.ts` runs over all four pages.

## 10. Limits, risks, and what is not in it

**Limit, kept and named:**
- A lower limit that begins exactly at a driver's front is not braked for in advance (`traffic.rs:1628`). This is today's rule.
- Plan 1 proposed a task for it, unfiled; filing waits for the owner's word.

**Risks:**
- **The tree moves.** A move beyond the two files invalidates the pair; the build restarts from the saved originals (section 6).
- **Driving may change in cases (a) and (b).** Each change is probed and explained first.
- **The generator may not make the pieces or the turn the scene asserts.** The builder then fixes the fixture, never a check, and reports.
- **A row outside the predictions** is analysed before it is written.

**Not in it:**
- lane changes and their admission (the halves of boxes 1 and 2);
- T-2306's numerical cases, including plan 1's TD and TB;
- the structural defects T-2313 to T-2320;
- fixes for possible findings A and B;
- a system-model edit;
- a refresh of the module table;
- the windowed game checks.

## 11. The runs, in order

**Plan 4: the shell lines below show the order and the expectations; they are not to be copied literally.** Every cargo line becomes `python3 -B $S/expect.py --out <file> <the expectations shown> -- cargo …`; every expected nonzero status of grep or diff is checked by value; the rules of section 7 govern.


**Conventions.**
- Every command runs from the repository's root.
- Each step's commands go into a script file run with `bash`, since the tool shell is zsh. Each script starts with:

```
R=/Users/visortelle/vcs/visortelle/awsmdb; H=$R/.git/claude-handover-2026-12-06/sim-extra/T-2321; S=$H/scripts; B=$H/build
cd $R
```

- Every cargo run goes through `runc.sh`, which checks `quiet.sh` first. `expect.py` validates every run.
- A code change after a step's runs means running that step and every later step again.

**A0. The session, before the first edit.**

```
project-tracker/bin/plan-review T-2321 --plan .git/claude-handover-2026-12-06/sim-extra/T-2321/plan-5.md
# the answer (project/reviews/T-2321/plan-5.answer.json) must say build; then:
project-tracker/track log T-2321 --kind progress --as claude --file <verdict note>     # before the first edit
project-tracker/track start T-2321 --as claude
project-tracker/track set T-2321 links.code=driving-simulator/crates/sim-core/src/traffic.rs links.tests=driving-simulator/crates/sim-core/src/traffic_tests.rs
```

**Step 0. The builder sets up, with no cargo.**

```
mkdir -p $S $B
cp $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/{quiet.sh,fp.sh,power.sh,runc.sh,mancheck.sh,drives.sh,game.sh,longrun.sh,mutant.py,compare-drives.py,longrun-compare.py,testsum.py,pagesize.ts} $S/
sed -i '' 's#sim-extra/T-2250/#sim-extra/T-2321/#g' $S/*.sh $S/*.py
# the edits of section 7; expect.py and samebody.sh written; compare-drives.py renamed to classify-drives.py; then:
grep -n 'T-2250' $S/* > $B/scripts-grep.txt; echo "grep_exit=$?" >> $B/scripts-grep.txt          # must be 1
for f in runc.sh mancheck.sh drives.sh game.sh longrun.sh mutant.py longrun-compare.py; do diff $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/$f $S/$f; done > $B/scripts-diff.txt
diff $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/scripts/compare-drives.py $S/classify-drives.py >> $B/scripts-diff.txt
bash $S/fp.sh > $B/fp-1.txt; date -u +%FT%TZ > $B/fp-1.time
# ten minutes later, with no edit by this task:
bash $S/fp.sh > $B/fp-2.txt; date -u +%FT%TZ > $B/fp-2.time
cmp $B/fp-1.txt $B/fp-2.txt                     # exit 0; otherwise wait and take both again
cp $B/fp-2.txt $B/F0.fp; fp=$(cat $B/F0.fp)
bash $S/fp.sh $B/manifest-F0-$fp.txt
cp -p driving-simulator/local/worlds/district.network $B/district.network-before; shasum -a 256 $B/district.network-before > $B/district.network-before.sha256
bash $S/power.sh $B/power-step0.txt
```

The builder also writes `step0.txt`, holding:
- the statuses of T-2321 and T-2107;
- the hashes of the five files this task edits (two Rust, three pages), and F0;
- the game's inputs, and the machine.

**Step 0b. The inventory, by reading, before any edit.** Section 3's table is confirmed and completed in `$B/class-F0.txt`, with possible findings A and B each confirmed or refuted.

**Step 1. The befores, on F0.**

```
fp=$(cat $B/F0.fp)
bash $S/runc.sh $B/suite-F0-$fp.txt test --manifest-path driving-simulator/Cargo.toml --workspace --no-fail-fast
python3 -B $S/expect.py $B/suite-F0-$fp.txt --exit 0 --tree $fp > $B/suite-F0-$fp.check   # a failure at F0 is listed and judged before going on
bash $S/runc.sh $B/replay-F0-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --test traffic_replay -- --ignored
python3 -B $S/expect.py $B/replay-F0-$fp.txt --exit 0 --min-passed 1 --failed '' --tree $fp
bash $S/drives.sh F0                                                                       # exit 0
bash $S/game.sh F0 traffic                                                                 # exit 0
bash $S/game.sh F0 district                                                                # exit 0
for r in hours full grid; do bash $S/longrun.sh $r F0 $B/manifest-F0-$fp.txt; python3 -B $S/expect.py $B/$r-F0-$fp.txt --exit 0 --passed 1 --tree $fp; done
bash $S/samebody.sh $R/.git/claude-handover-2026-12-06/sim-extra/T-2250/build/drives-added-compare-F2-19ec28163d2ab015.txt $B/drives-added-compare-F0-$fp.txt > $B/hist-T2250-F0.txt; echo "exit=$?" >> $B/hist-T2250-F0.txt   # recorded, not a bar
```

**Step 2. FT: the tests, with `traffic.rs` unchanged.** The builder adds `mod anticipation` with `ROWS` empty.

```
fp=$(bash $S/fp.sh)
bash $S/runc.sh $B/discover-FT-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation::an_unchanged_limit_after_a_cut_brakes_the_car_today -- --exact --nocapture
python3 -B $S/expect.py $B/discover-FT-$fp.txt --exit 101 --failed traffic::tests::anticipation::an_unchanged_limit_after_a_cut_brakes_the_car_today --contains 'T-2321 row ' --tree $fp
grep '^T-2321 row ' $B/discover-FT-$fp.txt > $B/rows-FT.txt
```

- `rows-FT.txt` is checked against 5.3's prediction. Each row literal is then pasted into `ROWS`.
- That this run failed on unlisted differences is D-0184's "every unlisted difference fails", shown on real data.

```
fp=$(bash $S/fp.sh)
bash $S/runc.sh $B/red-FT-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation -- --include-ignored --nocapture
python3 -B $S/expect.py $B/red-FT-$fp.txt --exit 101 --passed 4 --failed traffic::tests::anticipation::an_unchanged_limit_after_a_cut_is_no_braking_event --tree $fp
bash $S/runc.sh $B/ordinary-FT-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation
python3 -B $S/expect.py $B/ordinary-FT-$fp.txt --exit 0 --passed 4 --ignored 1 --failed '' --tree $fp
grep '^T-2321 outcome' $B/red-FT-$fp.txt > $B/outcomes-FT.txt
shasum -a 256 driving-simulator/crates/sim-core/src/traffic.rs > $B/traffic-rs-FT.sha256    # must still be efb62af4…
cp driving-simulator/crates/sim-core/src/traffic_tests.rs $B/traffic_tests-FT.rs
```

**Step 3. FA: the fix.** The builder edits the loop as in section 4.

```
fp=$(bash $S/fp.sh)
bash $S/runc.sh $B/record-switch-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation::an_unchanged_limit_after_a_cut_brakes_the_car_today -- --exact --nocapture
python3 -B $S/expect.py $B/record-switch-FA-$fp.txt --exit 101 --failed traffic::tests::anticipation::an_unchanged_limit_after_a_cut_brakes_the_car_today --contains 'exact agreement is now required' --tree $fp
grep '^T-2321 outcome' $B/record-switch-FA-$fp.txt > $B/outcomes-FA.txt
diff $B/outcomes-FT.txt $B/outcomes-FA.txt > $B/before-after-T-2321.txt; echo "diff_exit=$?" >> $B/before-after-T-2321.txt
```

- The before-and-after diff must show only the listed versions changing, each to its expected value.
- The builder then deletes the record test, `ROWS` and `hold_to`, and removes TA's ignore marker. Then:

```
fp=$(bash $S/fp.sh); bash $S/fp.sh $B/manifest-FA-$fp.txt; echo $fp > $B/FA.fp
bash $S/runc.sh $B/green-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation
python3 -B $S/expect.py $B/green-FA-$fp.txt --exit 0 --passed 4 --ignored 0 --failed '' --tree $fp
for m in anticip flat before ge; do
  python3 -B $S/mutant.py driving-simulator/crates/sim-core/src/traffic.rs $S/m-$m-old.txt $S/m-$m-new.txt $B/mutant-$m-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib traffic::tests::anticipation
  echo "mutant_exit=$?" >> $B/mutant-$m-FA-$fp.txt                                  # must be 101
done
python3 -B $S/expect.py $B/mutant-anticip-FA-$fp.txt --exit 101 --failed traffic::tests::anticipation::an_unchanged_limit_after_a_cut_is_no_braking_event
python3 -B $S/expect.py $B/mutant-flat-FA-$fp.txt --exit 101 --failed traffic::tests::anticipation::a_lower_limit_ahead_is_braked_for_however_the_lane_is_cut,traffic::tests::anticipation::a_curve_ahead_is_braked_for_however_the_lane_is_cut
python3 -B $S/expect.py $B/mutant-before-FA-$fp.txt --exit 101 --failed traffic::tests::anticipation::an_unchanged_limit_after_a_cut_is_no_braking_event
python3 -B $S/expect.py $B/mutant-ge-FA-$fp.txt --exit 101 --failed traffic::tests::anticipation::braking_that_needs_exactly_the_threshold_is_not_asked_for
bash $S/mancheck.sh $B/manifest-FA-$fp.txt after-mutants                              # same
bash $S/runc.sh $B/fmt-FA-$fp.txt fmt --manifest-path driving-simulator/Cargo.toml --all -- --check
python3 -B $S/expect.py $B/fmt-FA-$fp.txt --exit 0
bash $S/runc.sh $B/clippy-FA-$fp.txt clippy --manifest-path driving-simulator/Cargo.toml --workspace --all-targets -- -D warnings
python3 -B $S/expect.py $B/clippy-FA-$fp.txt --exit 0
diff $B/manifest-F0-$(cat $B/F0.fp).txt $B/manifest-FA-$fp.txt > $B/manifest-diff-F0-FA.txt; st=$?; [ $st -le 1 ]   # only traffic.rs and traffic_tests.rs may differ; checked before the suite comparison; otherwise the pair is invalid (section 6)
bash $S/runc.sh $B/suite-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml --workspace --no-fail-fast
python3 -B $S/expect.py $B/suite-FA-$fp.txt --exit 0 --like $B/suite-F0-$(cat $B/F0.fp).txt --plus-passed 4 --tree $fp
python3 -B -c "import importlib.util as u; s=u.spec_from_file_location('mg','tools/module-graph.py'); m=u.module_from_spec(s); s.loader.exec_module(m); print(m.count(open('driving-simulator/crates/sim-core/src/traffic.rs').read()))" > $B/size-FA-$fp.txt
```

The `m-<name>-old.txt` and `m-<name>-new.txt` files hold 5.5's exact lines.

**Step 4. The afters, on FA.**

```
F0=$(cat $B/F0.fp); fp=$(cat $B/FA.fp)
bash $S/drives.sh FA                                                                       # exit 0
python3 -B $S/classify-drives.py $B/drives-F0-$F0 $B/drives-FA-$fp > $B/drives-classes-F0-FA.txt; echo "exit=$?" >> $B/drives-classes-F0-FA.txt   # 0
bash $S/samebody.sh $B/drives-baseline-compare-F0-$F0.txt $B/drives-baseline-compare-FA-$fp.txt   # exit 0
bash $S/samebody.sh $B/drives-added-compare-F0-$F0.txt $B/drives-added-compare-FA-$fp.txt         # exit 0
for r in hours full grid; do
  bash $S/longrun.sh $r FA $B/manifest-FA-$fp.txt; python3 -B $S/expect.py $B/$r-FA-$fp.txt --exit 0 --passed 1 --tree $fp
  python3 -B $S/longrun-compare.py $B/$r-F0-$F0.txt $B/$r-FA-$fp.txt > $B/$r-compare-F0-FA.txt; echo "exit=$?" >> $B/$r-compare-F0-FA.txt   # 0; a 1 is probed and explained
done
bash $S/runc.sh $B/replay-FA-$fp.txt test --manifest-path driving-simulator/Cargo.toml -p sim-core --test traffic_replay -- --ignored
python3 -B $S/expect.py $B/replay-FA-$fp.txt --exit 0 --min-passed 1 --failed '' --tree $fp
bash $S/game.sh FA traffic                                                                 # exit 0; B1 beside F0's
bash $S/game.sh FA district                                                                # exit 0
```

Then the builder writes `stage-A-diff.txt`: either "none", with the class counts, or each change explained through the probe (section 6).

**Step 5. The pages.** These commands run in `project-tracker/`.

```
nix develop --command node --import tsx $S/pagesize.ts ../docs/driving-simulator/sim-traffic/README.md ../docs/driving-simulator/sim-traffic/driving.md ../docs/driving-simulator/sim-traffic/checks.md ../docs/driving-simulator/system-model.md > $B/page-sizes-before.txt
# after each page's edit:
nix develop --command node --import tsx scripts/docs-lint.ts > $B/docs-lint-<n>-<page>.txt 2>&1; echo "exit=$?" >> $B/docs-lint-<n>-<page>.txt
# after the last:
nix develop --command node --import tsx $S/pagesize.ts ../docs/driving-simulator/sim-traffic/README.md ../docs/driving-simulator/sim-traffic/driving.md ../docs/driving-simulator/sim-traffic/checks.md ../docs/driving-simulator/system-model.md > $B/page-sizes-after.txt
```

**Step 6. The session.**

```
bash $S/quiet.sh
project-tracker/track docs touch T-2321 tech docs/driving-simulator/sim-traffic/README.md
project-tracker/track docs touch T-2321 tech docs/driving-simulator/sim-traffic/driving.md
project-tracker/track docs touch T-2321 tech docs/driving-simulator/sim-traffic/checks.md
project-tracker/track tick T-2321 3
project-tracker/track log T-2321 --kind done --as claude --file <handoff>
project-tracker/track set T-2321 status=review
nix develop --command node --import tsx $S/pagesize.ts docs/driving-simulator/sim-traffic/README.md docs/driving-simulator/sim-traffic/driving.md docs/driving-simulator/sim-traffic/checks.md > $B/page-sizes-after-track.txt   # after the tracker's writes
project-tracker/track check > $B/track-check.txt 2>&1; echo "exit=$?" >> $B/track-check.txt   # last; no verify, build or push gate in this session
```

- The session confirms that no page still says a cut changes nothing without qualification.
- `review.external` stays open until the Claude cross-review the owner asks for.
- Nothing is written to T-2107 or T-2306.

## 12. The handoff (a draft; the session fills in the brackets)

**What.**
- **The change.** A driver now brakes for a lower desired speed ahead only where the speed changes from one link of its route to the next (`traffic.rs`, `plan`, about four lines).
  - A cut between pieces with one limit is no longer a braking event.
  - Real lower limits and curves are braked for as before.
- **The tests:**
  - TA: the filed scene, the 24 m cut, four seeds, and a front exactly at a limit's start;
  - C1, a lower limit placed exactly; C2, a turn beyond the junction's decision distance; C3, the exact threshold.
- **The pages:** the README's cut paragraph, one sentence in the driver model, and four rows in the checks.

**How verified.**
- **D-0184 (2):**
  - The discovery run failed on unlisted differences ⟨list⟩.
  - Pinned at FT ⟨fp⟩, TA's ignored twin failed exactly where the T-2321 rows said: ⟨rows, with seed, inputs, the tick-1 query, predicate, expected, observed and error in m/s²⟩.
  - The old model matched every version bit for bit.
- **The switch at FA ⟨fp⟩:**
  - The record test failed with "exact agreement is now required" and was removed.
  - TA now passes in the ordinary suite, with exact equality.
  - The before and after are in `before-after-T-2321.txt`.
- **Controls:** C1 to C3 passed at FT and at FA.
- **Mutants:** M-anticip, M-flat, M-before and M-ge each turned exactly their named tests red. Each restore was verified.
- **Checks:** fmt, clippy, and the suite ⟨counts, F0 plus 4⟩.
- **Runs:**
  - drives ⟨38 hash-only, or explained⟩, with the historical reports the same as F0's;
  - long runs and the large grid ⟨seed by seed⟩, the replay twin, and the game ⟨B1, DISTRICT OK⟩.
- **Inventory:** ⟨class-F0.txt; findings A and B confirmed or refuted⟩.
- **Size:** `traffic.rs` has ⟨n⟩ production lines.

**Skipped, and why.**
- **Boxes 1 and 2 stay open.** Their admission halves need T-2107's lane changes, whose design D-0188 settled on 2026-12-13 (fixed lane-change places on continuous lanes). Before T-2107 is accepted, its admission test must hold, unconditionally, with the diagonal threshold and both sides:
  - admission on the same tick;
  - each driver's safe gap;
  - no overtaking;
  - no overlap.
- **Box 3 is ticked.**
- **Not done:**
  - the windowed game checks;
  - the module table;
  - the system-model edit, for lack of room; the README carries the statement;
  - the exact-end anticipation, named as a limit and not filed;
  - findings A and B, reported and not fixed.
- **External review:** a Claude model reviews the build when the owner asks.
