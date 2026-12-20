# T-2251, plan 2 (2026-12-10): the fault list on a drive longer than its recording

Planner: Claude Fable 5.2 (key level, D-0160); a fresh Opus builds; Codex reviews. Facts were read in the checkout
on 2026-12-10 between 01:35Z and 01:55Z, at the approved state of T-2231.

## Changes since round 1

Round 1 answered `revise` with three disagreements. All three are adopted, and the first changes the design.

1. **The race.** Plan 1 put the recording's first tick into every state and let the game decide a row from it,
   saying the open list pauses the drive. The pause is sent without an answer, so a state can be in flight and the
   game can decide from an old one. Plan 2 moves the decision to the server: the game sends the tick to play from
   and the fault's own tick in one control, and the host holds the first to its recording when the request
   arrives. The state message stays as it is: no `recorded_from`, no rule in the protocol crate, no change to
   `convert.rs`, and no new sizes on the traffic messages page.
2. **Testing the row no longer held.** Plan 1 said no check can reach it. A replay that starts after a fault its
   first snapshot holds does reach it. Plan 2 uses that replay where the decision now is, in the host's tests. The
   game gains no branch: it sends one control where it sent another.
3. **Where it is built.** Plan 1 built in a scratch copy to port later, against `AGENTS.md:247`. Plan 2 is built
   in the main checkout, once T-2204 is approved and its session has been told the files.

Also corrected: a postcard `u64` takes up to ten bytes, not five. The acceptance is amended to match (items 1 and
3), and the task's Why says so.

## What is wrong

T-2181 bounded a drive's recording: past 32 MiB it forgets its oldest five seconds. Its external review (round 1 F2,
round 2 F1) found the gap this opens in the game:

- `driving-simulator/game/main.gd:513-521`: a chosen row plays from `maxi(sim.fault_tick(index) -
  REPLAY_LEAD_TICKS, sim.attempt_started_at())` (`REPLAY_LEAD_TICKS := 180`, line 43) and sends
  `sim.play_from(tick, _list_epoch)`.
- `crates/sim-server/src/host.rs:261-276`: `PlayFrom` takes the replay playing, or else the drive's recording, and
  answers a tick outside it with `Declined`, as in "replay refused: tick 1499 is outside the recording (1500 to
  6000)". The game shows that sentence (`main.gd:371-373`).

So a fault in the first three seconds of what the recording still holds is refused, although it can be played from
the recording's first tick, and an older fault is answered with a sentence about ticks. The same holds after a
restored checkpoint, where recording starts afresh (`crates/sim-protocol/src/lib.rs:127-130`) while the restored
attempt keeps its faults, and for a replay file that starts after a fault its first snapshot holds.

## The change

