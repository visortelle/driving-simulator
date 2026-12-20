# T-2251, plan 3 (2026-12-10): the fault list on a drive longer than its recording

Planner: Claude Fable 5.2 (key level, D-0160); a fresh Opus builds; Codex reviews. Facts were read in the checkout
on 2026-12-10 between 01:35Z and 02:02Z, at the approved state of T-2231.

## Changes since round 2

Round 2 accepted the design and answered `revise` on two points of the tests. Both are adopted.

1. **The bound of the delayed request's fixture.** Plan 2's words read as two and a half snapshots plus one
   interval's inputs, which can keep one key frame only. The recorder forgets while the snapshots, the inputs
   held and room for the next interval's inputs pass the bound (`crates/sim-core/src/replay.rs:427-429`). With a
   snapshot of S bytes and an interval's inputs of I bytes, k key frames then need k(S + I). The fixture's bound
   is 5(S + I)/2, which keeps two and never three, and the test asserts the recording's starts and that the
   request lies within the recording when it is built.
2. **A game check of the refusal.** Plan 2 said the game cannot load a file made by a test. It can: the bridge
   reads any replay file (`crates/godot-bridge/src/lib.rs:220-233`), and checks already save and load replays
   (`game/tests/rewind_finish.gd:215-223`, `game/tests/traffic.gd:761-764`). Plan 3 adds an example program that
   writes a replay starting after a fault its first snapshot holds, and a game check that loads it, chooses the
   row and reads the plain sentence in the message line.

Smaller corrections from round 2: the control joins the codec's round-trip test (`sim-protocol/src/lib.rs:513`)
and the test of which controls are changes (`:728`); the general `PlayFrom` callers need no migration, while the
seeded walk's row step changes by design; the request's three numbers take up to ten bytes each; the refusal's
length is no longer argued from a count; T-2204's plan also edits the simulation's page and the recording page,
so this task's page edits are made on its text; the tests gain the exact boundary, the epoch checked before the
recording, and a twin of the stale-row regression.

## Changes since round 1

Round 1 answered `revise` with three disagreements. All three were adopted in plan 2, and the first changed the
design.

1. **The race.** Plan 1 put the recording's first tick into every state and let the game decide a row from it,
   saying the open list pauses the drive. The pause is sent without an answer, so a state can be in flight and the
   game can decide from an old one. Since plan 2 the server decides: the game sends the tick to play from and the
   fault's own tick in one control, and the host holds the first to its recording when the request arrives. The
   state message stays as it is.
2. **Testing the row no longer held.** Plan 1 said no check can reach it. A replay that starts after a fault its
   first snapshot holds does reach it, in the host's tests and, since plan 3, in a game check.
3. **Where it is built.** Plan 1 built in a scratch copy to port later, against `AGENTS.md:247`. It is built in
   the main checkout, once T-2204 is approved and its session has been told the files.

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
   `take_error` gives it (`:198-203`), and main writes it (`main.gd:371-373`). The new sentence is shorter than
   the epoch's refusal (`host.rs:255-256`), which the same line shows today.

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
- A new control, not a new field of `PlayFrom`: the general callers of `PlayFrom`, the rewind and the tests of
  a tick asked for as such, need no migration. Only the seeded walk's row step changes, by design.
- The game's policy stays in the game: the lead and the attempt's start are in `main.gd`, as today, and
  `game/tests/exercise.gd:152` mirrors them.
- The request carries nothing of the recording's range. So a request read early and delivered late is the same
  bytes as one read late, and the host tests deliver it after the recording has moved.

## Tests

- `crates/sim-protocol/src/lib.rs`: the control joins the codec's round-trip test (`:513`) and the test of which
  controls are changes (`:728-742`, six controls now, and `PlayMoment` gives `Change::PlayFrom`); the pinned text
  says version 12 (`:779`).
