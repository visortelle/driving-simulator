# Slice 2, review round 3: verdicts and fixes

The answers to the third external review of slice 2. As before, each finding was checked with a test written from
the reviewer's scenario before any change; on the code as reviewed it failed (confirmed). F4 could not be decided
by a test here and was checked by reading. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`, and `GODOT` is
`~/.local/share/driving-simulator/tools/godot --headless --path game --log-file "$PWD/local/logs/<name>.log"`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed |
| F3 | medium | confirmed and fixed |
| F4 | low | confirmed and deferred (reason below); `paths.tscn` now says whether Godot started inside `local/` |

After the fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 112 tests (sim-core 72, sim-protocol
2, sim-server 38), the 15 recorded drives among them with their expected faults unchanged; `cargo clippy --workspace
--all-targets` has no warnings; `cargo fmt` is clean. After rebuilding the bridge, the six checks without a screen
pass, see `PROGRESS.md` for their lines: smoke, drawing, paths (`PATHS MOVED`, see F4), exercise, stop sign, and the
new `exercise_change.tscn` (F3).

## F1. An unconfirmed direction change retains the wrong distance origin (medium)

Confirmed and fixed.

- Test: `turning_round_before_the_move_distance_measures_the_new_movement_from_there` in
  `crates/sim-core/src/judge_tests.rs`, the reviewer's scenario: 50 ticks forwards at 0.24 m/s (0.2 m), one tick
  at rest, 100 ticks backwards at 0.24 m/s (0.4 m), 30 ticks at rest, no looks. Exactly one
  `ObservationReversing` must be raised, dated and placed where the car began to reverse (tick 52).
- On the reviewed code: failed, no fault at all (`left: []`): every place stayed within 0.3 m of where the car
  first stood, and the rest at the end dropped the pending start.
- Change (`crates/sim-core/src/judge.rs`): a movement is confirmed once the car is the move distance from where it
  stood or from where this movement began (the place in its `Start`, which a turn-round replaces). I first measured
  only from where the car turned round, as the finding suggests, but that would let a car inch forwards for ever
  without being judged (0.25 m on, a little back, 0.25 m on, …), since no single movement reaches 0.3 m. The test's
  second case guards that: 0.245 m forwards, 0.021 m back, forwards again must raise one `ObservationMovingOff`,
  judged at the last start (tick 77), once the car is 0.3 m from where it stood. That case passes on the reviewed
  code too; it is there so that the fix cannot trade one hole for another.

## F2. Pull-away turns still judge observations and signals too late (medium)

Confirmed and fixed. (This is the gap I recorded as left open in round 2.)

- Test: `a_turn_begun_while_moving_off_is_judged_at_its_beginning` (same file): `observe_turns` and
  `signal_turns`; the wheels at 15° right throughout; the moving-off looks at tick 90; the car creeps off at
  0.07 m/s at tick 100, so the movement is confirmed at tick 357. Two cases. Late: the right mirror and the right
  indicator only at tick 200; `ObservationTurning` and `SignalTurning` must be raised, dated at tick 100. In time:
  the right mirror at tick 90 and the indicator on since tick 20; no fault, although both are long past by 357.
  (0.07 m/s rather than the suggested 0.06 m/s, so that 0.3 m is not reached exactly on a tick.)
- On the reviewed code: failed both ways, `left: ([], [(357, ObservationTurning, 357)])`: the late actions were
  accepted, and the look in time had expired by the time the turn was judged.
- Change (`judge.rs`): a turn that begins while the car rolls forwards in its first 0.3 m (the wheels past the turn
  angle) is noted in the movement's `Start`: its side, tick and place, and whether the mirror and the indicator it
  needs were in place at that moment (`TurnStart`). When the movement is confirmed its faults are raised, dated
  there, and the turn is then in progress; when the movement is dropped (the car stops, or turns round) the note
  goes with it, so a car settling forwards with turned wheels does not begin a turn that a real move-off would
  then not judge. A car that stopped in a turn and drives on with the wheels still turned stays in that turn, as
  before. Turns begun after the movement is confirmed are judged as before, at their beginning. The note is part of
  the judge's state and checked when a snapshot is loaded (finite place, no tick after the snapshot's).
- What remains: only the first turn of those 0.3 m is noted. A second one there (the wheels turned one way, back,
  then the other way within 0.3 m of travel) is judged only if the wheels are still turned that way when the
  movement is confirmed, and as of that moment. Written down in `docs/architecture.md` (What is left open).

## F3. Changing exercises carries pending switches into the new simulation (medium)

Confirmed and fixed.

- Test: a new check without a screen, `game/tests/exercise_change.tscn`, through the real bridge and server. In
  the first exercise, with the brake held, the car is reset; the bridge reads the reset's update, so its `Reset`
  event waits, not yet taken. Then D and the lights are pressed and another exercise starts before the next input
  frame goes out. After 30 frames the new car must be in P with the lights off, and no event of the first exercise
  may be left for the game. The event part goes beyond the finding: it is the same defect, and a `Finished` left
  over would open the fault list in the new exercise.
- On the reviewed code: failed, `EXERCISE CHANGE FAIL the new exercise at tick 29: selector D, lights dipped;
  events left from the first: ["Reset"]`.
- Change (`crates/godot-bridge/src/lib.rs`): `stop()`, which starting an exercise calls first, also drops the
  welcome, the events not yet taken and the presses not yet sent. Now `EXERCISE CHANGE OK the new exercise at tick
  29: selector P, lights off; events left from the first: []`.

## F4. The headless path fix still happens after startup writes (low)

Confirmed by reading, and deferred.

- Why no test: the reviewer's test starts Godot with another `HOME`, which is the command this session was refused
  (`HOME=` in front of Godot); the brief says not to try variants. Read instead: `game/local_home.gd` sets `HOME`
  when a check's first script runs (lines 12–16), and Godot's start-up comes before any script. As my round-2
  answer already said, it makes sure the game's user folder exists then, creating it if it is missing. The
  reviewed `paths.gd` checked the folders only after the move (its lines 13–19), so its `PATHS OK` said nothing
  about the start-up.
- Changed: `paths.tscn` now notes the user folder Godot started with, before the move. It prints `PATHS OK` only
  when Godot's folders were in `local/` from the start (through `run.sh`); `PATHS MOVED …; Godot started with its
  user folder at …, outside local/` when Godot was started directly and the move worked; `PATHS FAIL` when the
  move did not work. Started directly here, it prints `PATHS MOVED` with `~/Library/Application
  Support/Godot/app_userdata/Driving Simulator` as the start-up folder. The README no longer offers direct starts
  as an equal way to run the checks: it says to start everything through `run.sh`, and what a direct start
  writes under `~/Library` (the user folder if missing, the log without `--log-file`, shader caches with a window).
- Why deferred: no code of this project runs before Godot's start-up, so only a `HOME` set before Godot starts
  keeps the start-up inside the folder. That is what `run.sh` does, and running it (or `HOME=` in front of Godot)
  needs an approval this session does not have. On this machine the user folder has existed since slice 1, so
  this session's direct starts made it exist rather than created it. I could not list it to show that: listing it
  was refused as well.
