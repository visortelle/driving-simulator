# Review round 3: verdicts and fixes

The answers to the third external review of slice 1 (Codex gpt-6-astra, effort max). Each finding was checked
with the reviewer's own scenario as a test, written before the fix: on the code as reviewed it failed
(confirmed); after the fix it passes. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed |
| F2 | medium | confirmed and fixed (the interface that allowed it is removed) |
| F3 | medium | confirmed and fixed |

F1 and F2 share one fix: a checkpoint is now the server's, holding the simulation's snapshot and every control the
server has accepted for the coming ticks, and the reset request that round 2 had moved into the simulation went
back to the server.

After all fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 71 tests (sim-core 42,
sim-protocol 2, sim-server 27); `cargo clippy --workspace --all-targets` has no warnings; `cargo fmt` is clean.
After rebuilding the bridge, the headless Godot tests print `SMOKE OK moved 14.21 m forward, …; replay at tick 29
of 175, 0.30 m from the start; after the take-over replay_end -1`, `DRAWING OK 30.0 frames per second, worst lag
0.65 m, 0 of 90 frames without movement` and `PATHS OK` (all exit 0).

## F1. Real-time checkpoints still omit the accepted held input (medium)

Confirmed and fixed. I had argued in round 2 that the held input need not be checkpointed; the reviewer's point
stands: with identical clock readings the divergence is deterministic, and the protocol holds an input until
another arrives.

- Test: `a_checkpoint_holds_the_controls_a_real_time_host_was_holding` in `crates/sim-server/tests/server.rs`:
  the reviewer's scenario. A real-time host at tick 0 receives full throttle (with some steering) and gives a
  checkpoint; a fresh real-time host (another seed) restores it; both are advanced to 0 ms and 17 ms with no
  further input; their states must be equal.
- On the reviewed code: failed; the restored host drove the tick with released pedals.
- Change (`crates/sim-server/src/host.rs`): the Snapshot control now returns a `Checkpoint`: the simulation's
  snapshot, the held controls and a pending reset, encoded like a message (protocol version, then postcard);
  Restore takes such a checkpoint and sets all three. The protocol's documentation of `Snapshot` and `Restore`
  says so. Session controls (pause, a replay playing, the recording) are not part of a checkpoint: they belong
  to the host that restores it (`docs/architecture.md`). A bare simulation snapshot is no longer accepted by
  Restore (test `snapshot_and_restore_over_messages_rewind_the_simulation` checks the refusal); tests that compared
  checkpoint bytes with raw snapshots now restore the checkpoint and compare states.

## F2. The new reset interface can produce recordings that omit a reset (medium)

Confirmed and fixed, by removing the interface.

- Test: the reviewer's sequence, written as `a_reset_requested_through_the_core_interface_is_in_the_recording` in
  `crates/sim-core/tests/replay.rs` (record 100 ticks, `sim.request_reset()`, step and record
  `Input::default()`, compare `state_at(101)` with the simulation).
- On the reviewed code: failed; the rebuilt state lacked the reset.
- Change: `Sim::request_reset`, `Sim::reset_requested` and the `reset_requested` field of the simulation's state
  are gone (`crates/sim-core/src/lib.rs`); the pending reset lives in the server again and travels in its
  checkpoint (F1). Through the core's public interface a reset is now only ever part of a tick's input, which is
  exactly what the recorder records, so the recorder's contract cannot be bypassed. The test above could no
  longer compile and was rewritten as `a_reset_given_to_the_core_reaches_the_recording` (same sequence, the reset
  given in the input); it passes. Snapshot format version 3 (the state lost a field). The round-2 unit test of
  the removed interface is removed.

## F3. Replay input corruption can make take-over disagree with playback (medium)

Confirmed and fixed.

- Test: `replay::tests::inputs_that_no_longer_lead_to_the_key_frames_are_refused` in
  `crates/sim-core/src/replay.rs`: the reviewer's scenario. 400 ticks recorded from tick 0, the reset flag of
  the input at tick 100 flipped, every key frame unchanged, then encoded and loaded; it must be refused, or if
  it loads, playing its inputs to tick 350 must equal `state_at(350)`.
- On the reviewed code: it loaded, and the two disagreed ("playing it and taking it over at 350 agree: false").
- Change: loading a replay now
  - checks a checksum of the whole replay body (new in the header, replay format version 2), so accidental
    damage anywhere is refused, including inputs after the last key frame, which no other check can see (test
    `replay::tests::a_damaged_byte_in_the_last_inputs_is_refused`);
  - runs the recording once from its first key frame and checks that its inputs lead to every later key frame,
    byte for byte (`Replay::verify`). Taking over restores a key frame while playing runs the inputs, so only
    this guarantees that the two agree at every tick, also for a replay written by other code (the reviewer's
    in-memory change gets a valid checksum and is caught here).
  The run costs tens of microseconds a tick in a debug build, about a second for a ten-minute replay. It
  happens on the server's thread: the bridge no longer loads the replay itself before sending it (that would
  have blocked Godot's main thread), and a refusal comes back as an error message. The round-1 test of a
  mislabelled key frame (`a_key_frame_holding_another_tick_than_its_label_is_refused`) now finds it when
  loading, and `state_at` still refuses it in memory.
