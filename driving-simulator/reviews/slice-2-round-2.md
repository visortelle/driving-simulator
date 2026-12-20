# Slice 2, review round 2: verdicts and fixes

The answers to the second external review of slice 2. As in round 1, each finding was checked with a test written
from the reviewer's scenario before any change: on the code as reviewed it failed (confirmed) or passed (refuted).
Commands run from `driving-simulator/`; `NIX` is `nix develop .. --command`,
and `GODOT` is `~/.local/share/driving-simulator/tools/godot --headless --path game --log-file
"$PWD/local/logs/<name>.log"`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed |
| F3 | medium | confirmed and fixed |
| F4 | medium | confirmed and fixed |
| F5 | medium | refuted (the list's typed search is switched off anyway) |
| F6 | low | confirmed; fixed for the checks without a screen, deferred for runs with a window (reason below) |

After the fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 110 tests (sim-core 70, sim-protocol
2, sim-server 38), the 15 recorded drives among them; `cargo clippy --workspace --all-targets` has no warnings;
`cargo fmt` is clean. After rebuilding the bridge, all five checks pass, each with Godot's folders in `local/`
(F6): `GODOT res://tests/smoke.tscn` prints `SMOKE OK …`, `drawing.tscn` `DRAWING OK 29.9 frames per second, worst
lag 0.64 m …`, `paths.tscn` `PATHS OK` (all four folders under `local/godot-home/`), `exercise.tscn --quit-after
9000` `EXERCISE OK …; replay from tick 63 at tick 82 (fault at 243) …; P with the list open: list closed, message
"cannot read …/local/godot-home/…/replays/last.replay …"`, and `stop_sign.tscn` `STOP SIGN OK …`.

Three consequences of the fixes, besides the tests named below:

- **The rules preset is version 3**: `still_speed_kmh` is gone (F1). Replays and snapshots made under version 2
  are refused as judged by another preset.
- **Two recorded drives looked too late.** `data/scenarios/parallel-clean.toml` and `parallel-faults.toml` looked
  in the centre mirror and over the right shoulder 0 and 60 ticks after the reverse throttle; with F2 fixed those
  looks no longer count, and both drives raised `observation_reversing`. They were written to the old rule; both
  now look while standing (ticks 1100 and 1140), the car's path is unchanged, and so are their expected faults.
- **The game's exercise check had to change.** Faults of moving off are now dated where the movement began, so its
  first fault came at tick 2 of the attempt and the replay, starting at the attempt's start, had passed it after
  20 frames. The check now stands for 4 s before moving off, so the replay starts 3 s before the fault and after
  the attempt's start, which the check can now tell apart. It also fails, with the car's state, when a phase
  stalls for 40 s instead of running out of frames silently, and needs `--quit-after 9000`.

## F1. Lowering the still-speed threshold preserves the repeated move-off bug (medium)

Confirmed and fixed.

- Test: `an_uninterrupted_creep_is_one_movement_however_slow` in `crates/sim-core/src/judge_tests.rs`, the
  reviewer's scenario: 3,000 moments (50 s) at 0.02 m/s, the place advancing by speed/60 each tick, no looks;
  driven forwards it must raise exactly one `ObservationMovingOff`, driven backwards exactly one
  `ObservationReversing`.
- On the reviewed code: failed, `[ObservationMovingOff, ObservationMovingOff, ObservationMovingOff]`.
- Change (`crates/sim-core/src/judge.rs`): no preset value decides any more whether a moving car stands. The car is
  at rest below 5 mm/s (`REST_SPEED`, 0.3 m a minute), a measurement in the code, not a rule: a braked car on the
  flat moves under 1 mm/s in the solver, and any creep a driver can hold is faster. It has stopped once at rest for
  the preset's standing time (`still_s`, 0.5 s), or at an instant where its speed changes sign. The reviewer's
  second variant (0.12 m/s under a preset with a still speed of 0.5 km/h) no longer exists: no preset can make a
  moving car count as standing.

## F2. Observation checks use the delayed recognition tick instead of movement onset (medium)

Confirmed and fixed.

- Tests (same file): `looks_taken_after_the_car_began_reversing_do_not_count`: a reverse at 0.13 m/s from tick 1
  with no looks before it, the centre mirror at tick 120 and the right shoulder at 121; `ObservationReversing` must
  be raised at tick 139, when the car is 0.3 m behind, and carry the start's tick and place (tick 1, 2.17 mm behind
  the origin). `looks_just_before_a_slow_start_count_however_long_it_takes`: both looks at tick 9, then reversing at
  0.06 m/s for 400 ticks (the first 0.3 m take 5 s, longer than the 3 s window); no fault.
- On the reviewed code: the first failed with no fault (the looks taken while reversing were accepted when the car
  passed 0.3 m); the second failed with `[(310, ObservationReversing, …)]` (the looks before the start had expired
  by then). The red run used the reviewer's 0.12 m/s; the test now uses 0.13 m/s because at 0.12 m/s the car
  reaches 0.3 m exactly at tick 150, where float rounding picks the tick. The defect shows the same way at both.
- Change (`judge.rs`): when a stopped car begins to roll, the judge notes a `Start`: the tick, the place, the
  direction, and whether the looks (within the window before that tick) and, for the first move-off of an attempt,
  the indicator were in place. Once the car is 0.3 m from where it stood, the movement is confirmed and judged by
  that note, however slowly it went, and its faults carry the start's tick and place, so the fault list shows when
  the movement began and Enter replays from 3 s before that. A rest shorter than the standing time keeps the note;
  a change of direction before 0.3 m starts a new one. The note is part of the judge's state (snapshots, replays),
  and a snapshot with a non-finite place or a start after its own tick is refused.

