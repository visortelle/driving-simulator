# T-2261 plan 1

## 1. Still needed

[T-2261](http://127.0.0.1:4400/t/T-2261) remains necessary. Both acceptance items are open (`P/tasks/T-2261.md:57–68`, `P/work/T-2261.md:5–9`).

The simulation already knows the answer. The welcome carries only the preset's name and version. The fault list chooses its explanation by fault kind alone. The reversing explanation consequently tells every driver to check the centre mirror (`C/src/lib.rs:582–589`, `W/src/lib.rs:232–249`, `X/fault_list.gd:100–120`, `G/data/text/texts.csv:51–56`).

Build on the approved, uncommitted work.

| Task | Existing contract to preserve |
|---|---|
| [T-2259](http://127.0.0.1:4400/t/T-2259) | Class, fitted mirrors, drawing compatibility and welcome accessors. `P/work/T-2259.md:17–25` |
| [T-2205](http://127.0.0.1:4400/t/T-2205) | Engine-off game starts, protocol 15 and four additional recorded drives. `P/work/T-2205.md:29–37` |
| [T-2222](http://127.0.0.1:4400/t/T-2222) | Preset 7, snapshot 14, whole-table selection, filtering and `Sim::observation_groups`. `P/work/T-2222.md:20–28` |
| [T-2277](http://127.0.0.1:4400/t/T-2277) and [T-2279](http://127.0.0.1:4400/t/T-2279) | Localized rows, replay hints and recorded contact speeds. `P/work/T-2277.md:14–25`, `P/work/T-2279.md:14–22` |

The binding passages are [SPEC-sim-vehicles](http://127.0.0.1:4400/specs/SPEC-sim-vehicles) at `P/specs/SPEC-sim-vehicles.md:802–855,889–935,995–1012,1111–1113,1156–1173,1199–1205` and [Required looks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md) at `D/sim-rules/faults.md:43–81`.

**Registry discrepancy.** `links.spec` is empty at `P/tasks/T-2261.md:19–21`. At build time link `SPEC-sim-vehicles#what-the-game-is-sent` and `SPEC-sim-vehicles#rules-by-class`. The spec already assigns this work explicitly. Leave AC15 and AC9 alone. This task supplies a prerequisite for [T-2210](http://127.0.0.1:4400/t/T-2210).

Under [D-0160](http://127.0.0.1:4400/decisions#D-0160) this is KEY work. Submit this plan to a separate Codex run with `project-tracker/bin/plan-review T-2261 --plan <file>`. Resolve a `revise` verdict and record `build` before editing. Claude reviews the implementation afterwards under the owner's delegation.

**Path abbreviations.** `P` = `project`, `T` = `project-tracker`, `G` = `driving-simulator`, `X` = `G/game`, `D` = `docs/driving-simulator`. `C`, `W`, `S`, `B` are respectively `G/crates/sim-core`, `sim-protocol`, `sim-server`, `godot-bridge`. `A` = `P/reviews/T-2151/baseline`. Lines and hashes refer to the checkout read for this plan.

## 2. Design

Keep rules 1–8, 11–12, 17 and 25 of the [system model](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/system-model.md), particularly `D/system-model.md:81–88,112–136,219–223,274–278`, and the [bridge contract](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) at `D/modules.md:189–223`.

### 2.1 One answer from the simulation

Use the existing public `Sim::observation_groups(Manoeuvre) -> Vec<Vec<Look>>` directly. The six manoeuvres have stable names and order at `C/src/rules.rs:190–221`. Selection and filtering already happen at `C/src/lib.rs:106–175,582–589`. Availability excludes `Ahead`, always includes both shoulders and otherwise requires a fitted mirror (`C/src/vehicle/params.rs:719–729`).

Keep this behaviour unchanged. In particular, an empty outer list means no check is required. An empty inner list is invalid, including after filtering. Preserve the order, multiplicity and nesting of every accepted preset. Do not assume the default table's maximum sizes.

### 2.2 Welcome and server

At `W/src/lib.rs:102–112,192–196,231–249` add `Welcome.observation: Box<ObservationInfo>` beside `rules`. The new plain protocol type has six named `Vec<Vec<sim_protocol::Look>>` fields.

```text
moving_off          reversing
turning_left        turning_right
changing_lane_left  changing_lane_right
```

The box keeps six additional vector headers out of the largest inline `ServerMessage` variant. Measure the enum size change. No sim-core dependency, new look enumeration, preset contents or explanation text in the protocol.

At `S/src/convert.rs:38–46,76–81,344` add a conversion from `&Sim`, calling its accessor for each named manoeuvre and mapping alternatives through `wire_look`. At `S/src/host.rs:114–141` call it once per successful hello.

Leave `VehicleInfo`, `StateUpdate`, `Fault`, events, input and timeline changes free of observation tables (`W/src/lib.rs:287–302,432–463,563–575`, `S/src/host.rs:413–435`).

**Compatibility.** Take the next free protocol version at `W/src/codec.rs:8–20`. Today's value is 15. If both intervening changes each take one version, this task takes 18. Verify the actual predecessor immediately before building. Update the version history, welcome fixture and refusal assertions at `W/src/lib.rs:678–775,1072–1099` and `S/tests/axles.rs:290–331`.

No snapshot, replay, checkpoint, preset or scenario version changes in this task.

The answer remains valid throughout the connection. `Host::same_setup` already compares the full preset, class and ordered mirrors on replay and restore, including a preset with the same ID but different values (`S/src/host.rs:201–245,339–385`). [D-0187](http://127.0.0.1:4400/decisions#D-0187) requires class refusal even when effective checks coincide. Preserve this comparison. An accepted jump needs no replacement observation description.

### 2.3 One bridge accessor

Add a small conversion module `B/src/observation.rs` and register one method beside `rules_id` at `B/src/lib.rs:653–661`.

```rust
#[func]
fn observation_groups(&self) -> VarDictionary
```

Return all six named keys, each containing an array of arrays of integer look codes. Reuse `WIRE_LOOKS` at `B/src/lib.rs:33–49` and the fresh-container convention of `B/src/cab.rs:17–33`.

| Code | Look |
|---:|---|
| 1 | Left shoulder |
| 2 | Left mirror |
| 3 | Centre mirror |
| 4 | Right mirror |
| 5 | Right shoulder |

Zero is `Ahead` and cannot appear in effective groups.

Return `{}` without a running client and welcome. A valid manoeuvre requiring nothing has its key present with `[]`. Every call returns independent containers, including the innermost arrays. Read the stored welcome only, with no simulation request or second stored table.

Cover stop, failed restart and disconnected client. `stop` clears the welcome, `start_with` stops before establishing a replacement, and `lose_server` currently clears the client alone (`B/src/lib.rs:115–131,1131–1152,1288–1292,1312–1368`).

### 2.4 Fault explanations in the player's language

At `X/fault_list.gd:99–128,143–146`, read the groups once when filling the list. Ask `X/texts.gd` to produce the four observation explanations once per fill. Reuse them for repeated rows. Keep the existing path for every other fault, including the separate contact-speed suffix.

At `X/texts.gd:23–51,75–90` add presentation helpers using the existing cell-by-cell language fallback and named substitution. Add the following to `G/data/text/texts.csv:51–62,102,288–292`.

- Five translated action phrases, such as “check the left mirror” and “look over your right shoulder”.
- Translated separators for alternatives and required groups, a wrapper for multiple alternatives, and wording for no required check.
- Moving-off and reversing templates with `{checks}`. Turning and lane-change templates with `{left}` and `{right}`.
- Neutral short names for the turning and lane-change faults, whose current names assume every preset requires a mirror.

Join alternatives with **or**, group their wording explicitly, then join required groups with **and**. A singleton needs no wrapper. Use ordered joins, including for mixed mirror and shoulder groups. Keep words and punctuation in the CSV. Preserve the existing moving-off and reversing short names, elapsed time, points, colours, selection, pins, hints and layout.

The English reversing sentences must convey these exact requirements.

| Setup | Effective groups | Explanation |
|---|---|---|
| Sedan | `[[3],[1,5]]` | Before reversing, check the centre mirror and (look over your left shoulder or look over your right shoulder). |
| Two-mirror van | `[[2,4],[1,5]]` | Before reversing, (check the left mirror or check the right mirror) and (look over your left shoulder or look over your right shoulder). |
| Filtered van | `[[2],[1,5]]` | Before reversing, check the left mirror and (look over your left shoulder or look over your right shoulder). |

**Direction is absent from a fault.** Neither `C/src/judge.rs:24–38` nor `W/src/lib.rs:563–575` records which side a turn or lane change used. `S/src/convert.rs:330–342` exposes no further evidence. Show both conditional instructions in one sentence, for example “Before turning left, check the left mirror, and before turning right, check the right mirror.” Fill each clause from its own server field. Never infer the side or claim to know which individual check was missed.

An absent welcome must never produce guessed advice or exposed template tokens. Use a localized unavailable-details message. Keep the existing epoch refill and language paths at `X/main.gd:334–377,512–542,1028–1052`.

No production changes to `main.gd`, vehicle selection, observation credit, camera, controls or drawing are planned.

## 3. Boundaries

Under [D-0098](http://127.0.0.1:4400/decisions#D-0098) and [D-0185](http://127.0.0.1:4400/decisions#D-0185):

| Module | Responsibility and replacement contract |
|---|---|
| `sim-core` | Existing provider. Owns `SimConfig`, `Manoeuvre`, `Look`, validation, availability, timing and judgement. A replacement must produce the identical ordered groups and refusals. |
| `sim-protocol` | Owns `ObservationInfo`, its versioned welcome field and codec. A replacement must preserve all six distinctions and group boundaries. |
| `sim-server` | Converts the active simulation's answer at hello and protects setup compatibility. No second interpretation of the preset. |
| `godot-bridge` | Converts the installed welcome into independent Godot values through one read-only method. No rule selection, filtering or fault judgement. |
| Game and text data | Own the mapping from fault kinds to display templates, language, grouping and presentation. A replacement must display the supplied requirements without deciding credit. |

**Migration and blast radius.** Rebuild both protocol endpoints and the extension together. Older wire peers are refused. No persisted data migrates. Existing recorded inputs, class checks, compatibility rules, saved state and replay ownership remain unchanged. The simulation build ID excludes these production changes and the integration tests (`C/build.rs:37–66`).

## 4. Performance and security

- For \(g\) groups and \(a\) alternatives, conversion and transmission cost \(O(g+a)\) once per greeting. The bridge allocates \(O(g+a)\) per requested read. Formatting costs \(O(g+a+\text{output characters})\) per fill. No new tick, drawing-frame or per-fault table conversion.
- The shipped tables at `G/data/rules/presets/default.toml:39–70` contain six outer counts, eight inner counts and twelve look values. Predict **26 additional postcard bytes** for both standard examples and 25 for the filtered example. Measure the complete welcome separately from `VehicleInfo`, enum memory and state payloads.
- Custom tables have no general two-group or three-alternative limit (`C/src/rules.rs:324–345`). Exercise longer valid groups and malformed lengths. Avoid quadratic concatenation, unchecked count-driven allocations and silent truncation. Preserve the existing 64 MiB TCP frame limit and loopback-only trust boundary (`S/src/tcp.rs:1–39`).
- Transmit only validated logical look identifiers. No file paths, executable content, personal data or new input authority. Keep setup and restore refusals intact. A caller modifying a returned array cannot change judgement, subsequent reads or recordings.
- The words describe practice requirements. Preserve rule 11's prohibition on claims about passing an exam.

## 5. Verification

### 5.1 Acceptance 1 — server, version and bridge

**Red first.** In `S/tests/axles.rs:19–32,203–242,290–354` greet two hosts with identical vehicle, preset ID, seed and exercise, changing only one selected observation group. Assert their encoded welcomes differ. Today they are identical. Pin refusal of today's actual predecessor hello before bumping the version. In Godot, require the new method and record its absence.

Then establish these named checks.

| Check | Evidence |
|---|---|
| `effective_observation_groups_travel_once_in_the_welcome` | Compare all six direct `Sim` results with an encoded and decoded host greeting. Exactly one welcome per valid hello. Independent expected look mapping. Compare different tables with otherwise identical state payloads. |
| `observation_tables_keep_their_order_and_group_boundaries` | Protocol round trip with distinct values in all six fields, repeated alternatives, mixed groups, more than three alternatives and an empty outer list. Exercise invalid enum tags, truncated and damaged lengths, trailing bytes, old envelope and old inner hello. |
| `observation_help_survives_only_compatible_changes` | Replay, checkpoint, reset, seek and take-over. Successful changes preserve the groups. Same-ID changed rules, class and mirror mismatches preserve the current epoch, state and groups on refusal. Retain the positive different-engine case. |
| `observation_help.tscn` | Compare all six bridge values with direct simulation expectations. Mutate the returned dictionary and nested arrays, reread, restart, fail a start and stop. Check that the ordinary bridge exposes exactly the one new observation method. |

Use the existing replay cases at `S/tests/replay.rs:336–394`, the class and drawing cases at `S/tests/axles.rs:334–451`, and the mixed-group precedent at `S/tests/replay/observations.rs:155–184`.

Add a small test-only `S/examples/observation_help.rs`. In a fresh run folder create the vehicle and preset copies and write expected groups keyed by case and `Manoeuvre::key()` from direct `Sim` calls. Use an independent exhaustive mapping to the five integer look codes. The Godot check reads these expectations and starts the actual bridge on those same files. No mock bridge, production fixture switch or test getter.

Cover the sedan, truck and copies classed as van and tractor unit, a valid whole-table fallback, a six-field distinguishable preset and an impossible group. Add a deterministic seeded walk over valid permutations and group sizes, printing the seed on failure.

### 5.2 Acceptance 2 — actual fault rows and pictures

Add `X/tests/observation_help.gd` and `X/tests/observation_help.tscn`.

Use the sedan (`G/data/vehicles/sedan.toml:33,124–139`) and the complete three-axle fixture (`C/tests/vehicles/three-axle.toml:16–17,126–134,183–191`), changing only the latter's class to van. Retain both side mirrors.

For the decisive filtered case, change only the van's reversing field in a private copy of preset 7, keeping its ID unchanged.

```toml
reversing = [["centre_mirror", "left_mirror"], ["left_shoulder", "right_shoulder"]]
```

The centre mirror is absent. The right mirror is fitted but excluded by the preset. Only the left mirror survives, and either shoulder remains required. This distinguishes the server's answer from guesses based on class, inventory or preset ID.

**Red first.** Drive the ordinary van before introducing the accessor-dependent assertion. Require the exact van sentence. The existing game gives centre-mirror advice. Separately fail the missing text keys and template-place tests.

Use the real child main scene with in-memory settings (`X/main.gd:174–221`) and the private-folder pattern of `X/tests/vehicle_model.gd:351–439,450–455`. Start `free` with the selected vehicle. For the custom preset re-greet the same real bridge with that vehicle and exercise before driving, using its existing `start` method. Keep the production preset path unchanged.

1. Start the engine through `X/main.gd:1096–1113`, brake, select R, wait for the displayed selector, then apply throttle with `Ahead`. Wait for the real red reversing fault after movement confirmation (`C/src/judge.rs:377–403,432–444`). Use bounded condition waits.
2. Open through the player's `fault_list` action with stale explanation text planted first. Verify selected row, recorded fault tick, points, tier, displayed epoch and exact independent expected sentence before any forced refill. Check the three examples above, moving off, asymmetric turn and lane-change wording, and an empty required list.
3. Save a private replay, load it, seek to a state containing the confirmed fault, take over and reopen. Check epoch-driven refills, refused incompatible replay, reset, car-to-van-to-filtered-to-car transitions and absence of stale advice. Follow `X/tests/contact_details.gd:110–157,165–185,216–230`.
4. Exercise a private translation column with different words and reordered named places, plus an empty cell falling back to English. Extend `C/tests/texts.rs:71–125,144–158,217–231` to require all new keys and exact substitution places in every populated language. Reject missing, repeated and unexpected places.
5. Update the two existing move-off expectations that currently read the raw `.why` cell at `X/tests/contact_details.gd:125–127` and `X/tests/screen_sizes.gd:800–817,962–988`. Use independent expected rendered English. Preserve the row and lead-in assertions at `X/tests/row_gone.gd:52–61`.
6. Check actual text bounds, focus, selected row, hint and pin at 960×540 and 1280×720 under both interface choices, following `X/tests/screen_sizes.gd:274–312,461–499`. No layout redesign.

### 5.3 Rust and recorded-drive regressions

**Read-only evidence from this run.** The existing binary passed all **42/42** recorded drives, covering **89,425 ticks**. This includes the requested 38 drives and four engine drives. The prebuilt executable and district pack hashes are in §8. Their provenance does not establish a fresh build baseline.

All 27 original archived drives matched. Two of the four additional archived drives reproduce earlier differences.

| Drive | Observed path / fault SHA-256 prefixes | Final tick |
|---|---|---:|
| `district-contact` | `cc57bd4c944310be` / `d98e2df8d951e356` | 4,335 |
| `district-route-traffic-clean` | `8b14ed35b125dfc5` / `d058c3654a8a18af` | 17,080 |

After the intervening builds settle, record machine, date, compiler, game and library fingerprints, source and fixture hashes, build ID and format versions. Capture all current drives before the first implementation edit and after the final build.

From the repository root in the development shell:

```sh
set -eu
archive=project/reviews/T-2151/baseline
evidence="$(mktemp -d)"
cp "$archive/baseline.py" "$evidence/baseline.py"
mkdir -p driving-simulator/local/worlds

capture_observation_drives() {
  cargo build --locked --manifest-path driving-simulator/Cargo.toml \
    -p sim-server -p district-gen &&
  driving-simulator/target/debug/district-gen \
    driving-simulator/data/worlds/district.toml \
    driving-simulator/local/worlds/district.network &&
  python3 -B "$evidence/baseline.py" capture "$evidence/$1"
}

capture_observation_drives before
python3 -B "$evidence/baseline.py" derive "$evidence/before"
```

After implementation:

```sh
capture_observation_drives after
python3 -B "$evidence/baseline.py" compare "$evidence/after"
diff -ru "$evidence/before" "$evidence/after"
```

Require identical filenames and raw CSV, including selectors, ordered faults, points, finishes, stop signals, final ticks and state hashes (`S/src/bin/sim-headless.rs:109–185`). Investigate any build-ID drift before attributing a difference to this task.

Run both historical comparisons on both captures, recording the known differences and eleven newer drives separately (`A/baseline.py:24–39,47–98`, `A/added-T-2202/added.py:34–50`). Run `derive` only on the scratch copy.

From `G`, before and after:

```sh
cargo test --locked --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p sim-server --test axles state_update_bytes -- --ignored --nocapture
cargo test --locked -p sim-server the_welcome_sends_what_the_vehicle_draws -- --nocapture
```

Compare all six ordinary state payloads and the starter payloads after removing only the decoded protocol prefix. Include intervening cluster jump measurements. Preserve the post-interior `VehicleInfo` pins at `S/src/convert.rs:790–797`. Record complete welcome bytes before and after, including the filtered case.

### 5.4 Headless game regressions

Run the complete [game check inventory](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) at `D/sim-game/checks.md:45–141,212–225` before and after. Today's inventory has 32 invocations including two expected launcher failures. Include checks added by intervening work.

Use the documented frame limits, fresh logs and private folders. Preserve the shared smoke replay. Require exit zero and each positive check's actual success line. Require the two negative picture commands to fail for their documented reasons.

Include drawing at 30 and 120 fps, controls with seed 194180 and a fresh seed, engine start, vehicle model, instruments, replay, row and contact checks. Generate both recordings for each screen walk. Run `regressions` with 40,000 frames and `geometry` with 2,000,000, seed 2327, following `D/sim-game/screen-checks.md:27–66`.

Run the route feature build alone, then restore the ordinary bridge even after failure. Compare the final ordinary trace using the earlier ordinary `--baseline` (`X/tests/route_display_queries.gd:1–8,124–157,476–485`). The preceding handoff recorded 51,541 identical lines.

### 5.5 New check and exact window commands for the session

Run serially from `G` in its development shell. The new scene accepts `--case=headless` or the expected window dimensions. A window case must reject headless operation and a clamped window.

```bash
check_observation_help() (
  set -eu
  unset BRIDGE_FEATURES
  mode=$1
  shift
  mkdir -p local/checks
  run="$(mktemp -d "$PWD/local/checks/observation_help.XXXXXX")"
  echo "$run"
  cargo run --locked -q -p sim-server --example observation_help -- "$run"
  ./run.sh "$@" --log-file "$run/check.log" \
    res://tests/observation_help.tscn --quit-after 60000 -- \
    --run-dir="$run" --case="$mode"
  grep -Fx "OBSERVATION HELP OK $mode" "$run/check.log"
)

check_observation_help headless --headless
check_observation_help 1280x720 --resolution 1280x720
check_observation_help 960x540 --resolution 960x540
```

For each window require exactly `reverse-car.png`, `reverse-van.png` and `reverse-filtered.png` under `pictures/`, plus a verified manifest. Capture the settled paused list after drawing. Reuse the save, reopen, size and manifest checks at `X/main.gd:1429–1484`. Record setup, effective groups, language, epoch, displayed tick, fault tick, selected kind and rendered explanation.

Read the six pictures independently. Verify each mirror alternative, both shoulder alternatives, legible grouping, selected row and unclipped explanation and hint. If the desktop is locked, preserve the successful headless evidence and leave acceptance 2 pending until these commands and inspection succeed.

## 6. Documentation

Current tracker character counts use the parsed body's `pageSize` at `T/packages/core/src/docshape.ts:39,832–849`. The limit is **20,000 characters**. Recount after the intervening builds and at handoff. Replace stale wording on nearly full pages. Preserve generated blocks.

| Page | Characters | SHA-256 prefix | Change |
|---|---:|---|---|
| [Modules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/modules.md) | 16,044 | `e607acab884d413c` | 189–223. Accessor, conversion ownership and replacement contract. |
| [Simulation](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/README.md) | 19,750 | `088da2df521dce29` | 195–197. Replace the statement that the welcome carries no groups. |
| [Messages](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-core/messages.md) | 10,283 | `09c2e1604426466c` | 46–67, 74–86. Version, six fields, compatibility and measured bytes. |
| [Rules](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/README.md) | 19,650 | `191fe3cfb4a600e9` | 71–76, 252–258. Qualify default rules and describe translated templates. |
| [Faults](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-rules/faults.md) | 13,937 | `8d5c1856ca9ba953` | 31–33, 43–65, 105–108, 119. Examples, filtering, conditional directions and short names. |
| [Vehicles](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-vehicles/README.md) | 19,412 | `dd2524df842a097b` | 69, 230–236. Welcome and selected checks. |
| [Game](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/README.md) | 19,345 | `497882e57971c545` | 99–105, 138–145. Behaviour, bridge and current check inventory. |
| [Drive](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/drive.md) | 19,894 | `30048e690437022b` | 72–76, 270–286, 334–335. Condense existing wording and link the detailed contract. |
| [Game checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/checks.md) | 19,777 | `c30d9eabf8a2374e` | 70–74, 107–110. Short inventory entry and link. |
| [Screen checks](http://127.0.0.1:4400/docs/page?file=docs/driving-simulator/sim-game/screen-checks.md) | 8,240 | `bda2a82d0f1bb37d` | 75–96. New check commands, expected pictures and reading criteria. |

Update `G/data/text/README.md:7–8,26–34` for the translators' substitution and grouping contract. It has 2,662 raw characters and lies outside the tracker page budget.

Record code and test links, then each changed technical page with `project-tracker/track docs touch T-2261 tech <page>`. Run:

```sh
(cd project-tracker && node --import tsx scripts/docs-lint.ts)
project-tracker/track check
```

Record the named red and green results, comparisons, measurements, pictures and any omissions in the three-part handoff. The task record requires neither a public page nor a new screen design.

## 7. Coordination, risks and unsettled questions

**Shared files.** [T-2206](http://127.0.0.1:4400/t/T-2206)'s reviewed plan at `P/reviews/T-2206/plan-1.md:62–96,156–158,218,281–302` overlaps `W/src/{lib,codec}.rs`, `S/src/{convert,host}.rs`, `S/tests/axles.rs`, `B/src/lib.rs`, `X/tests/screen_sizes.gd` and the simulation, messages, modules, vehicles, game, drive and checks pages. Preserve its drivetrain description, epoch changes, readings and registrations.

[T-2260](http://127.0.0.1:4400/t/T-2260)'s acceptance at `P/tasks/T-2260.md:56–69` implies overlap in those protocol, server, bridge and documentation files, plus `B/src/cab.rs`, `S/tests/replay.rs` and `X/tests/vehicle_model.gd`. Its sedan and three-axle fixtures are inputs here. I found no review-plan file for it in the checkout, so its exact edit list remains provisional.

Re-read both landed diffs and handoffs before capturing the baseline. Reconcile constructors, versions, byte pins, fixtures and page budgets. Restart the comparison if another build changes shared inputs during measurement.

**Direction policy.** Conditional wording covers the six supplied manoeuvres without changing saved faults. If the requirement is to identify only the offending side, the current evidence cannot support it. That would require a separately reviewed decision about recording direction, fault serialization and compatibility.

**Long presets.** The current specification supplies no general bound on group counts. Measure the longest shipped explanations and the additional test cases. If arbitrary accepted tables must also fit a fixed panel, raise the required presentation or preset-limit decision. Silent omission would misstate a rule.

No further decision is needed for the two acceptance items as written. Observation credit, impossible-group refusal, towing, production van files and fault-list layout remain outside the change.

## 8. SHA-256 prefixes

The changed documentation pages are fingerprinted in §6. Remaining cited repository files follow. Proposed new files have no current hash.

```text
c6c485c020233ca0 AGENTS.md
b2ee58abd645e92d .claude/skills/track-work/SKILL.md
86b746a3ae01d63e T/track
ae2a7ef612c02c3c T/bin/plan-review
45d360bf3a92faf1 T/packages/core/src/docshape.ts
365b916ef01e2515 T/scripts/docs-lint.ts

a5846608720ccca3 P/tasks/T-2261.md
99df3d55febf75bc P/tasks/T-2259.md
38c482822cb51df9 P/tasks/T-2205.md
a9001fc51b2d9d32 P/tasks/T-2222.md
fd160f35c7462881 P/tasks/T-2260.md
9e53f8ae48cbdeb2 P/tasks/T-2206.md
8224045bc7af117f P/tasks/T-2277.md
cf77f9e749efb7df P/tasks/T-2279.md
150f213fc8274cf0 P/tasks/T-2210.md
cece1525a9762351 P/work/T-2261.md
984e57f8bbf5c368 P/work/T-2259.md
573c68531188ab50 P/work/T-2205.md
944463afe0a02c64 P/work/T-2222.md
790cfaf584f6c999 P/work/T-2260.md
343891dd21ed7d3b P/work/T-2206.md
1da63667bbe4438c P/work/T-2277.md
3311a9e8f7e603d3 P/work/T-2279.md
3a351e70029039ac P/decisions/D-0098.md
0b7f75271ac8ab4c P/decisions/D-0160.md
3ec049be716051d7 P/decisions/D-0185.md
6c4f89ddab87a4a6 P/decisions/D-0187.md
b1190aebb6610099 P/specs/SPEC-sim-vehicles.md
d3e12ecf64c89563 P/reviews/T-2206/plan-1.md
2f95c3852a88cc7d P/reviews/T-2206/plan-1.answer.json
c69e5676a0873ba6 D/system-model.md

d45133b703adc734 A/baseline.py
c5a25e1503bb6f36 A/drives.tsv
572560a82278c77e A/added-T-2202/added.py
27a2ecd895858583 A/added-T-2202/drives.tsv

e6bd34d71d859b97 G/Cargo.toml
1d4c39c35a289de0 G/Cargo.lock
bc21b063514c81a4 G/run.sh
0c480125980c66b9 G/data/exercises/free.toml
28c1268143f359b4 G/data/rules/presets/default.toml
b13ebf2bec67067f G/data/vehicles/sedan.toml
b2143cf3cb958361 G/data/worlds/district.toml
61b45ebafa51c681 G/data/text/README.md
b881b7c4f257007a G/data/text/texts.csv
8f4cb072d3c2b7c8 G/data/scenarios/district-contact.toml
fb7aef47d464f11c G/data/scenarios/district-route-traffic-clean.toml

9712426fc0e0465d C/build.rs
cab17eef90086977 C/src/lib.rs
f0eea4ec53e160c7 C/src/rules.rs
b83638d6ea521c69 C/src/vehicle/params.rs
81603f61e38956dd C/src/judge.rs
c834fadccbe5ad64 C/tests/texts.rs
bf3a4cd46ecd3219 C/tests/vehicles/three-axle.toml
0c2c8cd43edec17c W/src/lib.rs
124b71a38fd0e17a W/src/codec.rs
bfef682dd824b23e S/src/bin/sim-headless.rs
4cefee965b87757f S/src/convert.rs
22e94d177b3d2617 S/src/host.rs
6649d00668c636b0 S/src/tcp.rs
1d76ea30285c1abe S/tests/axles.rs
140263f2ad98db86 S/tests/replay.rs
964258a38b411eda S/tests/replay/observations.rs
5d5957390793c2e6 S/examples/contact_replay.rs
0b7253e6a9e814cf S/examples/replay_after_a_fault.rs
61e467688b66ac12 S/examples/route_display.rs
ecefec356f59ee4b B/src/lib.rs
739194f385c97c4d B/src/cab.rs

dc5808ef04c520e1 X/main.gd
182b3989c0f1b294 X/main.tscn
f2badf60ceb0d540 X/fault_list.gd
8a82d8077f1d68e8 X/texts.gd
84f23be3a907d579 X/tests/vehicle_model.gd
069ea231330b02a7 X/tests/route_display_queries.gd
7e9d0435801f93d8 X/tests/row_gone.gd
703c4b3ba8dfbaf0 X/tests/contact_details.gd
8bd12bae4b5e49ee X/tests/screen_sizes.gd

562e04b559bdd3e8 G/target/debug/sim-headless
fc38b62172913592 G/local/worlds/district.network
```

Planning was read-only. No checkout changes, builds, review invocation or window runs were made.