# Review round 1: verdicts and fixes

The answers to the external review of slice 1 (Codex gpt-6-astra, effort max), finding by finding, most severe
first. Each finding was checked with a test written before the fix: on the code as reviewed the test failed
(confirmed), after the fix it passes. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`; Godot is
`~/.local/share/driving-simulator/tools/godot`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | high | confirmed and fixed |
| F2 | medium | confirmed and fixed |
| F3 | medium | confirmed and fixed |
| F4 | medium | confirmed and fixed |
| F5 | medium | confirmed and fixed |
| F6 | medium | confirmed and fixed |
| F7 | medium | confirmed and fixed (refusal) |
| F8 | medium | confirmed and fixed |
| F9 | low | confirmed and fixed |
| F10 | low | confirmed; partly fixed, the rest deferred with a reason |

After all fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 63 tests (sim-core 36,
sim-protocol 2, sim-server 25); `cargo clippy --workspace --all-targets` has no warnings; `cargo fmt --check` is
clean; the headless smoke test prints `SMOKE OK …` and the new drawing test `DRAWING OK …` (both exit 0).

## F1. Every arriving state restarts interpolation before the car advances (high)

Confirmed and fixed.

- Test: `game/tests/drawing.gd` (scene `game/tests/drawing.tscn`), new. It caps rendering at 30 frames per second
  (`-- --fps=N` for another cap), holds the accelerator, and every frame compares the drawn car with the newest
  simulated position; it requires a lag under 1 m and movement on every frame. Run:
  `godot --headless --path game --log-file "$PWD/local/logs/drawing.log" res://tests/drawing.tscn --quit-after 900`.
- On the reviewed code: `DRAWING FAIL 30.0 frames per second, worst lag 4.98 m, 50 of 90 frames without
  movement` (the car lagged up to the 5 m snap threshold, as the reviewer predicted).
- Change (`game/main.gd`, `_process`): the interpolation now runs from the previous state to the newest state
  (`_from = _to`), not from the transform drawn last frame, so the drawn car always lies between the two newest
  states. The 5 m jump rule (reset, replay, take-over) stays.
- After: `DRAWING OK 30.0 frames per second, worst lag 0.61 m, 0 of 90 frames without movement, 47.4 km/h`
  (0.61 m is under three ticks of travel at 47 km/h); at 60 frames per second `worst lag 0.11 m, 0 of 90`.

## F2. Malformed replay key frames can panic during loading or take-over (medium)

Confirmed and fixed.

- Tests (unit tests in `crates/sim-core/src/replay.rs`): `key_frames_out_of_place_are_refused_when_loading`
  (a key frame labelled tick 0 in a recording starting at 50, one out of order, one past the end) and
  `a_key_frame_holding_another_tick_than_its_label_is_refused_at_take_over` (the snapshot of tick 350
  labelled 300).
- On the reviewed code: the first failed with "a key frame before the start was accepted"; the second showed
  `state_at(320)` returning a simulation instead of an error (it restored tick 350 and ran on from there).
- Change: `Replay::from_bytes` now checks that key frames start at the recording's start, rise strictly and lie
  within the recording (`check_key_frames`); `state_at` checks that the restored snapshot holds the labelled
  tick and returns `ReplayError::Corrupt` instead of calling `expect` when an input is missing.

## F3. Snapshot restoration accepts unusable simulation state (medium)

Confirmed and fixed.

- Test: `tests::a_snapshot_the_simulation_cannot_run_is_refused` in `crates/sim-core/src/lib.rs`: four damaged
  but decodable states (the car's body removed from the physics world, another step length, a target bay that
  does not exist, a car without wheels); each must be refused by `from_snapshot` and by `restore`, and `restore`
  must leave the running state unchanged.
- On the reviewed code: failed at the first case, "accepted a snapshot with the car's body removed from the
  physics world".
- Change: `Sim::from_snapshot` (and so `restore`, which now goes through it) runs `State::check`: the vehicle
  parameters, the step length (`DT`), `Vehicle::check` (the body exists and is dynamic, the wheels are attached
  to it, four wheels) and `Parking::check` (the bay exists, the line memory matches the lines). Everything a
  tick or a view indexes is covered; Rapier's own internal consistency is not re-verified (the build id already
  limits snapshots to this build).

## F4. Server checkpoints omit already accepted controls (medium)

Confirmed and fixed.

- Test: `a_reset_accepted_before_a_snapshot_survives_restoring_it` in `crates/sim-server/tests/server.rs`: the
  reviewer's scenario (two lockstep hosts, Reset and Snapshot to both, one restores its own snapshot, then the
  same input frame to both).