1. **A control for a moment the client wants to watch** (`crates/sim-protocol/src/lib.rs`, beside `PlayFrom`,
   `:135-143`): `PlayMoment { from: u64, moment: u64, epoch: u64 }`. It plays as `PlayFrom` does, from `from`, or
   from the first tick the replay playing or the drive's recording still holds when `from` is before it. It is
   declined, with nothing changed, when `moment` itself is before what is held, and in any epoch but `epoch`, as
   `PlayFrom` is. `Control::change` (`:164-173`) gives `Change::PlayFrom` for it: it is the same change of the
   timeline, so the client's `Timeline` and the refusal's name need nothing new. `PROTOCOL_VERSION` goes from 11
   to 12 (`crates/sim-protocol/src/codec.rs:17`; the refusal's text is pinned at `lib.rs:779`), since a server of
   version 11 cannot read the control.
2. **The host decides** (`crates/sim-server/src/host.rs`). A private `source(&self) -> &Replay` is the expression
   the handlers spell today (`:226`, `:278`, cloned at `:262-265`): the replay playing, or else the drive's
   recording. The epoch's refusal (`:249-260`) covers both controls. Then:
   - `PlayMoment` with `moment < self.source().start_tick()` is declined as `Change::PlayFrom` with "that moment
     is no longer recorded: the recording starts after it";
   - otherwise it plays from `from.max(start)`, through the code `PlayFrom` runs today (`:261-276`), moved into a
     private `play_from(&mut self, tick)` that both arms call.
   `PlayFrom` itself is unchanged: a tick outside the recording is refused with the range, for the rewind, the
   tests and a headless client.
3. **The bridge** (`crates/godot-bridge/src/lib.rs`, beside `play_from`, `:276-285`): `#[func] fn
   play_moment(&mut self, from: i64, moment: i64, epoch: i64)`. A negative argument counts as 0, as in `play_from`.
4. **The game** (`game/main.gd:512-521`): the tick is computed as today, and the row sends
   `sim.play_moment(tick, sim.fault_tick(index), _list_epoch)`. Nothing else changes. A refusal reaches the
   message line as every refusal does: the bridge keeps the reason (`godot-bridge/src/lib.rs:1052-1059`),
   `take_error` gives it (`:198-203`), and main writes it (`main.gd:371-373`). The new sentence is 67 characters;
   the epoch's refusal, which the same line shows today, is over 100.

Not in this task: marking such rows in the list, or leaving the list open, which is a design question for the
owner; the words "from 3 s before" when the lead is shorter, as today at an attempt's start; a setting for the
recording's size.

## Why this shape

- Only the server knows where its recording starts when a request arrives. Forgetting is no change of the
  timeline, so the epoch cannot tell a client that its view is old. One request decided by the server needs no
  barrier and no retry.
- `PlayFrom` keeps its contract. Clamping inside it would play any early tick from a later moment, also where a
  caller wants the refusal (`docs/driving-simulator/sim-core/messages.md:95-113`). The new control clamps only
  toward a moment the caller names.
- A new control, not a new field of `PlayFrom`: the 18 places outside the protocol crate that build or match a
  `PlayFrom` stay as they are.
- The game's policy stays in the game: the lead and the attempt's start are in `main.gd`, as today, and
  `game/tests/exercise.gd:152` mirrors them.
- The request carries nothing of the recording's range. So a request read early and delivered late is the same
  bytes as one read late, and the host tests deliver it after the recording has moved.

## Tests

- `crates/sim-protocol/src/lib.rs`: the control's round trip beside the others (`:737-738`), `change()` for it,
  and the pinned text with version 12.
- `crates/sim-server/src/host_tests.rs`. Only that module can make a host with another bound (`host.rs`, the
  private `recording_within`). Faults are raised by driving off without a look: `data/exercises/free.toml` judges
  moving off, and `observation_moving_off` is dated where the car began to roll
  (`docs/driving-simulator/sim-rules/faults.md:62`). The builder finds on the final state how the car drives off,
  since T-2204 changes the drivetrain.
  a. A host whose bound keeps two key-frame intervals, computed from the snapshot's length: two and a half times
     a snapshot plus an interval's inputs. The car drives off at tick 1,555; the fault F is dated within
     1,500..1,680. The row's request is built from the state at tick 1,790, when the recording starts at 1,200 and
     still holds F's three seconds. It is delivered at tick 1,805, when the recording starts at 1,500. Asserted:
     it plays from 1,500, and run to its end the replay's state holds F; on a twin host the plain `PlayFrom` for
     the same tick is declined with the recording's range.
  b. The same drive on to tick 2,105, when the recording starts at 1,800 and F is gone. The request built at
     1,790 is declined with the plain sentence. Nothing changed: the epoch, the state's hash, and the next
     frame is answered as the live drive.
  c. A fault from before a restored checkpoint, on `Host::new`: a fault, `Snapshot`, `Restore`. The row's request
     is declined with the plain sentence; the plain `PlayFrom` is declined with the range.
  d. A replay file that starts after a fault its first snapshot holds (the file `GetReplay` gives after c's
     restore), played with `PlayReplay` on a fresh host. The row of that fault is declined with the plain
     sentence; a moment inside the file with `from` before its start plays from the file's first tick; after a
     `TakeOver` both answers are the same.
- `crates/sim-server/tests/timeline.rs`: the seeded walk's row step (`:464-473`) and its count of stale rows
  (`:194`) use the new control, since the walk chooses rows as the game does.
- The existing suites: `cargo test --workspace --no-fail-fast`, clippy and fmt.
- The game, in the checkout: the checks that choose a row or play from a tick (`game/tests/exercise.gd:152-154`,
  `district.gd:176`, `stop_sign.gd:54`, `rewind_finish.gd:203`), and smoke. No game check makes a row that is no
  longer held: the game cannot restore a checkpoint or load a file made by a test, and it has no branch for it.

## Pages

- `docs/driving-simulator/sim-core/messages.md`: version 12 and why (`:40-45`), the controls (`:53`, `:95`), and
  what choosing a row sends (`:110-113`).
- `docs/driving-simulator/sim-core/README.md`: the known gap tagged T-2251 goes (`:266`), and Limits says what a
  row of a fault no longer held is answered. `docs/driving-simulator/sim-core/recording.md:59-65`: the two
  paragraphs say what the server does now.
- `docs/driving-simulator/sim-game/README.md`: one sentence where the fault list is described (`:172-179`).
- The state message is unchanged, so `docs/driving-simulator/sim-traffic/messages.md` keeps its sizes.

## Cost, authorization, boundaries

- Cost: nothing per tick and nothing per state. A chosen row sends one control of three numbers, each one to four
  bytes for any drive shorter than 51 days and ten at most. The host adds one comparison to what `PlayFrom` does.
- Authorization: nothing new. The same client can ask `PlayFrom` for any tick and `GetReplay` for the range.
- Boundaries: the control belongs to `sim-protocol`, the decision to the host, the lead and the attempt's start
  to the game. No dependency changes direction. `sim-core` is untouched, so the simulation's build id and every
  recorded drive stay as they are.

## Order of work

T-2204, the drivetrain, holds the checkout now and needs it free of other Rust edits. This task's files are none
of T-2204's, but it waits: it is built in the main checkout once T-2204 is approved and its session has been told
the files. Then come fmt, the workspace's tests, clippy, the docs lint and the game checks. One external review
round then reads this whole change together with T-2181's, whose open finding it closes, in the form used for
T-2203 and T-2245. The registry links, the pages' touches and the handoff are made then.
