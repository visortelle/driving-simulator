# Plan 2 — T-2202, the input takes its new controls

Builder: Claude Opus 5.5 (max). Reviewer: Codex gpt-6-astra. Size m. Claimed 2026-12-07T22:37Z; the work log says the
task is still needed (`project/work/T-2202.md`). Paths are under `driving-simulator/` unless they start with
`project/` or `docs/`. Every fact below was read in this session.

## 1. Facts

- `Input` (`crates/sim-core/src/input.rs:9-25`) holds throttle, brake (u16), steer (i16), handbrake, horn, look,
  presses, reset, and derives `Default`. `Presses(pub u16)` (`:61`) has nine constants at bits 0 to 8 (`:66-78`) and
  `NAMED: [(&str, Presses); 9]` (`:81`); `pedal_from_fraction` is private (`:135`); the bit test is
  `presses_have_distinct_bits_and_names` (`:184`). Re-exported at `crates/sim-core/src/lib.rs:35`.
- Who reads an input in the simulation: `Sim::step` reads `reset` and `brake_fraction()` (`lib.rs:358`, `:419`);
  `Controls::apply` (`controls.rs:84-127`) and `Vehicle::apply_input` (`vehicle/mod.rs:219-299`) read the rest. Every
  reader of a press tests a named bit with `contains`, so a bit nobody names does nothing.
- The state (`lib.rs:120-140`) holds no `Input` and no `Presses`: widening them changes no byte of a snapshot's body.
  The state hash hashes the whole snapshot, header included (`lib.rs:563-565`, `snapshot.rs:79-90`), so it changes
  with every build; the baseline's bar is path and faults (`project/reviews/T-2151/baseline/README.md:4-5`).
- Versions: snapshot 6 (`snapshot.rs:15`), replay 5 (`replay.rs:21`), checkpoint 2
  (`crates/sim-server/src/checkpoint.rs:13`), protocol 9 (`crates/sim-protocol/src/codec.rs:15`). A replay's body is
  postcard of `Replay` with `inputs: Vec<Input>` (`replay.rs:33`, `:187`). The checkpoint holds `held: Input` and
  `presses_next: Presses` (`checkpoint.rs:19`, `:21`): its layout changes too.
- The wire: `InputFrame` (`crates/sim-protocol/src/lib.rs:31-44`), `presses: u16` (`:43`), its own bit constants
  (`:47-59`); the codec test's full literal (`:469-478`). `crates/sim-server/src/convert.rs`: `PRESS_BITS` (`:16`),
  full literals in `input()` (`:48-57`) and `frame()` (`:69-78`), the round-trip test (`:302-320`).
- A scenario's `Entry` (`crates/sim-server/src/scenario.rs:46-71`): `deny_unknown_fields`; `tick` is required and
  every control key is `#[serde(default)]`; `look` reads sim-core's `Look` by its snake_case name. `inputs()`
  (`:153-180`): an entry's held controls hold until the next entry, which sets its own (an omitted key is its
  default, not the previous value); presses and reset act at the entry's tick.
- The host carries an input by struct update (`crates/sim-server/src/host.rs:446-452`, `:456-472`): new held fields
  are held per real-time tick and recorded with no change. The bridge builds its input with
  `..Input::from_fractions` (`crates/godot-bridge/src/lib.rs:141-146`) and accepts any name of `Presses::NAMED` in
  `press` (`:151-162`), whose comment lists today's nine. The examples and `sim-headless` use struct update or
  `sim_server::frame`; a grep finds no other full literal of `Input` or `InputFrame`.
- The spec (`project/specs/SPEC-sim-vehicles.md`): clutch analog, 0 released (`:320`); the table of controls
  (`:362-372`): lever "a level: no lever, neutral, a slot 1 to 8, R", not used from a keyboard; gear up, gear down,
  range, split, ignition presses; starter held; steering from a wheel "a flag in the input", off. A unit's own
  controls (`:518-527`): coupling, supports, lift_axle presses; tipping_body "two held controls, up and down".
  Versions go up "in the criterion that changes what they hold" (`:607-611`); Boundaries: "`Input` (widened here,
  once)" (`:803`); the Performance note on the input (`:771-773`): "four to six bytes on top of the twelve or so of
  today".
