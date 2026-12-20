# Brief: Driving Simulator, slice 1: a car you can drive on macOS

## What this is

"Driving Simulator" is a new game: a realistic 3D driving simulator for people preparing for a driving licence,
practising parking, or interested in taxi and delivery driving. The owner's own words are in `overview.md` (read it;
never edit it). The owner's decisions of 2026-11-15, which this slice follows:

- The engine is Godot, with the Rust bindings gdext (https://github.com/godot-rust/gdext).
- The application is client and server from the start: the simulation is a server written in Rust, the Godot game is
  its client. Both normally run on one machine; the same interface must later serve automation and tests without a screen.
- The first target platform is macOS (this machine, Apple Silicon).
- Playability comes before exact replication of real places.

This slice builds the foundation and a first thing to drive: one car on a flat training ground, in a window on macOS.

**The weekly usage budget may run out in the middle of your work.** Work in small steps. Every step ends with the
workspace building, the tests passing and `PROGRESS.md` updated, so that a stop at any moment leaves something usable.

## Read first (only these, in this order)

1. `overview.md`.
2. `development-plan.md`, the section "Ground rules, kept from the first line of code".
3. `research_notes/Driving simulator audience and architecture/godot_rust_client_server.md`: lines 5 to 90 (gdext),
   193 to 288 (the Rust side and physics), 387 to 460 (the recommended architecture).
4. `research_notes/Driving simulator overview research/physics_input_replays_vr_sound.md`: the Takeaway and Inferences
   of the sections on vehicle dynamics and on replays.

The crate versions named there are newer than what you may remember: read the real sources under
`~/.cargo/registry/src/` after the first `cargo fetch`, and the gdext book (https://godot-rust.github.io/book/), before
writing against an API.

## What to build

A Cargo workspace at `Cargo.toml` in this folder, with crates under `crates/`:

- **`sim-core`** (library; no Godot, no input or output, no threads, no wall clock). The simulation on a fixed step:
  an integer tick counter is the only time. It holds the world (for now one vehicle on flat ground, on Rapier 3D
  pinned with `=` to one exact version, with its `enhanced-determinism` feature), one seeded random source owned by the
  simulation, and an event list. Its surface, roughly: create from a configuration and a seed; `step(input)`;
  `snapshot()` to bytes; `restore(bytes)`; `state_hash()`.
- **`sim-protocol`** (library). The messages between client and server, in a versioned envelope: a hello with the
  protocol version and a build id; input for a tick; control (pause, resume, reset, snapshot, restore); state updates
  for drawing (tick, the vehicle's pose, wheel states, speed, gear); events. Serialised with postcard (pinned), behind
  one small module so the format can be changed.
- **`sim-server`** (library, and a binary `sim-headless`). Hosts `sim-core` on its own thread with a fixed-step loop
  behind a clock abstraction: real time for the game, as fast as possible for tests and automation. Transport: an
  in-memory channel now. `sim-headless` runs a scenario file (inputs per tick) without a screen and prints the final
  state hash and the car's path as CSV: this is the entry for automation.
- **`godot-bridge`** (cdylib; gdext pinned with `=`, feature `api-4-7`). Thin: one node class that starts the server
  thread, sends the input each physics frame, takes the newest state update and exposes it to Godot. No game logic.

A Godot project in `game/` (Godot 4.7.2, already installed: run it as
`~/.local/share/driving-simulator/tools/godot`; it prints `4.7.2.stable.official`):

- `project.godot`, a `.gdextension` file that points at the built library, and a main scene.
- A flat training ground of about 300 by 300 metres with painted lane lines and parking bays, built from simple
  generated meshes.
- A low-poly car made of primitives: a body and four wheels that turn and steer with the simulation's wheel states.
- Three views, switched by a key: behind the car (default), the driver's seat, and from above (orthographic).
- A small display: speed in km/h, gear, tick.
- Input: keyboard (W or Up = accelerate, S or Down = brake and reverse, A/D or Left/Right = steer, Space = handbrake,
  R = reset, C = change view) and a gamepad (triggers and left stick).
- The look: clean flat colours (white and light grey surfaces, one strong accent colour), one sun light plus ambient
  light, no textures.

The vehicle, version 0: Rapier's ray-cast vehicle controller, or your own ray-cast suspension on a Rapier rigid body;
choose whichever gives a believable, stable car soonest and say why. Its parameters come from a data file,
`data/vehicles/sedan.toml` (mass, wheelbase, track, height of the centre of gravity, suspension stiffness, damping and
travel, tyre friction, engine force, brake force, largest steering angle with a limit that tightens with speed). It
must stand still without creeping or shaking, reach 100 km/h in a time plausible for a family sedan (8 to 12 seconds),
stop from 100 km/h in a plausible distance (35 to 45 metres on a dry road), and take a corner at city speed without
rolling over.

## Order of work

Each step ends green: `cargo build` and `cargo test` for the workspace pass, and `PROGRESS.md` says what was done and
how it was checked.

1. The workspace and `sim-core` without a vehicle: clock, random source, state, snapshot and restore, state hash.
   Tests: two runs with the same seed and inputs are equal; a snapshot restores to an equal state; a run resumed from a
   snapshot equals the continuous run.
2. The vehicle in `sim-core`, its data file, and tests: standing still, acceleration, braking, a corner, and the three
   tests of step 1 with the vehicle.
3. `sim-protocol`, `sim-server` and `sim-headless`. Test: a run driven through the server equals the direct run for
   the same inputs.
4. `godot-bridge` and `game/`: the car can be driven on the training ground on macOS. Check it two ways. First a run
   without a screen: Godot with `--headless` on a test scene or script that feeds a fixed input for some frames,
   checks that the car moved forward and prints `SMOKE OK` (use `--quit-after` or quit from the script). Then, if a
   display is available, one windowed run that saves a picture of the scene under `local/screenshots/` and quits by
   itself. Never leave a window open.
5. Replays, version 0: record inputs and a snapshot every few seconds to a file; play it back; take over at any tick
   (restore the nearest snapshot before it, re-run the recorded inputs up to the tick, continue with live input).
   Test: the state after a take-over at tick T equals the continuous run at T. In the game: keys to save a replay,
   to play it, and to take over.
6. If budget remains: a first parking exercise on the training ground (the car fully inside a bay and stopped; line
   touches counted; the result on screen); a loopback TCP transport for `sim-headless`.

## Done means

- `nix develop .. --command cargo test --workspace --manifest-path Cargo.toml`
  passes.
- `./run.sh` in this folder builds the bridge and opens the game on macOS, and the owner can drive the car.
- `README.md` says how to build, test and run, and names the pinned versions (Rust from the nix shell, gdext, Rapier,
  postcard, Godot 4.7.2).
- `docs/architecture.md` says which decisions you took and why, and what is left open.
- `THIRD_PARTY.md` lists every direct dependency with its licence.
- `PROGRESS.md` is the step log: what works, how it was verified (the command and its result), what is blocked.

## Rules

- Write only inside this folder (`driving-simulator/`) and your scratch directory. Never edit `overview.md`,
  `development-plan.md`, `reports/` or `research_notes/`. `.gitignore` here is already written: extend it if you add a
  new kind of generated file.
- No git command that writes (add, commit, stash, checkout, reset, restore, push). No tracker commands. Nothing outside
  this folder changes. No sudo, no Homebrew, no global installs. A tool you must download goes under
  `~/.local/share/driving-simulator/tools/`, never into the repository.
- Rust only through the repository's shell: `nix develop .. --command cargo …`
  (rustc 1.98.1), with `--manifest-path` where needed. Build output stays in the workspace's `target/`.
- Licences: code that ships in the game is MIT, BSD, Apache 2.0 or zlib, plus gdext under the Mozilla Public License
  2.0, whose files you never modify. Nothing under GPL, LGPL or AGPL.
- Inside `sim-core`: a fixed step only; no wall clock, no threads, no global state, no iteration order that changes
  results, one seeded random source, a state that serialises completely. Keep any floating-point function that Rust
  documents as platform-dependent behind one module, so it can be replaced later.
- The repository's coding guidelines hold: the least code that solves the problem, nothing speculative, tests of real
  behaviour that are deterministic and never sleep, modules small enough to finish reading, a first comment in every
  file saying what it is for.
- Do not start subagents. Do not ask questions: decide, and write the reason in `docs/architecture.md`. When
  something blocks a step (a missing tool, a failed download), write it under "Blocked" in `PROGRESS.md` and go on
  with the next step that is not blocked. When a command is refused for want of permission, do not try variants:
  note it and continue.
- Disk: about 27 GB are free. Keep `target/` under about 8 GB; avoid release builds unless a measurement needs one.
- Your last message: ten lines at most: what works, how it was verified, what is blocked.
