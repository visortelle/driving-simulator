# Slice 2, review round 1: verdicts and fixes

The answers to the first external review of slice 2 (Codex gpt-6-astra, effort max). Each finding was checked with
a test written from the reviewer's scenario before any change: on the code as reviewed it failed (confirmed); after
the fix it passes. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`, and `GODOT` is
`~/.local/share/driving-simulator/tools/godot --headless --path game --log-file "$PWD/local/logs/<name>.log"`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed |
| F3 | medium | confirmed and fixed |
| F4 | medium | confirmed and fixed |
| F5 | medium | confirmed and fixed |
| F6 | medium | confirmed and fixed |
| F7 | medium | confirmed and fixed |
| F8 | low | confirmed and fixed |
| F9 | low | confirmed and deferred (reason below) |

After the fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 105 tests (sim-core 66, sim-protocol
2, sim-server 37), the 15 recorded drives among them with their expected faults unchanged; `cargo clippy --workspace
--all-targets` has no warnings; `cargo fmt` is clean. After rebuilding the bridge: `GODOT res://tests/smoke.tscn`
prints `SMOKE OK …`, `drawing.tscn` `DRAWING OK 30.0 frames per second, worst lag 0.66 m …`, `paths.tscn` `PATHS OK`,
`exercise.tscn` `EXERCISE OK …; restarted with the list open: attempt from tick 29 (was 0), 0 faults, list closed`,
and the new `stop_sign.tscn` `STOP SIGN OK STOP shown at tick 463 with 1 faults; replaying at tick 9: signal -1, STOP
false; the replay reached the signal at 463: STOP true`.

The rules preset's values changed (F1), so `data/rules/presets/default.toml` is now version 2; replays and
snapshots recorded with version 1 are refused as from another preset.

## F1. Continuous creeping repeatedly counts as moving off (medium)

Confirmed and fixed.

- Test: `an_uninterrupted_slow_creep_moves_off_or_reverses_once` in `crates/sim-core/src/judge_tests.rs`, the
  reviewer's scenario: 600 moments at 0.12 m/s (0.43 km/h), forwards and then backwards, no looks; exactly one
  `ObservationMovingOff`, then exactly one `ObservationReversing`.
- On the reviewed code: failed, three move-offs in 10 s (0.12 m/s was below the 0.5 km/h still speed, so the car
  counted as standing every half second and moved off again every 0.3 m).
- Change: the still speed means standing still, so the preset's `still_speed_kmh` is now 0.1 km/h: below it a car
  moves less than 1.4 cm in the half second that makes a stop. A creep at any practical speed is now one move-off.
  A slower "creep" counts as standing by definition, and this car cannot hold one anyway: its rolling resistance
  stops it unless the accelerator outweighs it, and then it gathers speed. Lowering the speed exposed a second
  defect, caught by the recorded drives: a braked car's centre settles back at about 0.1 m/s for a few ticks, which
  then counted as starting to reverse. A change of direction now counts as a momentary stop where it happens, so
  reversing needs the same 0.3 m from there as from any stop (`judge.rs`, the motion rule). New test
  `a_braked_car_settling_back_does_not_reverse_but_turning_round_does`. The earlier test
  `creeping_or_hovering_at_the_still_speed_…` keeps its meaning with a dip at 0.02 m/s.

## F2. Stopping distance measures displacement rather than distance travelled (medium)

Confirmed and fixed.

- Test: `the_stopping_distance_is_the_path_travelled_after_the_signal` (same file): after the signal and a prompt
  brake, the car follows three quarters of a 6 m circle (28.3 m of path, ending 12 m from where the signal came);
  `LongStoppingDistance` must be raised at tick 171, the tick the path passes 20 m.
- On the reviewed code: failed, no fault (the straight line never exceeded 12 m).
- Change: the signalled phase keeps the distance travelled, summed tick by tick from the car's centre, and the
  limit applies to it; the fault is raised at the tick the sum passes the limit.

## F3. Rewinding does not restore the STOP display (medium)

Confirmed and fixed.

- Test: the new `game/tests/stop_sign.tscn` (`stop_sign.gd`), the reviewer's scenario through the real bridge and
  server: in the emergency stop, moving off with no look (an early fault), holding above 40 km/h until STOP
  appears, opening the fault list during the drive and choosing the early fault. During the replay before the
  signal STOP must be hidden; when the replay reaches the signal it must show.