- On the reviewed code: failed; the restored host did not apply the reset.
- Change (`crates/sim-server/src/host.rs`): a reset is part of the next live tick's input, so a restore or a
  take-over (which run no tick) no longer cancels it; the held input already stayed. Two related rules made
  explicit: starting a replay drops a pending reset (the replay's ticks bring their own input), and a reset
  while a replay plays is refused with "a replay is playing: take over before resetting" (test
  `a_reset_while_a_replay_plays_is_refused_and_not_applied_after_the_take_over` in
  `crates/sim-server/tests/replay.rs`). I did not put host state into the snapshot bytes: a snapshot stays the
  simulation's state between ticks, and the pending controls are the client's requests for the next tick.

## F5. Catch-up ticks run before newer queued input is read (medium)

Confirmed and fixed.

- Test: `input_already_waiting_is_read_before_overdue_ticks_run` in `crates/sim-server/tests/thread_loop.rs`
  (new), through the real server thread: a clock the test controls holds the thread at the start of its second
  round; meanwhile the test queues full throttle, then released pedals, and sets 84 ms (5 ticks due); the five
  ticks must equal a direct run with released pedals. Nothing sleeps: the thread is held on a condition
  variable.
- On the reviewed code: failed; the five ticks ran with full throttle (1.0 km/h instead of 0).
- Change (`crates/sim-server/src/lib.rs`, `serve`): after the first message (or the timeout) the loop reads every
  message already waiting (`try_recv` until empty) before running the due ticks.

## F6. An ended replay repeatedly drives zero-timeout polling (medium, performance)

Confirmed and fixed.

- Test: `an_ended_replay_asks_for_no_wake_ups_until_a_take_over` in `crates/sim-server/tests/replay.rs`: a
  one-tick replay in a real-time host, advanced to 0, 17 and 34 ms; afterwards `next_tick_in` must be `None`
  (at 34 ms and at 1 s), and due again right after a take-over.
- On the reviewed code: failed with `Some(0ns)` at 34 ms.
- Change: `Host::ticks_on_the_clock` (real time, not paused, not held at the end of a replay) gates both
  `advance_to` and `next_tick_in`, so a finished replay waits for a message like a paused host.

## F7. Replays can restore vehicle dimensions without updating the drawn model (medium)

Confirmed and fixed, with the reviewer's second option: an explicit refusal.

- Test: `a_replay_or_snapshot_of_a_car_with_other_dimensions_is_refused` in
  `crates/sim-server/tests/replay.rs`: a replay and a snapshot of a 2.2 m wide car offered to a host drawing the
  1.8 m sedan must be refused, the state kept; a snapshot of a car of the same size with a stronger engine is
  accepted.
- On the reviewed code: failed; the wide replay was played.
- Change (`host.rs`, `same_drawn_car`): `PlayReplay` and `Restore` refuse a simulation whose car's drawn
  dimensions (body box, wheel radius and width) differ from the current one, with "its car has other
  dimensions than the car being drawn". Physical values may differ: a replay keeps playing the car it recorded.
  Why not rebuild the model instead: the game builds its car once from the welcome; sending new dimensions and
  rebuilding the model (with the driver's camera attached to it) is more than version 0 needs, since replays
  only play on the build and data that made them. Left open in `docs/architecture.md`.

## F8. TCP writer failures can leave both connection and server waiting forever (medium)

Confirmed and fixed.

- Test: `tcp::tests::a_reply_that_cannot_be_sent_closes_the_connection_and_ends_the_server` in
  `crates/sim-server/src/tcp.rs`: the reviewer's scenario (a vehicle name past the 64 MiB frame limit makes the
  welcome unsendable); the client must see the end of stream and the server must end. A 20 s read timeout only
  bounds a regression.
- On the reviewed code: failed after the full 20 s with `WouldBlock` (no reply, no close).
- Change (`serve_one`): the writer thread shuts the socket down when a reply cannot be written; when the server
  loop ends for any reason, the server waits for the writer to send what is left, then shuts the socket down,
  which also stops the reader thread. A second test,
  `tcp::tests::replies_to_the_last_requests_arrive_before_the_connection_closes`, guards against the race this
  could have introduced: a client that sends Hello and Snapshot and then closes its sending half still receives
  both replies before the end of stream.

## F9. The key-frame-interval test can pass with periodic snapshots disabled (low)

Confirmed and fixed.

- Check: with the periodic push in `Recorder::record` disabled by hand, the old integration test
  `key_frames_come_every_interval_so_a_take_over_re_runs_at_most_one_interval` still passed (the 1000-tick
  replay was 10,252 bytes, inside its bounds).
- Change: the old test is removed; the unit test `replay::tests::key_frames_come_exactly_every_interval_from_the_start`
  checks the key frames' exact ticks (50 and 350 for a recording from tick 50 of 400 ticks). Under the same
  mutation it fails; the mutation was reverted.

## F10. Build-stage checks wrote outside the permitted folder (low)

Confirmed. Partly fixed; the rest deferred, with the reason.

- Evidence: `PROGRESS.md` already listed it. The writes came from running Godot as the brief required: the
  `--import` runs wrote Godot's editor settings and caches under `~/Library/Application Support/Godot/`, and the
  game's data folder there (`app_userdata/Driving Simulator/`) received Godot's log, the windowed runs' shader
  caches and, before the smoke test was changed, `replays/smoke.replay`.
- Fixed: test runs keep their own files in the git-ignored `local/` (the smoke test's replay; logs through
  `--log-file`). In this review stage I ran only headless scene runs with `--log-file` inside `local/`: no
  import, no editor, no windowed run.
- Deferred: Godot's own settings and caches. As far as I know Godot's macOS build, like its Linux build, takes
  its folders from `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_CACHE_HOME` when they are set, which would move
  them into `local/`; I could not check it here: this session's permission system asks for approval to run a
  command with environment variables set, and the brief says not to try variants (a search of the Godot binary
  for the names was inconclusive, since the search tool skips binary files). README shows the commands with
  the variables, marked as unchecked.
- The files already written stay where they are: deleting them would be another write outside the folder. The
  owner can remove `~/Library/Application Support/Godot/app_userdata/Driving Simulator/` (the project's data
  only) if wanted.
