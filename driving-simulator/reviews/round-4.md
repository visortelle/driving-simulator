# Review round 4: verdicts and fixes

The answers to the fourth external review of slice 1 (Codex gpt-6-astra, effort max). Each finding was checked
with the reviewer's own scenario as a test, written before the fix: on the code as reviewed it failed
(confirmed); after the fix it passes. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed |

Both concern the server's checkpoint; the fix gives it its own format (`crates/sim-server/src/checkpoint.rs`).

After the fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 75 tests (sim-core 42,
sim-protocol 2, sim-server 31); `cargo clippy --workspace --all-targets` has no warnings; `cargo fmt` is clean.
After rebuilding the bridge, the headless Godot tests print `SMOKE OK moved 14.21 m forward, …; replay at tick 29
of 174, 0.30 m from the start; after the take-over replay_end -1`, `DRAWING OK 30.0 frames per second, worst lag
0.62 m, 0 of 90 frames without movement` and `PATHS OK` (all exit 0).

## F1. Restoring a running checkpoint discards its tick timing (medium)

Confirmed and fixed.

- Test: `a_checkpoint_of_a_running_host_keeps_its_tick_timing` in `crates/sim-server/tests/server.rs`: the
  reviewer's scenario. A real-time host gets full throttle, is advanced to 0 and 20 ms (tick 1) and gives a
  checkpoint; a fresh host restores it; both are advanced to 20 and 34 ms, get the same released-pedal frame,
  are advanced to 37 ms, and must be at tick 2 in equal states.
- On the reviewed code: failed. The original ran its second tick at 34 ms with throttle; the restored host,
  whose schedule had restarted at 20 ms, ran it at 37 ms with released pedals.
- Change: the checkpoint now carries the real-time schedule (the instant on the host's clock at which a tick
  was due, and that tick), and Restore adopts it, so on the same clock the next ticks fall due at the same
  instants. Carrying clock instants needs a guard for checkpoints restored on another clock (another process):
  the host now follows a schedule only while it fits the simulation at the current reading (`fitting_schedule`
  in `crates/sim-server/src/host.rs`): readings not earlier than its start, the schedule not behind the
  simulation's tick, and at most 6 ticks overdue; otherwise ticks start afresh from now, as after a stall
  (which is the same rule as before, now written once for both `advance_to` and `next_tick_in`). New test
  `a_checkpoint_from_another_clock_starts_its_ticks_afresh` (same file): a checkpoint taken at about 1000 s
  of one clock, restored by a host whose clock reads from 0 ms, ticks at once at the normal rate (60 ticks in a
  second) instead of waiting for 1000 s. The guard also means a damaged schedule cannot stall, burst or
  overflow: the schedule's tick must not exceed the simulation's, which is itself within `MAX_TICK`.

## F2. Checkpoint controls are outside the corruption checksum (medium)

Confirmed and fixed.

- Test: `a_damaged_checkpoint_is_refused_including_its_controls` in `crates/sim-server/tests/server.rs`: the
  reviewer's scenario. A lockstep checkpoint at tick 50 with no pending reset, bit 0 of its final byte flipped
  (on the reviewed code that byte was the pending-reset flag), then Restore; it must be refused, the state
  kept, and the next frame must bring no reset.
- On the reviewed code: failed; the damaged checkpoint was accepted (a `State` answer).
- Change: checkpoints have their own format, like snapshots and replays: magic `DCHK`, a format version, an
  FNV-1a 64 checksum of the whole body (snapshot, held controls, pending reset and schedule), then the body in
  postcard. A damaged byte anywhere is refused before anything is used; unit test
  `checkpoint::tests::a_checkpoint_round_trips_and_any_damaged_byte_is_refused` flips every byte of a checkpoint
  in turn and checks each is refused, and that a cut one is refused. sim-core now exports its `fnv1a64` so the
  project keeps one stable hash; sim-server takes postcard (pinned) directly.