- On the reviewed code: failed, `replaying at tick 9: signal -1, STOP true`.
- Change: STOP is no longer switched by events. Every frame it shows when the state on screen has the signal and
  no finish (`main.gd`: `_stop_sign.visible = sim.stop_signal_at() >= 0 and sim.finished_at() < 0`), so a replay or
  take-over that jumps in time shows it exactly when it applies.

## F4. Restart and saved playback remain paused behind the fault list (medium)

Confirmed and fixed.

- Test: a new last phase of `game/tests/exercise.tscn`: after the take-over, Tab opens the list (the drive pauses),
  then the restart action; within 30 frames a new attempt must have started with no faults and the list closed.
- On the reviewed code: failed, `attempt from tick 0 (was 0), 0 faults, list open` (the reset waited for a live
  tick that the paused host never ran).
- Change: restart, playing the saved replay and taking over now close the fault list first, which resumes the
  drive (`main.gd`, `_unhandled_input`). Playing the saved replay (P) shares that path but has no test of its own:
  the test would have to write a replay into Godot's user folder, outside this folder.

## F5. Braking on the first overdue tick suppresses the reaction fault (medium)

Confirmed and fixed.

- Test: `a_first_brake_after_the_reaction_limit_is_a_slow_reaction` (sim-core `judge_tests.rs`): signal at tick 70
  and a 60-tick limit. A first brake at tick 130 is clean; a first brake at tick 131 raises exactly
  `SlowReaction` at 131.
- On the reviewed code: failed, braking at 131 raised nothing.
- Change: the deadline is checked before the tick's brake is counted.

## F6. Hazard time counts toward the directional signal minimum (medium)

Confirmed and fixed.

- Test: `time_under_the_hazard_lights_does_not_count_as_signalling` (same file), the reviewer's scenario: the left
  indicator and the hazard lights on at tick 0, the hazard lights off at tick 180. `signalling(Left, 180)` must be
  0 and 60 ticks later 60, and a move-off at tick 181 must raise `SignalMovingOff`.
- On the reviewed code: failed, `signalling(Left, 180)` was 180.
- Change: when the hazard lights go off with an indicator on, its time restarts there (`controls.rs`): from that
  tick it shows its side, flashing anew, and counts toward the minimum.

## F7. Stopping before the emergency signal completes a clean exercise (medium)

Confirmed and fixed.

- Test: `stopping_before_the_signal_neither_signals_nor_finishes` (same file), the reviewer's scenario: a 3 s
  delay, 40 km/h reached at tick 10, full brake from tick 20, standing still; by tick 600 there must be no signal
  and no finish.
- On the reviewed code: failed, the signal came at tick 190 and the exercise was finished at once.
- Change: before the signal, dropping below the target speed calls it off; it comes a newly drawn delay after the
  car is back at the target speed (`judge.rs`, the armed phase). So the signal always finds the car at least at the
  target speed, and the exercise is done only by the stop that answers it. The goal text says so: "reach 40 km/h
  and keep at least that speed … slowing down before STOP calls it off". The recorded emergency-stop drives hold
  41 to 43 km/h, so their signal and faults are unchanged.

## F8. The cone-missed explanation can describe something that never happened (low)

Confirmed by reading `data/text/texts.csv` (no test can judge a sentence) and fixed: the judge compares each cone
with its own prescribed side, so the explanation now says "Each cone of the slalom has its side (keep the first on
your right, the next on your left, and so on), and the car passed this one on the other side". That holds for the
first cone too. `tests/texts.rs` still checks every kind has its texts and no text mentions exams, licences or
lessons.

## F9. Slice 2 validation wrote outside the permitted folder (low)

Confirmed and deferred.

- What happened: Godot was started directly for the checks (PROGRESS says so), because starting it with `HOME=` in
  front, as `run.sh` does, needs an approval this session does not have, and the brief says not to try variants of a
  refused command. Started directly, Godot uses its folders under `~/Library`. The headless test scenes write their
  logs (`--log-file`) and replays into `local/` and compile no shaders. The windowed screenshot runs, which do
  render, can have added shader and pipeline caches to `~/Library/Application Support/Godot/app_userdata/Driving
  Simulator/`, a folder that already existed from slice 1. This round listed that folder to report exactly what is
  in it, and the listing too needs an approval the session does not have.
- Why not fixed: the only way within the brief is to run Godot through `run.sh` (Godot's home in `local/`). Making
  the game move its own data folder would also move a player's data, which is wrong for the game. The fix is
  procedural: run the checks with `./run.sh …` (README lists them), which needs the owner's approval for this
  session or a run by the owner. The files left under `~/Library` by both slices are for the owner to remove;
  `PROGRESS.md` lists where.