- The game names an action after the press it sends (`game/main.gd:78-81`, `PRESS_ACTIONS`), the held `handbrake` and
  `horn` after their fields (`main.gd:45-46`, `:513-514`), and the looks `look_<name>` (`main.gd:54-58`).
- Baseline: 27 drives (`project/reviews/T-2151/baseline/drives.tsv`); `data/scenarios/` holds 31; the four missing
  are `district-contact`, `district-route-traffic-clean`, `parallel-far`, `slalom-cone`. `baseline.py derive` writes
  into the baseline's own folder (`baseline.py:70-78`) and is never run here.
- The game's checks without a screen: the eleven of `driving-simulator/README.md:114-151` and `traffic.tscn`
  (`game/tests/traffic.gd:23`, marker `TRAFFIC OK`); `traffic_frames` and `traffic_pictures` need a window
  (`traffic_frames.gd:1`, `traffic_pictures.gd:1`) and are never run. The traffic check's last log reaches tick
  17,234 in real time (`local/logs/traffic.log`), about five minutes. The save-and-play checks write the replay they
  read in the same run (`smoke.gd:65-66`, `instruments.gd:112-113`, `rewind_finish.gd:88`, `:215-223`); the exercise
  check presses P with no saved replay and accepts a missing file or a refusal (`exercise.gd:108-133`).
- `driving-simulator/docs/architecture.md:45-46`, `:85` and `driving-simulator/README.md:28` mention presses and a
  versioned protocol, but no sentence states the input's fields, a count of presses or a format number, so none
  becomes false.

## 2. The controls, as built

One field per control in `Input`, in the same order in `InputFrame` and in a scenario's `Entry`. Every default is
today's input, so whatever leaves them out is unchanged.

| Control | Kind (spec) | `Input` field | Default | Scenario | Wire |
|---|---|---|---|---|---|
| clutch | analog | `clutch: u16`, 0 released to `PEDAL_FULL` | 0 | `clutch = 0.5` (0 to 1, clamped as the pedals) | `clutch: u16` |
| steering from a wheel | flag | `steer_from_wheel: bool` | false | `steer_from_wheel = true` | same |
| starter | held | `starter: bool` | false | `starter = true` | same |
| lever | level | `lever: Lever` | `Lever::None` | `lever = "none"`, `"neutral"`, `"1"` to `"8"`, `"reverse"` | wire `Lever` |
| tipping body | two held | `tipping_up`, `tipping_down: bool` | false | same names | same |
| gear up and down, range, split, ignition, coupling, supports, lift axle | presses | bits 9 to 16 of `Presses(u32)` | not pressed | `press = ["gear_up", ...]` | the same bits of `presses: u32` |

- Field order everywhere: throttle, brake, clutch, steer, steer_from_wheel, handbrake, horn, starter, lever,
  tipping_up, tipping_down, look, presses, then reset in `Input` and the entry (the wire has none).
- `Lever` (new, `input.rs`): unit variants `None` (default), `Neutral`, `Slot1` to `Slot8`, `Reverse`, deriving what
  `Look` derives, `#[serde(rename_all = "snake_case")]` with `#[serde(rename = "1")]` to `"8"` on the slots. Only
  the spec's eleven levels exist: postcard refuses another index, TOML another name, and the error names it.
- Press bits, for good: `gear_up` 9, `gear_down` 10, `range` 11, `split` 12, `ignition` 13, `coupling` 14,
  `supports` 15, `lift_axle` 16. Seventeen presses need more than 16 bits, so `Presses` is u32. Each constant's
  comment says what the spec says it does; a unit's press acts on every unit that declares it.
