# Review round 2: verdicts and fixes

The answers to the second external review of slice 1 (Codex gpt-6-astra, effort max), finding by finding, most
severe first. Each finding was checked with a test written before the fix: on the code as reviewed it failed
(confirmed); after the fix it passes. Commands run from `driving-simulator/`; `NIX` is
`nix develop .. --command`.

| Id | Severity | Verdict |
|---|---|---|
| F1 | medium | confirmed and fixed (the pending reset); the held input refuted as a checkpoint gap, with the reason |
| F2 | medium | confirmed and fixed |
| F3 | medium | confirmed and fixed, with the rest of its kind |
| F4 | low | confirmed and fixed for every run started through `run.sh`; files from the build stage remain |

After all fixes: `NIX cargo test --workspace --manifest-path Cargo.toml` passes 68 tests (sim-core 40,
sim-protocol 2, sim-server 26); `cargo clippy --workspace --all-targets` has no warnings; `cargo fmt` is clean.
After rebuilding the bridge, the headless Godot tests print `SMOKE OK moved 14.38 m forward, …; replay at tick 28
of 175, 0.28 m from the start; after the take-over replay_end -1`, `DRAWING OK 30.0 frames per second, worst lag
0.65 m, 0 of 90 frames without movement` and `PATHS OK` (all exit 0).

## F1. Checkpoints still omit accepted controls (medium)

Confirmed for the pending reset, and fixed.

- Test: `a_checkpoint_holds_a_reset_accepted_before_it_even_in_a_fresh_host` in
  `crates/sim-server/tests/server.rs`: the reviewer's scenario. A lockstep host drives to tick 100, accepts
  Reset and takes a checkpoint; a fresh host with another seed restores it; both get the same frame for tick
  100; both must report the reset and end in equal states.
- On the reviewed code: failed; the fresh host did not apply the reset (the round-1 fix only kept a reset the
  restoring host already had).
- Change: the pending reset moved from the host into the simulation's state. `Sim::request_reset()` sets a
  `reset_requested` flag in `State`, the next `Sim::step` consumes it (`crates/sim-core/src/lib.rs`), so every
  snapshot taken in between carries it to any host. The host's Reset control calls it (still refused while a
  replay plays); the host records each tick's input with the reset it applied, so replays hold it in their
  inputs. The host's own `reset_next` flag is gone. Snapshot format version 2 (the state gained a field). A new
  unit test, `tests::a_reset_requested_between_ticks_travels_in_the_snapshot_and_the_next_tick_applies_it`,
  covers it inside sim-core; round 1's tests still pass.
- Semantics now: a request survives a snapshot and restore anywhere; a replay or a take-over replaces the state
  and so drops a request made before it (round 1 kept it across a take-over; dropping it is what replacing the
  state means, and no test or document relies on the old behaviour; `docs/architecture.md` says so).
- The held input: not checkpointed, on purpose. Only real-time ticks use it (lockstep frames carry every
  tick's controls), the client resends it with every frame, 60 times a second, and which tick a real-time frame
  reaches depends on the wall clock, so no checkpoint can make a real-time continuation equal the uninterrupted
  run. Restoring a stale held input would drive a tick with controls from the moment of the checkpoint, which is
  worse than waiting one frame for the current ones. The reviewer's test needs only the reset.

## F2. Replay validation can overflow while checking the recording range (medium)

Confirmed and fixed.

- Test: `replay::tests::a_recording_at_ticks_no_run_reaches_is_refused_when_loading` in
  `crates/sim-core/src/replay.rs`: the reviewer's replay (start tick `u64::MAX`, one key frame there, one
  input), and one starting beyond the new tick limit; both must be refused as `Corrupt`.