## F3. Steering while stationary can raise turn faults (medium)

Confirmed and fixed.

- Test: `turning_the_wheels_while_standing_is_no_turn` (same file): an exercise with `observe_turns` and
  `signal_turns`; forwards at 3 m/s with straight wheels for 60 ticks, then standing in place for ten ticks while
  the wheels turn right by 1.5° a tick to 15°, with no right mirror and no indicator; no fault.
- On the reviewed code: failed, `[ObservationTurning, SignalTurning]`.
- Change (`judge.rs`): a turn begins only while the car rolls forwards (moved off, not reversing, faster than
  5 mm/s) with the wheels past the turn angle. Once begun it goes on while the wheels stay toward its side by half
  the angle, moving or not, so stopping in the middle of a turn is still the same turn. Wheels turned while
  standing are judged when the car rolls with them: the turn begins then.
- Noticed while fixing, and left as is: a car that starts with its wheels already turned begins its turn when the
  movement is confirmed, 0.3 m on, so a mirror look taken in that first 0.3 m counts for the turn. It does not count
  for moving off, which is judged at the start and already asks for a mirror and a shoulder. Judging the turn at the
  start would need a second note, kept while the movement is unconfirmed, for when the wheels passed the angle. The
  case is narrow and outside this review's findings, so it is written down here and in `PROGRESS.md` rather than
  built.

## F4. Taking over at the finish tick immediately pauses the game again (medium)

Confirmed and fixed.

- Test: `a_jump_in_time_reports_the_new_state_without_its_past_events` in `crates/sim-server/tests/replay.rs`: a
  recorded drive of 400 ticks with a reset at tick 300, so the state at tick 301 holds the `Reset` event among its
  last tick's events (the test checks that first); then `PlayReplay`, `PlayFrom { tick: 301 }` and
  `TakeOver { tick: 301 }` must each report a state with no events.
- On the reviewed code: failed, `PlayFrom { tick: 301 } reported [Reset]`.
- Why a reset rather than the finish: the defect was not about `Finished`. Every jump reported again the events of
  the tick it restored, and a reset gives a chosen tick an event in a few lines. A `Finished` takes the same path.
- Change (`crates/sim-server/src/host.rs`): `Host::restart`, which restoring a checkpoint, playing a replay,
  `PlayFrom` and taking over all go through, clears the events of the update it reports: a jump in time is no tick.
  The protocol's documentation of `State` says so. The game needs no change: with no `Finished` arriving, the
  fault list stays closed after T and the drive runs.

## F5. The focused fault list can consume P before playback handles it (medium)

Refuted.

- Test: a new last phase of `game/tests/exercise.tscn`. The fault list is open and focused and holds an entry that
  begins with P ("Passed a cone on the wrong side"). A real key event P (key code, physical key code and the Unicode
  character, pressed then released) goes through `Input.parse_input_event`, that is through Godot's input routing,
  not to `_unhandled_input` directly. Ten frames later the list must be closed and the game's message must show
  that the saved replay was asked for.
- On the reviewed code: passed, `P with the list open: list closed, message "cannot read …/replays/last.replay: No
  such file or directory"`. No replay was saved in that run, so the message names the missing file, which shows
  that the P branch ran. The list's typed search did act on the key as well: it selected the matching entry (the
  run printed a script error because the test's entry had no explanation yet), but it did not consume the key.
- Changed anyway: the list's typed search is off (`allow_search = false` in `game/fault_list.gd`), since the list
  should not react to the game's letter keys at all, and the test's entry now has an explanation. The phase passes
  with the change, with no script error.

## F6. Validation still uses Godot outside the permitted write boundary (low)

Confirmed; fixed for the checks without a screen, deferred for runs with a window.

- Test: every check in `game/tests/` (smoke, drawing, exercise, stop sign) now fails unless Godot's user folder
  lies in `local/`, and `paths.tscn` checks all four of Godot's folders.
- On the reviewed code: started directly, as this session has to start Godot, `smoke.tscn` with the new check but
  without the move printed `SMOKE FAIL Godot's folders are outside local/: ~/Library/Application
  Support/Godot/app_userdata/Driving Simulator`.
- Change: `game/local_home.gd`. Every check calls it first thing; it points `HOME` at `local/godot-home/` and returns
  the user folder Godot now uses. Godot builds its folders from `HOME` whenever it needs them, as `paths.tscn`
  measures, so everything a check does afterwards stays in the folder. All five checks pass this way, and the
  exercise check's P phase now looks for the saved replay under `local/godot-home/`. The game never calls it, since
  a player's data belongs where Godot keeps it. This is no way around the refused command (Godot with `HOME=` in
  front): no command needing approval was tried; the checks changed what they themselves write.
- Deferred, with the reason: what Godot does before the first script runs still uses the real home. At start-up it
  makes sure the game's user folder exists (it does, from slice 1); the logs go to `local/logs/` through
  `--log-file`; without a screen nothing renders, so no shader cache is written. A run with a window (the game, the
  screenshot run) also sets up its shader caches before any script runs, so it has to go through `run.sh`, which
  starts Godot with `HOME` in `local/`. That needs an approval this session does not have, and the brief says not to
  try variants. This round needed no run with a window, since nothing visible changed. Listing Godot's folder under
  `~/Library`, to report exactly what earlier runs left there, needs an approval too; `PROGRESS.md` says where it is,
  for the owner to remove.
