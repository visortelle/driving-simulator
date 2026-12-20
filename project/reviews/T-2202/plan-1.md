# Plan 1 — T-2202, the input takes its new controls

Builder: Claude Opus 5.5 (max). Reviewer: Codex gpt-6-astra. Size m (confirmed). Task claimed 2026-12-07T22:37Z; the
work log says it is still needed (Input, Entry and InputFrame hold only today's controls; nine presses use 9 of 16
bits). Paths are under `driving-simulator/` unless they start with `project/` or `docs/`.

## 1. Facts read in this session

- `Input` (`crates/sim-core/src/input.rs:10-25`): throttle, brake (u16), steer (i16), handbrake, horn, look, presses,
  reset; derives `Default`. `Presses(pub u16)` (`input.rs:61`), nine constants at bits 0..=8 (`input.rs:66-78`),
  `NAMED: [(&str, Presses); 9]` (`input.rs:81`). `pedal_from_fraction` is private (`input.rs:135`). The bit test is
  `presses_have_distinct_bits_and_names` (`input.rs:184`). Re-exported at `crates/sim-core/src/lib.rs:35`.
- The simulation's `State` (`lib.rs:121-140`) holds no `Input` and no `Presses`: only `controls.rs` and
  `vehicle/mod.rs` read an input, and only through `contains` of named bits (`controls.rs:84-127`,
  `vehicle/mod.rs:221-299`). So widening `Input` changes no byte of a snapshot's body.
- Versions: snapshot `FORMAT_VERSION = 6` (`crates/sim-core/src/snapshot.rs:15`), replay `5` (`replay.rs:21`), the
  server's checkpoint `2` (`crates/sim-server/src/checkpoint.rs:13`), `PROTOCOL_VERSION = 9`
  (`crates/sim-protocol/src/codec.rs:15`). A replay's body is postcard of `Replay`, whose `inputs: Vec<Input>`
  (`replay.rs:33`) is the format that changes. The checkpoint holds `held: Input` and `presses_next: Presses`
  (`checkpoint.rs:19,21`), so its layout changes too. The state hash hashes the whole snapshot, header included
  (`lib.rs:563-565`), so it changes with any build; the baseline's bar is path and faults
  (`project/reviews/T-2151/baseline/README.md:4-5`).
- The wire: `InputFrame` (`crates/sim-protocol/src/lib.rs:31-44`) with `presses: u16` (`:43`) and its own bit
  constants (`:47-59`); the codec test builds a full `InputFrame` literal (`lib.rs:469-478`). The server translates in
  `crates/sim-server/src/convert.rs`: `PRESS_BITS: [(u16, Presses); 9]` (`:16`), full struct literals in `input()`
  (`:48-57`) and `frame()` (`:69-78`), and the round-trip test (`:302-320`).
- A scenario's `Entry` (`crates/sim-server/src/scenario.rs:46-71`): `deny_unknown_fields`, every key
  `#[serde(default)]`; `look` deserialises sim-core's `Look` by its snake_case name. `inputs()` (`:153-180`) builds
  the held controls from an entry and holds them to the next entry; presses and reset act at the entry's tick.
- The host carries an input by struct update: `accept_presses` (`crates/sim-server/src/host.rs:446-452`) and `step`
  (`:456-472`) use `..input` / `..live`, so new held fields are held per real-time tick and recorded with no change.
  The bridge builds its input with `..Input::from_fractions` (`crates/godot-bridge/src/lib.rs:141-146`) and accepts
  any name of `Presses::NAMED` in `press` (`:151-162`), whose comment lists today's nine names. The examples and
  `sim-headless` use `..Input::default()` / `..Input::from_fractions` or `sim_server::frame` (grep, this session):
  no other full literal of `Input` or `InputFrame` exists.
- The spec (`project/specs/SPEC-sim-vehicles.md`): the table of controls (`:362-372`): clutch analog (0 released,
  `:320`); lever "a level: no lever, neutral, a slot 1 to 8, R", not used from a keyboard; gear up and down presses;
  range and split presses; ignition a press; starter held; steering from a wheel "a flag in the input", off. A unit's
  own controls (`:518-527`): coupling, supports and lift_axle presses; tipping_body "two held controls, up and down";
  "A press acts on every unit of the combination that declares that kind". Versions go up "to the next free number
  in the criterion that changes what they hold" (`:607-611`). Boundaries: "`Input` (widened here, once)" (`:803`).
  Performance note on the input (`:771-773`): four to six bytes more a tick.