- On the reviewed code: panicked with "attempt to add with overflow" in `end_tick`, during `from_bytes`.
- Change: `Replay::from_bytes` now first checks that the recording lies within `MAX_TICK`, computing its end with
  `checked_add` (`Replay::check`, which also holds the round-1 key-frame checks). `MAX_TICK` (2^62, over two
  billion years at 60 ticks per second) is a new constant in `crates/sim-core/src/lib.rs`: beyond it a tick can
  only come from a damaged file, and below it every sum of ticks (an end, the next tick, a catch-up) has room.

## F3. Snapshot validation accepts parking timestamps that later panic (medium)

Confirmed and fixed, with the rest of its kind.

- Test: the damaged-state test in `crates/sim-core/src/lib.rs`, `tests::a_snapshot_the_simulation_cannot_run_is_refused`,
  now has the reviewer's case first (at tick 0, a parking attempt starting at tick 100), then a tick beyond
  `MAX_TICK` and a car moving at an undefined (NaN) speed, besides round 1's four.
- On the reviewed code: failed with "accepted a snapshot with a parking attempt that starts after the current
  tick".
- Change: `Parking::check` takes the current tick and refuses an attempt that starts after it or whose parking
  time is longer than the attempt so far. Looking for the same kind of gap (a value the check accepts and a
  later tick cannot use), I also closed:
  - `State::check`: the tick must be within `MAX_TICK`;
  - `Vehicle::check` (`crates/sim-core/src/vehicle/mod.rs`): the body's pose and velocity must be finite (a NaN
    there trips an assertion inside Rapier's vehicle controller); each wheel's spring, damping, travel, friction
    and mounting must equal what the vehicle parameters give (they are stored in the controller and would trip
    the same assertion when damaged); the steering angle must be finite and within the lock (plus 0.001 rad for
    rounding at full lock); the gear selector's counter must be below its threshold. Unit test
    `vehicle::tests::a_car_the_next_tick_could_not_use_is_refused_and_full_lock_is_not`;
  - the two counters that grow without end in a valid run (line touches, ticks standing still) saturate
    instead of overflowing;
  - snapshots carry an FNV-1a 64 checksum of their body, so accidental damage anywhere, including inside
    Rapier's own structures where no check can look, is refused when loading (unit test
    `snapshot::tests::a_damaged_byte_that_still_decodes_is_refused`, which failed on the reviewed format).
- What remains: a file crafted to pass the checksum and the checks with impossible values inside Rapier's
  internals is not detected. This game loads only its own files, so that is accepted and listed as open in
  `docs/architecture.md`.

## F4. Godot writes outside the permitted folder remain unresolved (low)

Confirmed, and fixed for every Godot run started through `run.sh`.

- Finding: round 1 had suggested the XDG variables. A new headless test, `game/tests/paths.tscn`, set them in
  Godot's own process and read the folders back: Godot 4.7.2 on macOS ignores them (its folders stayed under
  `~/Library`). The same test with `HOME` set shows every folder (settings, data, cache, the game's user data)
  following `HOME`: `PATHS OK with HOME=…/driving-simulator/local/godot-home`. The test now checks the `HOME`
  behaviour and writes nothing.
- Change: `run.sh` sets `HOME` to `local/godot-home/` (git-ignored) for each Godot process it starts (the
  import and the game, which includes the test scenes and the screenshot run); the nix shell keeps the real
  home. README's checks now run through `run.sh`, and the wrong XDG advice is gone.
- Not checked end to end: running `run.sh` itself needs approval in this session (as does `sh -n run.sh`), so
  the redirect is verified through Godot's own folder lookup, which reads the same variable.
- My own runs in this round: only headless test scenes, no import, no editor, no windowed run, logs written to
  `local/logs/` with `--log-file`. They could not set `HOME` (also needs approval).
- Left from the build stage, outside the folder: Godot's editor settings and data under
  `~/Library/Application Support/Godot/`, possibly `~/Library/Caches/Godot/`, and the game's folder
  `~/Library/Application Support/Godot/app_userdata/Driving Simulator/` (logs, shader caches from the windowed
  runs, `replays/smoke.replay`). Deleting them would be another write outside the folder, so they stay for the
  owner to remove.
