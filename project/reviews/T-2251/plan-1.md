# T-2251, plan 1 (2026-12-10): the fault list on a drive longer than its recording

Planner: Claude Fable 5.2 (key level, D-0160); a fresh Opus builds; Codex reviews. The facts below were read in the
checkout on 2026-12-10 between 01:35Z and 01:43Z, at the approved state of T-2231.

## What is wrong

T-2181 bounded a drive's recording: past 32 MiB it forgets its oldest five seconds. Its external review (round 1 F2,
round 2 F1) found the gap this opens in the game:

- `driving-simulator/game/main.gd:513-521`: a chosen row plays from `maxi(sim.fault_tick(index) -
  REPLAY_LEAD_TICKS, sim.attempt_started_at())` (`REPLAY_LEAD_TICKS := 180`, line 43) and sends
  `sim.play_from(tick, _list_epoch)`.
- `crates/sim-server/src/host.rs:261-276`: `PlayFrom` takes the replay playing, or else the drive's recording, and
  answers a tick outside it with `Declined`, as in "replay refused: tick 1499 is outside the recording (1500 to
  6000)". The game shows that sentence (`main.gd:371-373`).
- The state says where that source starts only while a replay plays: `StateUpdate::replay:
  Option<ReplayProgress>` (`crates/sim-protocol/src/lib.rs:317-318`, filled at
  `crates/sim-server/src/convert.rs:185-188`).

So a fault in the first three seconds of what the recording still holds is refused, although it can be played from
the recording's first tick, and an older fault is answered with a sentence about ticks. The same holds after a
restored checkpoint: recording starts afresh there (`sim-protocol/src/lib.rs:127-130`) while the restored attempt
keeps its faults. The game never restores; a headless client can.

## The change