- The baseline holds 27 drives (`project/reviews/T-2151/baseline/drives.tsv`); `data/scenarios/` holds 31 today:
  the four it lacks are `district-contact`, `district-route-traffic-clean`, `parallel-far`, `slalom-cone`.
  `baseline.py derive` writes into the baseline's own folder (`baseline.py:77-78`), so it is never run here.
- The game's checks that read a replay file write it earlier in the same run (`game/tests/smoke.gd:65-66`,
  `instruments.gd:112-113`, `rewind_finish.gd:88,215-223`); the game's own `user://replays/last.replay`
  (`game/main.gd:30`) is read only when P is pressed.
- No sentence of `docs/architecture.md` or `README.md` (the game's) names the input's fields, the presses or a
  version (grep, this session), so neither changes.

## 2. The controls, as built

One field per control in `Input`, in the same order in `InputFrame` and in a scenario's `Entry`, so the three read
alike. Every default is today's input, so a scenario, a frame or a test that leaves them out is unchanged.

| Control | Kind (spec) | `Input` | Default | Scenario key | Wire |
|---|---|---|---|---|---|
| clutch | analog | `clutch: u16`, 0 released to `PEDAL_FULL` | 0 | `clutch = 0.5` (0 to 1, as the pedals) | `clutch: u16` |
| steering from a wheel | flag | `steer_from_wheel: bool` | false | `steer_from_wheel = true` | same |
| starter | held | `starter: bool` | false | `starter = true` | same |
| lever | level | `lever: Lever` | `Lever::None` | `lever = "neutral"`, `"1"` to `"8"`, `"reverse"`, `"none"` | wire `Lever` |
| tipping body up, down | two held | `tipping_up: bool`, `tipping_down: bool` | false | same names | same |
| gear up, gear down, range, split, ignition, coupling, supports, lift axle | presses | bits 9 to 16 of `Presses(u32)` | not pressed | `press = ["gear_up", ...]` | bits 9 to 16 of `presses: u32` |

- Field order in all three: throttle, brake, clutch, steer, steer_from_wheel, handbrake, horn, starter, lever,
  tipping_up, tipping_down, look, presses, reset (no reset on the wire, no reset change in the entry).
- `Lever` (new, `input.rs`): unit variants `None` (default), `Neutral`, `Slot1` to `Slot8`, `Reverse`, deriving what
  `Look` derives, `#[serde(rename_all = "snake_case")]` and `#[serde(rename = "1")]` to `"8"` on the slots. Unit
  variants make every value one the spec names: a ninth slot or a level 200 does not decode (postcard refuses an
  unknown index; TOML refuses the name, and the error names it). One byte in postcard.
- Press names and bits, for good: `gear_up` 9, `gear_down` 10, `range` 11, `split` 12, `ignition` 13, `coupling` 14,
  `supports` 15, `lift_axle` 16 (the names are the spec's: its kinds for the units, its words for the rest).
  `Presses` widens to u32: 17 presses do not fit in 16 bits. Each constant's comment says what the spec says it does
  (a press of a unit's control acts on every unit that declares it).
- Held controls as plain `bool`s, like `handbrake` and `horn`, not a bit set. The cost against the spec's estimate
  (one byte for the held controls, `SPEC-sim-vehicles.md:771`): by postcard's sizes an input of today's defaults is
  8 bytes and becomes 14 (6 more; up to 8 more with the clutch past 127 and a press at bit 14 or above), where the
  note says four to six. Three bytes a tick more than a bit set, 108 kB in ten minutes, against key frames of whole
  snapshots every 300 ticks. The build measures it (section 5) and the page states the measured figure; the spec's
  note is the coordinator's to amend if wanted.
- `pedal_from_fraction` becomes public and is re-exported (`lib.rs:35`), so a scenario's clutch is converted exactly
  as the pedals are, with no second formula.

## 3. Changes, file by file

1. `crates/sim-core/src/input.rs`: the module comment (held controls and presses listed, and one sentence: the
   controls of SPEC-sim-vehicles are taken here once, before anything reads them, each defaulting to today's input);
   the fields; `Lever`; `Presses(pub u32)`, eight constants, `NAMED` of 17; `pedal_from_fraction` public; the test
   of section 4.1 in place of `presses_have_distinct_bits_and_names`.
2. `crates/sim-core/src/lib.rs:35`: re-export `Lever` and `pedal_from_fraction`. Nothing else.
3. `crates/sim-core/src/replay.rs:19-21`: `FORMAT_VERSION` 6, comment "6: inputs carry the clutch, the steering
   wheel's flag, the starter, the lever and the tipping body's two controls, and their presses are 32 bits"; the test
   of 4.5.
4. `crates/sim-core/src/snapshot.rs:10-15`: `FORMAT_VERSION` 7, comment "7: the state's layout is 6's; raised with
   the input's widening, as the first criterion of SPEC-sim-vehicles asks". Section 1 shows the state holds no input,
   so the layout does not change; the criterion's words say the version goes up, and raising it costs nothing (a
   snapshot of an older build is refused by its build id anyway). Said so in the handoff.
5. `crates/sim-protocol/src/lib.rs`: `InputFrame` gains the fields of section 2 with their comments (`presses: u32`);
   the `presses` module's constants become u32, eight added at the same bits; a wire `Lever` enum like the wire
   `Look`; the codec test's literal (`:469-478`) sets every new field to a value other than its default and
   `presses::LIFT_AXLE`.
6. `crates/sim-protocol/src/codec.rs:8-15`: `PROTOCOL_VERSION` 10 (the next free number, read again first), comment
   "10: the input frame's clutch, steering wheel's flag, starter, lever and tipping body, and its presses in 32 bits".
7. `crates/sim-server/src/convert.rs`: `PRESS_BITS: [(u32, Presses); 17]`; `input()` and `frame()` carry the new
   fields; the lever crosses by two exhaustive `match`es (wire to simulation, simulation to wire), like `selector()`,
   so a new level does not compile until both say where it goes; the test of 4.2.
8. `crates/sim-server/src/scenario.rs`: the module comment's list of held controls; `Entry` gains the keys of
   section 2, each `#[serde(default)]`, in the order above; `inputs()` puts them in the held controls (the clutch
   through `pedal_from_fraction`); the test of 4.3. The file holds the other lane's changes not yet committed: only
   these lines are edited.
9. `crates/sim-server/src/checkpoint.rs:12-13`: `FORMAT_VERSION` 3, comment "3: the held controls and the presses
   waiting carry the input's new controls"; the test (`:64`) holds an input with every new control set and
   `presses_next` with `LIFT_AXLE`.
10. `crates/godot-bridge/src/lib.rs:151-152`: the comment of `press` names `Presses::NAMED` instead of listing nine
    names, since `press("gear_up")` now returns true. No key is bound, `send_input` is unchanged, and the game sends
    today's input through the defaults.

Not changed, because they carry the input whole by struct update or by `frame`: `host.rs`, `sim-headless.rs`, both
examples, every test that builds an input with `..Input::default()` or `..Input::from_fractions`.

## 4. Tests, written first (red before the code)

1. `input.rs`, `every_press_has_its_own_bit_and_name_for_good` (the criterion's evidence). A ledger in the test,
   `BY_BIT: [&str; 17]`, the names in bit order. It asserts that `NAMED`'s names equal `BY_BIT`, that press `i` is
   exactly bit `i` (`press.0 == 1 << i`), that `from_name` gives each press back, and that an unknown name and
   `NONE` give nothing. So a name cannot move or go; a new press is added at the end of `NAMED` and of the ledger and
   can only take the next bit, never a used one. A duplicate name fails `from_name`. Its comment says the ledger's
   lines never change. Red today: `NAMED` holds 9.
2. `convert.rs`, `every_control_crosses_the_wire_and_back` (the existing test renamed, since its full literal must
   change anyway): every press of `NAMED` × every look × each of the 11 lever levels, with the clutch, the wheel's
   flag, the starter and both tipping controls set, gives back the same `Input`; `PRESS_BITS.len()` equals
   `NAMED.len()`. A missing or shared wire bit fails the round trip.
3. `scenario.rs`, `an_entry_takes_the_new_controls_and_one_without_them_is_todays_input`: an entry with `clutch =
   0.5`, `lever = "3"`, `starter`, `tipping_up`, `tipping_down`, `steer_from_wheel` and the eight new presses gives
   them at its tick; the next tick keeps the held ones without the presses; a later entry without the keys, and the
   ticks before the first entry, give `Input::default()`; `lever = "9"` is refused with a message naming `9`.
4. `checkpoint.rs`, the existing round-trip test with the new controls set (red: does not compile).
5. `replay.rs`, `a_replay_keeps_every_control_of_its_inputs`: 400 recorded ticks whose inputs set every new control,
   one press of `NAMED` a tick in turn; reloaded from bytes, its inputs equal the recorded ones and it verifies.
6. `crates/sim-core/tests/input.rs` (new file), `the_controls_nothing_reads_yet_change_no_byte_of_the_state`: two
   sedans from one seed (`common::new_sim`) driven 900 ticks with the same scripted input (moving off, steering,
   indicating, looking, braking); the second also sets every new control, differently each tick, and all eight new
   presses. Their snapshots are equal every 60 ticks. A function `unread` lists the controls nothing reads; its
   comment says that each criterion that reads one takes it out (T-2204, T-2205, T-2206, T-2208, T-2212, T-2153).
   This is the evidence for "nothing reads them yet", and for a drive that uses them changing nothing.
7. `sim-protocol`, `messages_round_trip_through_the_codec` with the new fields (red: does not compile).

Red is recorded per crate in the work log (a compile error is the red of 2, 4, 5, 6 and 7; 1 and 3 fail at run).

## 5. The baseline, the measurement and the checks

Before the first edit, from the repository's root, through `nix develop --command`:

1. `cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen`, then the pack
   (`baseline/README.md:24`, the README's command).
2. `python3 project/reviews/T-2151/baseline/baseline.py capture <scratch>/before` (the baseline's own command;
   all drives, each with `--check`), then `baseline.py compare <scratch>/before`: expected, the 27 the same and the
   drives the baseline lacks named as new (exit 1 for them only). Output kept as `before-compare.txt` in the scratch
   directory.
3. The drives the baseline lacks (four today; whatever the folder holds then), derived with the baseline's own
   `read()` into `project/reviews/T-2151/baseline/added-T-2202/`: `drives.tsv` (the baseline's header and form) and
   `<drive>.sample.csv` (its sampling, `baseline.py:76`), by a scratch script `added.py` that imports `baseline.py`
   under `python3 -B` (no cache written beside it) and writes only into that new folder. A `README.md` there, ten
   lines: what, when, the tree hash taken as the baseline's README takes it (`baseline/README.md:15-16`, run through
   `sh -c`), and the two compare commands. `drives.tsv` goes into `links.tests`. The planning session may later merge
   its rows into the baseline's table; nothing of the baseline's own files changes.
4. `shasum -a 256` of `crates/sim-core/src/traffic.rs` and `traffic_tests.rs` (the other lane's files in work) and of
   the scenario files, kept in the scratch directory, to show nothing else moved between the two captures.
5. The input's cost: `cargo test -p sim-core --lib key_frames_come_exactly_every_interval_from_the_start --
   --nocapture` prints a 400-tick replay's bytes (`replay.rs:437-441`); run before and after, the difference over 400
   is the bytes a tick added, quoted with the command on the vehicle's page.

After the code: the same capture into `<scratch>/after`; `baseline.py compare` (27 the same, the added drives named
new); `python3 -B added.py compare <scratch>/after <added folder>` (every drive against the union of both tables,
exit 0 required); the hashes of step 4 again (if the other lane's files moved, the stage message says so and which
drives have traffic). Then:

- `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core`, `-p sim-protocol`, `-p sim-server` (the last
  runs every recorded drive with `--check`); a crate that passes nine minutes is run by test target instead.
- `cargo build -p godot-bridge`; `cargo fmt --check` and `cargo clippy --all-targets` for `sim-core`,
  `sim-protocol`, `sim-server`, `godot-bridge`.
- A grep that no code outside `input.rs`, `convert.rs`, `scenario.rs` and tests names a new field or press.
- The game's eleven checks without a screen exactly as `driving-simulator/README.md:114-151` lists them, each whole
  (`rewind_finish` without `--case`, so every replay it reads is written in that run), each through
  `sh -c 'cd driving-simulator && ./run.sh --headless ...'`; each `OK` line and exit code quoted. No window, no
  screenshot run; no pictures are owed (nothing drawn changes).
- `track check --no-git`, the docs lint.

## 6. Documentation

- `docs/driving-simulator/sim-vehicles/README.md`, the task's capability page (the context bundle names it; the spec's
  Verification asks each criterion to bring it up to date): a behaviour item 19 under a short heading, "The input also
  takes the controls of the coming drivetrain and trailers ...; the car reads none of them yet. <!-- T-2202 -->";
  in "The switches" one sentence on what the input now holds (the clutch as a whole number, the lever, the starter,
  the tipping body, the wheel's flag, eight more presses, 17 in 32 bits, the measured bytes a tick); in "Who can reach
  it" the list of what a client sends. This page is not in the brief's list; it is added because the spec's
  Verification names it.
- `docs/driving-simulator/sim-core/messages.md`: `:37` version 10 and what it adds; `:47` the input frame's fields;
  `:78` the checkpoint's version 3.
- `docs/driving-simulator/sim-core/README.md`: `:135` snapshot format 7, `:179` replay format 6; under "Recorded
  drives" one sentence: an entry that leaves out a control gives it today's value.
- `track docs touch T-2202 tech <page> --as opus` for the three; the docs lint after each.

## 7. Order of the build

1. Read again (section 9). 2. Section 5 before (capture, compare, added folder, hashes, size). 3. Tests 4.1 to 4.7,
red runs logged. 4. Code in the order of section 3. 5. Tests green per crate, fmt, clippy, the bridge. 6. Section 5
after (capture, both compares, hashes, size). 7. The game's checks. 8. Documentation. 9. Registry: `links.code`
(the ten files of section 3), `links.tests` (`crates/sim-core/tests/input.rs`, the added `drives.tsv`), `track tick
T-2202 1` with that evidence, a log line per step, the three-part handoff, `track check --no-git`.

## 8. Left out, and why

- No key, no menu, no game script, no instrument: a control gets its key with the criterion that reads it.
- Nothing reads a new control: no drivetrain, gearbox, ignition, starter or unit state, no event, nothing in
  `StateUpdate` or `Welcome` (T-2203 to T-2212, T-2153 add what they read; each adds to these fields, none changes
  them).
- No change to the host, `sim-headless`, the examples or the other tests: they carry the input whole.
- No accessor such as `clutch_fraction()`: added by the criterion that reads it.
- No bit set for the held controls (section 2, with its cost).
- `docs/architecture.md` and the game's `README.md`: no sentence becomes false (section 1); grepped again after the
  build.
- No file under `data/` changes: a scenario without the new keys is today's input, so no recorded drive is
  rewritten, and `data_provenance.rs` is untouched.

## 9. Read again before the first edit

The menu lane (T-2149) and the other drivers' lane may still change files this plan names. Before the first edit:
`PROTOCOL_VERSION` and its comment (`codec.rs`); `godot-bridge/src/lib.rs` around `press`; `scenario.rs` whole;
`lib.rs:35`; `convert.rs`; `InputFrame` and the `presses` module; the three other version constants; the scenario
list (the drives the baseline lacks); the three documentation pages; and a grep for full literals of `Input` and
`InputFrame` and for `Presses(` again.

## 10. Performance, authorization, boundaries

- Performance: a few bytes more an input (measured in section 5), 60 a second, on the wire and in a replay; no new
  work in a tick.
- Authorization: no new surface. A client could already send any bits; it can now set fields nothing reads, which
  are recorded and covered by the checksums of the checkpoint and the replay. A scenario's new keys are checked:
  unknown keys and lever names are refused by name, and the clutch is clamped as the pedals are.
- Boundaries: the change stays inside the input type (`sim-core`'s leaf module), the wire's own types and the
  server's translation, scenario and checkpoint; it crosses and adds no module boundary. It is the one widening the
  spec's Boundaries note names.

No question for the coordinator: every control's kind and default is in the spec (section 1).