- Names for the actions to come (the coordinator's note of 2026-12-07): each new press's name is the name of the game
  action that will send it, as `PRESS_ACTIONS` pairs them today (`main.gd:78-81`); `clutch`, `starter`, `tipping_up`
  and `tipping_down` are the names of their held actions, as `handbrake` and `horn` are (`main.gd:45-46`); a
  shifter's slot, if ever an action, is `lever_<level>`, as the looks are `look_<name>` (`main.gd:54-58`). The wheel's
  flag is set by the device, not by an action.
- The held controls are plain `bool`s, like `handbrake` and `horn`, not a packed byte: section 5 states the cost.
- `pedal_from_fraction` becomes public and re-exported, so a scenario's clutch is converted as the pedals are.

## 3. Changes, file by file

1. `crates/sim-core/src/input.rs`: the module comment (the held controls and the presses listed; the controls of
   SPEC-sim-vehicles are taken here once, before anything reads them, each defaulting to today's input); the fields;
   `Lever`; `Presses(pub u32)`, eight constants, `NAMED` of 17; `pedal_from_fraction` public; tests 4.1 and 4.2 (4.1
   replaces `presses_have_distinct_bits_and_names`).
2. `crates/sim-core/src/lib.rs:35`: re-export `Lever` and `pedal_from_fraction`; nothing else.
3. `crates/sim-core/src/replay.rs:19-21`: version 6, comment "6: inputs carry the clutch, the steering wheel's flag,
   the starter, the lever and the tipping body's two controls, and their presses are 32 bits"; test 4.6.
4. `crates/sim-core/src/snapshot.rs:10-15`: version 7, comment "7: the state's layout is 6's; raised with the input's
   widening, as the first criterion of SPEC-sim-vehicles asks". The criterion's words, at no cost: an older build's
   snapshot is refused by its build id anyway. The handoff says the layout is unchanged.
5. `crates/sim-protocol/src/lib.rs`: `InputFrame` gains the fields of section 2 with comments, `presses: u32`; the
   `presses` constants become u32 and gain eight at the same bits; a wire `Lever` like the wire `Look`; tests 4.8.
6. `crates/sim-protocol/src/codec.rs:8-15`: protocol 10 (the next free number, read again first), comment "10: the
   input frame's clutch, steering wheel's flag, starter, lever and tipping body, and its presses in 32 bits".
7. `crates/sim-server/src/convert.rs`: `PRESS_BITS: [(u32, Presses); 17]`; `input()` and `frame()` carry the new
   fields; the lever crosses by two exhaustive `match`es, as `selector()` does, so a new level does not compile
   until both directions place it; test 4.3.
8. `crates/sim-server/src/scenario.rs`: the module comment's list of held controls; `Entry` gains the keys of
   section 2, `#[serde(default)]`, in that order; `inputs()` puts them in the held controls; test 4.4. The file holds
   the other lane's uncommitted changes: only these lines change.
9. `crates/sim-server/src/checkpoint.rs:12-13`: version 3, comment "3: the held controls and the presses waiting carry
   the input's new controls"; test 4.5.
10. `crates/godot-bridge/src/lib.rs:151-152`: `press`'s comment names `Presses::NAMED` instead of nine names, since
    `press("gear_up")` now returns true. No key is bound and `send_input` is unchanged.
11. `crates/sim-core/tests/input.rs` (new): test 4.7.
12. `project/reviews/T-2151/baseline/added-T-2202/` (new, section 5): `added.py`, `drives.tsv`, one
    `<drive>.sample.csv` per added drive, `README.md`.

Unchanged, because they carry an input whole: `host.rs`, `sim-headless.rs`, both examples, every other test.

## 4. Tests, written first (red before the code)

1. `input.rs`, `every_press_has_its_own_bit_and_name_for_good`, the criterion's evidence. A ledger in the test,
   `BY_BIT: [&str; 17]`, the names in bit order, with the comment that its lines never change and a new press is
   added at its end. Asserted: `NAMED`'s names equal `BY_BIT`; press `i` is exactly bit `i` (`press.0 == 1 << i`);
   `from_name` gives each press back (a duplicated name fails here); an unknown name and `NONE` give nothing. So a
   name cannot move or go, and a new press can take only the next bit, never a used one. Red: `NAMED` holds 9.
2. `input.rs`, `an_input_takes_14_bytes_at_rest_and_at_most_18_with_the_new_controls`: the postcard size of a table
   of inputs, each printed with its size and asserted: at rest 14; clutch 127, 128, 16,383 and 16,384 give 14, 15, 15
   and 16; a press at bit 13 (`IGNITION`) 15, at bit 14 (`COUPLING`) 16; every new control at its widest, today's at
   rest, 18. Its message on failure says that the input's format changed, so the replay's and the checkpoint's
   versions must go up and the page's figure be corrected.
3. `convert.rs`, `every_control_crosses_the_wire_and_back` (the existing test, renamed: its full literal must change
   anyway). (a) The wire bits are pinned: row `i` of `PRESS_BITS` is `(1 << i, NAMED[i].1)`, and the table is as long
   as `NAMED`. (b) The six flags (handbrake, horn, starter, steer_from_wheel, tipping_up, tipping_down) one at a
   time: the frame has exactly that field true, read field by field, and crosses back equal. (c) The pedals carry
   distinct values (throttle 9, brake 8, clutch 6, steer -7), asserted on the frame's own fields. (d) Every press ×
   every look × each of the eleven levels: the frame's `look`, `lever` and `presses` are asserted against a pair list
   written in the test (not the code's mapping), then the frame crosses back equal. A swap in both directions fails
   (a) to (d) even where a round trip would not.
4. `scenario.rs`, `an_entry_takes_the_new_controls_and_one_without_them_is_todays_input`: a scenario of 12 ticks
   with entries at ticks 1, 3, 5, 7 and 9 (`inputs()` gives ticks 0 to 11, `scenario.rs:152-180`), each setting one flag only (starter; steer_from_wheel; tipping_up; tipping_down) with its own clutch
   (0.25, 0.5, 0.75, 1.0) and its own lever level ("3", "neutral", "reverse", "8"); the first also presses the eight
   new presses; the one at 9 sets nothing. Asserted per tick: the entry's input at its tick, the same without the
   presses on the tick after, `Input::default()` before the first entry and from 9 on. `lever = "9"` is refused with
   a message naming `9`.
5. `checkpoint.rs`, the existing round-trip test holds an input with each new control at a distinct value and
   `presses_next` with `LIFT_AXLE`.
6. `replay.rs`, `a_replay_keeps_every_control_of_its_inputs`: 400 recorded ticks whose inputs vary each new control
   on its own (the four flags from the tick's bits 0 to 3, the clutch and the lever from the tick, one press of
   `NAMED` a tick in turn); reloaded from bytes, its inputs equal the recorded ones, and loading verifies it.
7. `tests/input.rs` (new), `the_controls_nothing_reads_yet_change_no_byte_of_the_state`: two sedans from one seed
   (`common::new_sim`) driven 900 ticks with one scripted input (moving off, steering, indicating, looking,
   braking); the second also gets every new control, varied as in 6, and all eight new presses every tick. Their
   snapshots are equal every 60 ticks. A function `unread` sets the controls nothing reads; its comment says that a
   criterion that starts reading a control removes that one only, and the rest stay covered (T-2204, T-2205, T-2208,
   T-2212, T-2153).
8. `sim-protocol`: `messages_round_trip_through_the_codec` with every new field at a value other than its default and
   `presses::LIFT_AXLE`; `an_input_message_takes_16_bytes_at_rest_and_at_most_20_with_the_new_controls`, the size of
   `encode(&ClientMessage::Input(frame))` at tick 0, printed and asserted.

Red runs are logged per crate (a compile error is the red of 2 to 8; 1 fails when run).

## 5. Baseline, measurements, checks

Commands run from the repository's root through `nix develop --command`; outputs kept in the scratch directory.

Before the first edit:

1. `cargo build --manifest-path driving-simulator/Cargo.toml -p sim-server -p district-gen`, then the district's pack
   with the baseline README's command (`baseline/README.md:24`).
2. A manifest of every file a drive depends on: `sh -c 'cd driving-simulator && find crates data Cargo.toml
   Cargo.lock -type f | LC_ALL=C sort | xargs shasum -a 256'` into `manifest-before.txt`; its own hash is the tree
   hash, taken as the baseline's README takes it (`baseline/README.md:15-16`).
3. `python3 project/reviews/T-2151/baseline/baseline.py capture <scratch>/before`, then `baseline.py compare
   <scratch>/before`: expected, the 27 the same and the missing drives named as new (exit 1 for them only).
4. `python3 -B project/reviews/T-2151/baseline/added-T-2202/added.py derive <scratch>/before`. `added.py` (about 40
   lines, kept with the evidence so the comparison is reproducible) imports `baseline.py` from its parent folder
   under `-B` (no cache written) and uses that file's `read()`, `scenarios()` and `HEAD` (`baseline.py:24-67`). `derive` writes into its own
   folder only: `drives.tsv` in the baseline's form and one sample per drive missing from the baseline's table, with
   the baseline's sampling (`baseline.py:76`). `compare <raw>` checks every drive against the union of the two
   tables and exits 1 on a difference, a drive in neither, or a row with no drive. The folder's `README.md` (about
   ten lines, no links) says what it holds, the date, the tree hash of step 2, and the two commands: the baseline's
   `capture`, then `added.py compare`. Nothing of the baseline's own files changes; the planning session may later
   merge the rows into its table.
5. The whole replay's size: `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core --lib
   key_frames_come_exactly_every_interval_from_the_start -- --nocapture` prints a 400-tick replay's bytes
   (`replay.rs:437-441`), whose new controls stay at rest. Kept as a measurement of its own, not as the input's size.

After the code:

6. The same capture into `<scratch>/after`; `baseline.py compare` (the 27 the same, the added drives named new) and
   `added.py compare` (every drive the same, exit 0 required).
7. The manifest again into `manifest-after.txt`, and `diff` of the two: only the files of section 3 may differ. A
   file outside them that changed (another lane's) is named in the stage message with the drives it can reach; if a
   compare then fails in such a drive, the change is not attributed and the planning session decides before any
   recapture.
8. The whole replay's size again (step 5): expected about 2,400 bytes more, 400 inputs times 6 (the key frames'
   snapshots keep their size, since the state holds no input; the varint checksums and lengths may move it by a few
   bytes). The input's own sizes are tests 4.2 and 4.8.
9. Every measurement is quoted with its command, the machine (`uname -m` and `sw_vers -productVersion`, or the
   owner's Apple Silicon Mac by name if those are refused) and the date.
10. `cargo test --manifest-path driving-simulator/Cargo.toml -p sim-core`, `-p sim-protocol`, `-p sim-server` (the
    last runs every recorded drive with `--check`); a run past nine minutes is split by test target.
11. `cargo build -p godot-bridge`; `cargo fmt --check` and `cargo clippy --all-targets` for `sim-core`,
    `sim-protocol`, `sim-server`, `godot-bridge`.
12. A grep that no code outside `input.rs`, `convert.rs`, `scenario.rs` and tests names a new field or press.
13. The game's twelve checks without a screen, one at a time (two of them measure frames, and load beside them
    fails them): the eleven exactly as `driving-simulator/README.md:114-151` gives them, `rewind_finish` whole (no
    `--case`), and `traffic` as `traffic.gd:23` gives it. Each through `sh -c 'cd driving-simulator && ./run.sh
    --headless ...'`; each judged by its marker (`SMOKE OK` ... `MENU OK`, `TRAFFIC OK`) and exit code, both quoted.
    Older replays on this machine are refused by format or build after the change: that is expected, kept apart from
    the checks' own results (the save-and-play checks write what they read; the exercise check accepts a refusal,
    `exercise.gd:131-132`), and a FAIL marker is investigated, never explained away. No window and no screenshot
    run; no pictures are owed, since nothing drawn changes.
14. `track check --no-git`; the docs lint.

## 6. The spec's Performance note: a correction owed to its owner

Tests 4.2 and 4.8 give the input's cost: six bytes more at rest (8 to 14) and at most ten more than an input of today
(the clutch past 16,383 takes 3 bytes; a press at bit 14 to 16 makes the presses 3 bytes). The note at
`SPEC-sim-vehicles.md:771-773` says four to six. The spec is not a file this lane may edit, so the build stage's
message and the handoff's third part give the planning session the exact replacement, with the measured figures and
the test's name, for example: "A tick's input grows by the clutch (one to three bytes), the lever (one), the starter,
the tipping body's two controls and the flag for steering from a wheel (one each), and the presses, which take one to
three bytes where today's take one or two: six bytes at rest and at most ten, on the eight of today at rest
(`an_input_takes_14_bytes_at_rest_and_at_most_18_with_the_new_controls`), 60 times a second. Ten minutes of driving add
216 to 360 kB to a replay before its key frames." Packing the flags would save three bytes at rest; it is not done,
since the reviewer does not require it and plain fields read and map one for one in all three places.

## 7. Documentation

- `docs/driving-simulator/sim-vehicles/README.md`, the task's capability page (the spec's Verification,
  `SPEC-sim-vehicles.md:827`): a behaviour item 19 under a short heading, "The input also takes the controls of the
  coming drivetrain and trailers ...; the car reads none of them yet. <!-- T-2202 -->"; in "The switches" what the
  input now holds, with the measured sizes, their command, machine and date; in "Who can reach it" what a client
  sends.