- `crates/sim-server/src/host_tests.rs`. Only that module can make a host with another bound (`host.rs`, the
  private `recording_within`). Faults are raised by driving off without a look: `data/exercises/free.toml` judges
  moving off, and `observation_moving_off` is dated where the car began to roll
  (`docs/driving-simulator/sim-rules/faults.md:62`). The builder finds on the final state how the car drives off,
  since T-2204 changes the drivetrain.
  a. A host whose bound keeps two key frames: 5(S + I)/2, with S the simulation's snapshot length at the start and
     I `KEY_FRAME_INTERVAL` inputs' bytes in memory. The car drives off at tick 1,555; the fault F is dated within
     1,500..1,680. The row's request is built from the state at tick 1,790: the test asserts that the recording
     then starts at 1,200 and holds the request's `from`. It is delivered at tick 1,805: the test asserts that the
     recording then starts at 1,500. Asserted of the answer: it plays from 1,500, and run to its end the replay's
     state holds F. On a twin host the plain `PlayFrom` for the same tick is declined with the recording's range.
  b. The same drive on to tick 2,105: the test asserts that the recording then starts at 1,800, so F is gone. The
     request built at 1,790 is declined with the plain sentence. Nothing changed: the epoch, the state's hash,
     and the next frame is answered as the live drive.
  c. A fault from before a restored checkpoint, on `Host::new`: a fault, `Snapshot`, `Restore` at tick R. The
     row's request is declined with the plain sentence, and the plain `PlayFrom` with the range. The exact
     boundary: a moment at R plays from R; a moment at R - 1 is declined, with nothing changed as in b.
  d. A replay file that starts after a fault its first snapshot holds (the file `GetReplay` gives after c's
     restore), played with `PlayReplay` on a fresh host. The row of that fault is declined with the plain
     sentence; a moment inside the file with `from` before its start plays from the file's first tick; after a
     `TakeOver` both answers are the same.
  e. The epoch comes first: a `PlayMoment` of another epoch whose moment is also before the recording is declined
     with the epoch's sentence, as `PlayFrom` is.
- `crates/sim-server/tests/timeline.rs`: the seeded walk's row step (`:464-473`) sends the new control, since the
  walk chooses rows as the game does; its count of stale rows (`:194`) counts both controls; the stale-row
  regression (`:679`) gets a twin that sends `PlayMoment`.
- A game check of the refusal, end to end. `crates/sim-server/examples/replay_after_a_fault.rs` writes the file
  of test d for the game's own setup of the `free` exercise (the sedan, the default rules, no road network) to the
  path it is given: a fault, `Snapshot`, `Restore`, a second more of driving, `GetReplay`. The examples there
  already write files from the simulation (`examples/record_slalom.rs:1-10`), and the workspace's tests build
  them. A new check, `game/tests/row_gone.gd` with its scene, takes its run's folder as the other checks do
  (`game/tests/menu.gd:26-29`, `:64-65`). It starts `free` (`main.gd:215`), plays the file
  (`sim.play_replay`), opens the fault list, chooses the row of the fault, and waits for the plain sentence in
  the message line. It asserts that the epoch and the replay's range are as before the choice. Its header gives
  the two commands, the example's and the check's. The file is made by the build the game loads, so its build id
  is the game's.
- The existing suites: `cargo test --workspace --no-fail-fast`, clippy and fmt.
- The game's other checks, in the checkout: those that choose a row or play from a tick
  (`game/tests/exercise.gd:152-154`, `district.gd:176`, `stop_sign.gd:54`, `rewind_finish.gd:203`), and smoke.
  They run the new bridge call where the row plays.

## Pages

- `docs/driving-simulator/sim-core/messages.md`: version 12 and why (`:40-45`), the controls (`:53`, `:95`), and
  what choosing a row sends (`:110-113`).
- `docs/driving-simulator/sim-core/README.md`: the known gap tagged T-2251 goes (`:266`), and Limits says what a
  row of a fault no longer held is answered. `docs/driving-simulator/sim-core/recording.md:59-65`: the two
  paragraphs say what the server does now.
- `docs/driving-simulator/sim-game/README.md`: one sentence where the fault list is described (`:172-179`), and
  the new check where the page names its checks.
- T-2204's plan also edits the simulation's page and the recording page
  (`project/reviews/T-2204/plan-2.md:925`, `:1025`). This task's page edits are made after T-2204 is approved,
  on the text it leaves, and its session is told the files first.
- The state message is unchanged, so `docs/driving-simulator/sim-traffic/messages.md` keeps its sizes.

## Cost, authorization, boundaries

- Cost: nothing per tick and nothing per state. A chosen row sends one control of three numbers, each a
  postcard `u64` of up to ten bytes. The host adds one comparison to what `PlayFrom` does.
- Authorization: nothing new. The same client can ask `PlayFrom` for any tick and `GetReplay` for the range.
- Boundaries: the control belongs to `sim-protocol`, the decision to the host, the lead and the attempt's start
  to the game. No dependency changes direction. `sim-core` is untouched, so the simulation's build id and every
  recorded drive stay as they are.

## Order of work

T-2204, the drivetrain, holds the checkout now and needs it free of other Rust edits. This task's Rust and game
files are none of T-2204's; two pages are shared. It waits for all of it: it is built in the main checkout once
T-2204 is approved and its session has been told the files. Then come fmt, the workspace's tests, clippy, the docs lint and the game checks. One external review
round then reads this whole change together with T-2181's, whose open finding it closes, in the form used for
T-2203 and T-2245. The registry links, the pages' touches and the handoff are made then.