1. **The state says from which tick the recording can be played.** `StateUpdate` gains `pub recorded_from: u64`,
   after `replay`: "The first tick `PlayFrom` and `TakeOver` can reach: where the replay playing starts, or the
   drive's recording when none plays." The format changes, so `PROTOCOL_VERSION` goes from 11 to 12
   (`crates/sim-protocol/src/codec.rs:17`; the refusal's text is pinned at `sim-protocol/src/lib.rs:779`).
2. **The rule, once, in the protocol crate.** `impl StateUpdate { pub fn play_fault_from(&self, row: usize, lead:
   u64) -> Option<u64> }`. None when the attempt has no such fault or its tick is before `recorded_from`; else
   `fault.tick.saturating_sub(lead).max(self.exercise.started_at).max(self.recorded_from)`. A fault's tick is the
   state it is dated to (`lib.rs:410-412`), and the first state a recording holds is its first key frame, so
   `fault.tick >= recorded_from` is exactly "still held".
3. **The host fills it in from the source its handlers use.** A private `Host::source(&self) -> &Replay` is
   `self.playing.as_ref().unwrap_or(self.recorder.replay())`, the expression at `host.rs:226` and `:278`, cloned
   at `:262-265`. Those three handlers use it, and so does `Host::update` (`host.rs:395-400`), which sets
   `recorded_from: self.source().start_tick()` beside the epoch. So the state and the handlers cannot disagree.
   `convert::state_update` (`convert.rs:135-137`, `:212`) sets `playing.map_or(0, Replay::start_tick)`, and its
   comment says that the drive's recording is the host's, which fills the field in as it does the epoch. Its other
   callers are tests of a fresh host, whose recording starts at 0 (`tests/traffic_messages.rs:162`, `:303`,
   `tests/thread_loop.rs:113`, `tests/server.rs:85`, `:545`).
4. **The bridge passes the rule on.** `crates/godot-bridge/src/lib.rs`, beside `fault_tick` (`:537-541`):
   `#[func] fn fault_play_tick(&self, index: i32, lead: i64) -> i64`, the rule on the state shown (`state()`,
   `:1044`), and -1 for none.
5. **The game asks it.** `_on_fault_chosen` (`game/main.gd:512-521`) asks `sim.fault_play_tick(index,
   REPLAY_LEAD_TICKS)`. On -1 it sends nothing, leaves the list open and writes in the message line: `"%s" is no
   longer recorded: a long drive keeps only its newest part`, with the fault's name. Otherwise it does what it
   does today. The message line is at (24, 104) (`main.gd:668`) and the list's panel starts at (24, 150)
   (`game/fault_list.gd:19`), so the line shows above the open list. Like the other sentences of that line it is
   written in the script (`main.gd:383`, `:456`, `:520`), not in the texts file.

Not in this task: marking such rows in the list, which is a design question for the owner; the words "from 3 s
before" when the lead is shorter, as today at an attempt's start; a setting for the recording's size.

## Why this shape

- The server cannot do it alone. It gets a tick, not the moment the client wants to see. Clamping would play any
  early tick from a later moment, also the rewind's and a headless client's, where today's refusal is the contract
  (`docs/driving-simulator/sim-core/messages.md:95-113`).
- No race in the game. Opening the list pauses the simulation (`main.gd:462`), and no tick runs while paused
  (`sim-protocol/src/lib.rs:118`), so the recording does not move under an open list. A client that does not
  pause can still be refused; the next state tells it the new first tick.
- Forgetting does not change the epoch, since it is no change of the timeline. A row stays one of its epoch, and
  `recorded_from` says whether it can still be reached.
- One new field, not a changed meaning of `replay`: the bridge's `replay_start` and `replay_end` answer -1 when
  it is none (`godot-bridge/src/lib.rs:243-256`), and the game reads that as "no replay plays".

## Tests

- `crates/sim-protocol/src/lib.rs`, the rule. Recording from 0, fault at 1,000, lead 180: 820. Fault at 100: 0.
  Attempt begun at 900: 900. Recording from 1,500 and fault at 1,560: 1,500, the review's case. Fault at 1,500:
  1,500. Fault at 1,499: none. A row the attempt lacks: none. The round-trip test's state (`lib.rs:540`) and the
  timeline's (`timeline.rs:107`) get the field.
- `crates/sim-server/src/host_tests.rs`. Only that module can make a host with another bound (`host.rs`,
  the private `recording_within`).
  a. A host that keeps its newest key frame alone, with a bound of half a snapshot as in the test at `:265`. The
     car stands in D with the brake and no look until tick 1,555, then drives off. That raises
     `observation_moving_off`, dated where the car began to roll (`data/exercises/free.toml` judges moving off;
     `docs/driving-simulator/sim-rules/faults.md:62`). The drive ends at tick 1,700. Asserted: the state's
     `recorded_from` is 1,500 and equals the start of the file `GetReplay` gives; the fault's tick is within
     1,500..1,680; `play_fault_from(0, 180)` is 1,500; `PlayFrom` there plays, and run to its end the replay's
     state holds the same fault; the tick the game asked for before, the fault's less 180 held to the attempt's
     start, is declined with the recording's range.
  b. The same field through a drive: 0 on a fresh host; on a drive past its bound (`a_drive_past_its_bound`,
     `:137`) it moves with what the recording keeps; while a replay plays it is that replay's start.
  c. A fault from before a restored checkpoint: a fault, `Snapshot`, `Restore`. Then `recorded_from` is the
     restored tick, `play_fault_from(0, 180)` is none, and the tick asked for before is declined.
- Red first: the refusals asserted in a and c are the defect as it stands, and they hold before and after. The
  new assertions do not compile before the change.
- The existing suites: `cargo test --workspace --no-fail-fast`. States compared whole with a direct simulation
  (`tests/server.rs:83-85`, `tests/thread_loop.rs:113`) keep holding for a fresh host; one compared after a
  restore or a take-over gets the field's true value.
- The game, on the checkout after the port: the checks that choose a row or play from a tick
  (`game/tests/exercise.gd:152-154`, `district.gd:176`, `stop_sign.gd:54`, `rewind_finish.gd:203`), and smoke.
  No check can reach the branch for -1: the game cannot restore a checkpoint, and a check cannot drive the 90
  minutes that make a recording forget. That branch is read, the rule it calls is tested, and the handoff says so.

## Pages

- `docs/driving-simulator/sim-core/messages.md`: version 12 and why (`:40-45`), what a state holds (`:62-65`),
  what choosing a row asks for (`:110-113`).
- `docs/driving-simulator/sim-core/README.md`: the known gap tagged T-2251 goes (`:266`), and Limits says what a
  row of a fault no longer held does. `docs/driving-simulator/sim-core/recording.md:59-65`: the two paragraphs
  say what the game does now.
- `docs/driving-simulator/sim-game/README.md`: one sentence where the fault list is described (`:172-179`).
- `docs/driving-simulator/sim-traffic/messages.md:81-88`: every state message is one byte longer, since the field
  is 0 in the measured drive and postcard writes that as one byte. The table and the busiest state are renewed
  from `tests/traffic_messages.rs::the_size_of_a_state_message_with_0_50_and_200_vehicles_near` (`:289`).

## Cost, authorization, boundaries

- Cost: one varint in every state, 1 to 5 bytes, so 60 to 300 bytes a second against 14,940 on an empty road; one
  field read in the host for each state; the rule is three comparisons when a row is chosen.
- Authorization: nothing new. The field tells a client what its own `PlayFrom` would be refused for.
- Boundaries: the field and the rule belong to `sim-protocol`, the messages and the client's side of the
  timeline. The host owns the value, the bridge passes it on, the game owns the list. No dependency changes
  direction. `sim-core` is untouched, so the simulation's build id and every recorded drive stay as they are.

## Order of work

T-2204, the drivetrain, holds the checkout now and needs it free of other Rust edits. Its files are `sim-core`'s
and `crates/sim-server/src/scenario.rs`, none of this plan's. So this is built in a scratch copy of the sources at
T-2231's approved state and ported when T-2204 is approved. Then come fmt, the workspace's tests, clippy, the docs
lint and the game checks on the checkout, and the size figures from that run. One external review round then
reads this whole change together with T-2181's, whose open finding it closes, in the form used for T-2203 and
T-2245.
