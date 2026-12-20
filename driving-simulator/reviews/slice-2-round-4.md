# Slice 2, review round 4: verdicts and fixes

The answers to the fourth external review of slice 2. As before, the finding a test could decide was checked with a
test written from the reviewer's scenario before any change, and it failed on the code as reviewed (confirmed). F2
could not be decided by a test here and was checked by reading. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`, and `GODOT` is
`~/.local/share/driving-simulator/tools/godot --headless --path game --log-file "$PWD/local/logs/<name>.log"`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | low | confirmed and deferred (the same reason as round 3's F4, below) |

After the fix: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 114 tests (sim-core 74, sim-protocol
2, sim-server 38), the 15 recorded drives among them with their expected faults unchanged; `cargo clippy --workspace
--all-targets` has no warnings; `cargo fmt` is clean. After rebuilding the bridge, the six checks without a screen
pass (`PROGRESS.md` has their lines).

## F1. Additional turns before movement confirmation are still missed or judged late (medium)

Confirmed and fixed.

- Test: `every_turn_begun_while_moving_off_is_judged_at_its_own_beginning` in `crates/sim-core/src/judge_tests.rs`
  (with the helper `creep_turning`): `observe_turns` and `signal_turns`, the moving-off looks at tick 90, a creep
  at 0.07 m/s from tick 100, so the movement is confirmed at tick 357, and no side mirror or indicator before any
  turn. Case A is the reviewer's scenario, plus a third turn: right from tick 100 to 139, left from 200 to 239
  (over before the confirmation), right again from 300 on (still going). Case B: right from 100 to 139, then left
  from 300 on, still going at the confirmation. In both, the mirror and the indicator for the last turn come at tick
  320, after it began. Every turn must raise `ObservationTurning` and `SignalTurning` at the confirmation, dated at
  its own beginning: six faults in A, four in B.
- On the reviewed code: failed. A gave only the pair dated 100: the left turn was lost, and the second right turn
  was taken for the first one going on. B gave the pair dated 100 and `SignalTurning` dated 357: the left turn was
  judged at the confirmation, where the late mirror look counted.
- Change (`crates/sim-core/src/judge.rs`): one turn rule for every movement. The turn in progress now carries the
  tick it began (`Turn { side, since }`), and a turn begins whenever the car rolls forwards with the wheels past
  the turn angle, confirmed or not, judged at that moment by the mirror and the indicator. In the first 0.3 m from
  a standstill its faults wait in the judge (`held`, dated where each turn began). They are raised, after the
  movement's own faults, when the movement is confirmed, and dropped with it when it is not (the car stops, or
  turns round, short of 0.3 m). A turn still going that began in a dropped movement is void, so a later real
  move-off with the wheels still turned begins a new turn; a turn the car stopped in goes on, as before. The
  single note of round 3 (`TurnStart` in `Start`) is gone. Snapshots are checked for the new state: held faults
  only while a movement forwards waits for its confirmation, no tick after the snapshot's, finite places.
- Guard: `a_turn_in_a_movement_that_did_not_count_is_void_and_one_stopped_in_goes_on` (same file). With the
  wheels at 15° right throughout and no looks, the car rolls 0.05 m and stops, then moves off for real at tick 200,
  then stops in that turn and drives on at tick 400. Only the two faults dated 200 may be raised. It passes on the
  reviewed code too; it is there because the void rule above is new.

## F2. Direct validation still starts outside the permitted write boundary (low)

Confirmed by reading, and deferred, as in round 3 (F4).

- Read: `game/local_home.gd` moves `HOME` when a check's first script runs (lines 12–16), and Godot's start-up,
  which makes sure the game's user folder exists, comes before any script. `paths.tscn` reports it (`PATHS MOVED`,
  lines 17–30), and the reviewer agrees that the report is accurate. The reviewer's test needs Godot started with
  another `HOME`, which is the command this session was refused; the brief says not to try variants.
- Why deferred: no code of this project runs before Godot's start-up, so nothing in the project can contain it.
  Only a `HOME` set before Godot starts does, which is what `run.sh` does (the README's way to run every check),
  and running it needs an approval this session does not have. On this machine the user folder has existed since
  slice 1, so the start-up of this session's runs found it in place rather than creating it. I could not show that
  by listing the folder, because listing it was refused too. Nothing changed for F2 this round.