- `docs/driving-simulator/sim-core/messages.md`: `:37` version 10 and what it adds; `:47` the input frame's fields;
  `:78` the checkpoint's version 3.
- `docs/driving-simulator/sim-core/README.md`: `:135` snapshot format 7 (its layout unchanged), `:179` replay
  format 6; under "Recorded drives" one sentence: an entry that leaves out a control gives it today's value.
- `track docs touch T-2202 tech <page> --as opus` for the three; the docs lint after each.

## 8. The change review, before the owner's

After the build and the handoff, the driver runs the external review rounds (Codex, `bin/external-review-round`);
this lane does the skill's steps 2 to 5 for each round (`.claude/skills/track-external-review/SKILL.md:36-80`): rank
every finding; verify each with a test named after it (a failing test confirms, a passing one refutes); fix what is
confirmed and must be fixed, and file the rest as follow-up tasks under T-2201; record the round with `track external
record T-2202 --file <round file> --as opus`. After a fix the handoff is restated whole, and every edit after the last
round gets another round. `status=review` only when the driver's finish stage says so.

## 9. Order of the build

1. Read again (section 12). 2. Section 5, steps 1 to 5. 3. Tests 4.1 to 4.8, red runs logged. 4. Code in the order of
section 3. 5. Green per crate, fmt, clippy, the bridge. 6. Section 5, steps 6 to 9. 7. The game's checks. 8.
Documentation. 9. Registry: `links.code` (items 1 to 10 of section 3), `links.tests` (`crates/sim-core/tests/input.rs`,
the added folder's `drives.tsv`, `added.py`), `track tick T-2202 1` with that evidence, a log line per step, the
three-part handoff, `track check --no-git`.

## 10. The handoff's third part (Skipped), in plain words

The new controls have no key and no screen yet: each gets its key with the criterion that reads it (T-2204 to T-2208,
T-2212), and the controls page (T-2231) will list every action with its key and let the player change it; each
control's name is the name its action will take (section 2). Also there: the spec's Performance note to correct
(section 6), the snapshot's version raised with its layout unchanged, and any drive or check that another lane's
change touched (section 5, step 7).

## 11. Left out, and why

- No key, no menu, no game script, no instrument: a control gets its key with the criterion that reads it.
- Nothing reads a new control: no drivetrain, gearbox, ignition, starter or unit state, no event, nothing in
  `StateUpdate` or `Welcome`. T-2203 to T-2212 and T-2153 add their readers; none changes these fields.
- No change to the host, `sim-headless`, the examples or the other tests: they carry the input whole.
- No accessor such as `clutch_fraction()`: added by the criterion that reads it.
- No packed byte for the held controls (section 6).
- `driving-simulator/docs/architecture.md` and `driving-simulator/README.md`: no sentence becomes false (section 1);
  grepped again at the end.
- No file under `data/`: a scenario without the new keys is today's input, so no recorded drive is rewritten.
- `traffic_frames` and `traffic_pictures`: they need a window.

## 12. Read again before the first edit

The menu lane and the other drivers' lane may change files named here meanwhile: `codec.rs` (`PROTOCOL_VERSION`),
`godot-bridge/src/lib.rs` around `press`, `scenario.rs` whole, `lib.rs:35`, `convert.rs`, `InputFrame` and its
`presses`, the other three versions, the scenario list, the three pages, and a grep for full literals of `Input` and
`InputFrame` and for `Presses(`.

## 13. Performance, authorization, boundaries

- Performance: six bytes more an input at rest and ten at most, 60 a second, on the wire and in a replay
  (measured by 4.2 and 4.8); no new work in a tick.
- Authorization: no new surface. A client could already send any bits; the new fields are recorded and covered by
  the checksums of the checkpoint and the replay. A scenario's new keys are checked: unknown keys and lever names are
  refused by name, and the clutch is clamped as the pedals are.
- Boundaries: the change widens interfaces that already cross the modules (the input type, the wire's own types, the
  server's translation, scenario and checkpoint) and adds no dependency or module; the simulation and the wire keep
  separate types, translated by the server. It is the one widening the spec's Boundaries note names.

No question for the coordinator: every control's kind and default is in the spec.

## Changes since round 1

Adopted:

- The byte counts (disagreement): plan 1 said "up to 8 more"; the reviewer is right that it is 10 (clutch 3 bytes past
  16,383, presses 3 bytes from bit 14; `input.rs:61`, `SPEC-sim-vehicles.md:771`). The replay-size test
  (`replay.rs:413-441`) measures a whole replay with two snapshots and only defaulted new controls: it stays, as a
  measurement of its own (section 5, steps 5 and 8), and the input's cost comes from two new direct tests (4.2,
  4.8) at rest and at each encoding step. The spec's estimate is no longer left optional: section 6 makes its
  correction a required item of the stage message and the handoff.
- Independently varied flags, direct field assertions and pinned wire bits: tests 4.3 and 4.4 rewritten (one flag
  per case or entry, distinct pedal values, the wire's fields asserted against a list written in the test, `PRESS_BITS`
  row `i` pinned to bit `i`); 4.5 and 4.6 vary each control on its own.
- The traffic check (`game/tests/traffic.gd:23`, `TRAFFIC OK`) is added; the checks run one at a time.
- `added.py` is kept with the evidence in the new folder, and its README names it (section 5, step 4).
- The external change review (section 8) and the machine and date of every measurement (section 5, step 9).
- The risks: the manifest of every file under `crates/` and `data/` before and after replaces the two traffic files'
  hashes (section 5, steps 2 and 7); older replays refused after the change are kept apart from the checks' results
  (step 13); the inert-controls test says that a criterion removes only what it starts reading (4.7).
- Facts corrected: `Sim::step` also reads `reset` and `brake_fraction()` (`lib.rs:358`, `:419`); `tick` is a
  required key of an entry (`scenario.rs:49`); the exercise check presses P with no saved replay and accepts a refusal
  (`exercise.gd:131-132`); the game's README and the architecture page mention presses and versions
  (`driving-simulator/docs/architecture.md:45-46`, `:85`; `driving-simulator/README.md:28`) without a sentence this
  change makes false; `traffic.tscn` is a
  twelfth check without a screen.

Also new, from the coordinator's note of 2026-12-07: the names of the controls are the names of their future actions
(section 2), and the handoff's third part says in plain words that the controls have no key and no screen yet
(section 10).

Not adopted:

- Correcting the spec's Performance note in this lane: `project/specs/SPEC-sim-vehicles.md` is outside the files this
  lane may edit (the rules: nothing outside `driving-simulator/`, `docs/driving-simulator/` and the task's records),
  so section 6 hands the exact text to the planning session, which owns the spec.
- Packing the four flags into a byte: the reviewer does not require it, and plain fields keep `Input`, `InputFrame`
  and `Entry` one for one (section 6).
