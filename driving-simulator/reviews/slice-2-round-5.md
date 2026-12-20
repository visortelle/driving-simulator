# Slice 2, review round 5: verdicts and fixes

The answers to the fifth external review of slice 2. F1 was checked with a test from the reviewer's scenario,
written before any change; it failed on the code as reviewed (confirmed). F2 was decided by the round-4 run and a
read. With the owner's permission given for this round, every Godot check now ran through `./run.sh` (from the
project folder, its arguments only), so Godot's home was in `local/` from its start. Commands run from
`driving-simulator/`; `NIX` is `nix develop .. --command`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | low | confirmed and fixed: the checks run through `run.sh`, and a check started any other way fails |

After the fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 115 tests (sim-core 74, sim-protocol
2, sim-server 39), the 15 recorded drives among them with their expected faults unchanged; `cargo clippy --workspace
--all-targets` has no warnings; `cargo fmt` is clean. Through `./run.sh`, the seven checks without a screen pass:
`PATHS OK` (the four folders under `local/godot-home/`), `SMOKE OK`, `DRAWING OK`, `EXERCISE OK`, `STOP SIGN OK`,
`EXERCISE CHANGE OK` and the new `REWIND FINISH OK` (`PROGRESS.md` has their lines).

## F1. A queued finish event can pause a newly rewound replay (medium)

Confirmed and fixed.

- Test: a new check without a screen, `game/tests/rewind_finish.tscn`, the reviewer's scenario through the real
  bridge and server. In "bay parking forwards" the car moves off, stops and goes into P, which finishes the
  exercise, while `main._process` is off so the game takes no events. Case A: the check polls the bridge until it
  has read the finish (its `Finished` waiting, not taken), then plays the drive back from 2 s before it, or from the
  attempt's start if that is later. Case B: it plays back before the bridge reads the finish, and polls only after
  that, so the finish and the rewind's answer come in one batch. Each time, once the rewind's state has arrived,
  the game takes events again; 20 frames later the list must be closed and the replay must have run on. Then the
  replay must reach the finish again and the list must open for that finish, which also shows, in case B, that the
  finish was in the recording before the rewind.
- On the reviewed code: failed in case A, `REWIND FINISH FAIL case A: played from -13, 20 frames on at tick 1, list
  open`. The `Finished` held from before the rewind opened the list and paused the replay at its first tick.
  ("-13" was the check's own slip, a start before the attempt; it now starts at the attempt's start at the
  earliest, as the game does. The bridge had played from 0.)
- Change: a jump in time is now marked on the wire. `StateUpdate::jumps` (protocol version 3) carries how many
  jumps in time the server had handled on the connection, done or refused; `Control::is_jump` says which controls
  count (a restored checkpoint, a replay, playing from a tick, a take-over), so both sides count the same ones
  (`crates/sim-protocol/src/lib.rs`). The host counts each before trying it and stamps the count on every update
  (`crates/sim-server/src/host.rs`). The bridge counts the jumps it asks for. Asking drops the events it holds, and
  it ignores updates with a lower count, which the server sent before it handled the jump: their state and their
  events belong to the timeline the jump replaced (`crates/godot-bridge/src/lib.rs`, `send` and `accept`). Starting
  another exercise resets the count with the rest. A server test pins the count down:
  `every_update_counts_the_jumps_in_time_handled_before_it_done_or_refused` in `crates/sim-server/tests/replay.rs`
  (a replay, a damaged replay refused, playing from a tick, a take-over: 1, 2, 3, 4; pause and resume do not
  count). Now `REWIND FINISH OK case A: played from 0, 20 frames on at tick 20, list closed, the replay finished
  again at 106 and the list opened; case B: played from 0, 20 frames on at tick 25, list closed, the replay finished
  again at 107 and the list opened`.
- Also corrected while in that file: the protocol's note on a fault's tick still said "the tick of the state at
  which it was raised"; since round 2 it is when the fault happened (the start of the movement for moving off,
  reversing and turns in the first 0.3 m).

## F2. Direct validation still starts outside the permitted write boundary (low)

Confirmed and fixed.

- Confirmed: round 4's `paths.tscn`, started directly, printed `PATHS MOVED …; Godot started with its user folder
  at ~/Library/Application Support/Godot/app_userdata/Driving Simulator, outside local/` and exited 0. A direct
  start's own start-up used the real home, as `game/local_home.gd` (lines 12–16, which moved `HOME` only from the
  first script on) and my earlier answers said.
- Fixed in two ways. First, the validation: this round every check ran through `./run.sh`, exactly as the owner
  allowed (no variable in front; the log paths written out in full), and `paths.tscn` prints `PATHS OK` with all
  four of Godot's folders under `local/godot-home/`. `run.sh` also ran Godot's import after scripts changed, with its
  home in `local/` as well; that import added `.uid` files (Godot's resource ids) next to the new scripts in
  `game/`. Second, the checks enforce it. `game/local_home.gd` no longer moves `HOME` from inside, the stopgap of
  round 2 for want of `run.sh`; it tells whether Godot's folders are in `local/`, and every check, `paths.tscn`
  included, fails at once when they are not ("started without run.sh: …"). An `OK` from any check therefore means
  its Godot ran inside the folder from the start. I did not start Godot directly again to show the refusal, since
  that start would itself use the real home. The round-4 line above shows what a direct start sees, and
  `LocalHome.inside()` is false for it.
- The README and `docs/architecture.md` now describe it this way, and `game/tests/drawing.gd` no longer shows a
  direct start in its header. Runs with a window (the game, the screenshots) go through `run.sh` too; this round
  needed none, since nothing visible changed.
