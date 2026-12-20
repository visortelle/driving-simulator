//! Replays, version 0: the input of every tick plus a complete snapshot every few seconds (key frames). Playing a
//! replay re-runs its inputs. Taking over at tick T restores the nearest key frame at or before T and re-runs the
//! recorded inputs up to T; the result equals the original run at T, because the simulation is deterministic and
//! its snapshots are complete. Loading a replay checks that this holds for it: a checksum refuses accidental
//! damage, and one run of the recording checks that its inputs lead to every key frame. A replay only restores
//! into the build that recorded it, on the road network it was driven on; its header names that build, the rules
//! preset the drive was judged by and the road network (its fingerprint).
//!
//! A recorder may be given a bound in bytes (`Recorder::within`), since a drive has no end of its own. What the
//! recording holds is `Replay::held_bytes`, and at each key frame the recorder forgets whole intervals from the
//! front until what it holds, with room for the inputs of the interval just begun, is within the bound, or only
//! its newest key frame is left. That one and the inputs after it are kept whatever they take, so a state larger
//! than the bound is still recorded, and the recording then holds more than the bound. So a long drive keeps its
//! newest part, which is what a learner watches again, and a moment before the recording's start is refused like
//! any other outside it. A recorder made without a bound keeps the whole drive.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;

use crate::{Input, RoadMap, Sim, SnapshotError};

/// A key frame every 5 simulated seconds: taking over re-runs at most this many ticks.
pub const KEY_FRAME_INTERVAL: u64 = 300;

const MAGIC: [u8; 4] = *b"DREP";
/// 2: a checksum of the body follows the build id. 3: inputs carry the horn, the look and the presses. 4: the
/// rules preset's name and version, in the header and the body. 5: the road network's fingerprint, in both. 6:
/// inputs carry the clutch, the flag for steering from a wheel, the starter, the lever and the tipping body's two
/// controls, and their presses take 32 bits.
const FORMAT_VERSION: u16 = 6;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Replay {
    /// The rules preset the drive was judged by, as `Rules::id` gives it.
    rules: String,
    /// The road network driven on, by its fingerprint, if any.
    world: Option<u64>,
    start_tick: u64,
    /// Snapshots at `start_tick` and every `KEY_FRAME_INTERVAL` ticks after it, in tick order.
    key_frames: Vec<(u64, Vec<u8>)>,
    /// The input of every tick from `start_tick`: `inputs[i]` was applied at tick `start_tick + i`. A queue, so
    /// that a bounded recorder forgets the oldest interval's inputs without moving the rest; serde writes it as
    /// a sequence, exactly as a vector of the same inputs.
    inputs: VecDeque<Input>,
    /// That road network, to restore the key frames on: given when the replay is recorded or loaded, never saved.
    #[serde(skip)]
    road: Option<Arc<RoadMap>>,
}

impl PartialEq for Replay {
    fn eq(&self, other: &Replay) -> bool {
        (
            &self.rules,
            self.world,
            self.start_tick,
            &self.key_frames,
            &self.inputs,
        ) == (
            &other.rules,
            other.world,
            other.start_tick,
            &other.key_frames,
            &other.inputs,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    NotAReplay,
    FormatVersion {
        found: u16,
        expected: u16,
    },
    Build {
        found: String,
        expected: String,
    },
    Corrupt(String),
    /// Driven on the road network `found` (its fingerprint, or none), which is not the one given (`given`).
    World {
        found: Option<u64>,
        given: Option<u64>,
    },
    /// The tick lies outside the recording.
    OutOfRange {
        tick: u64,
        start: u64,
        end: u64,
    },
    Snapshot(SnapshotError),
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::NotAReplay => write!(f, "not a replay file"),
            ReplayError::FormatVersion { found, expected } => {
                write!(
                    f,
                    "replay format {found}, this build reads format {expected}"
                )
            }
            ReplayError::Build { found, expected } => {
                write!(
                    f,
                    "replay recorded by simulation build {found}; this is build {expected}, and a replay \
                     only plays in the build that recorded it"
                )
            }
            ReplayError::Corrupt(reason) => write!(f, "replay is damaged: {reason}"),
            ReplayError::World { found, given } => write!(
                f,
                "it was driven {}; this simulation drives {}",
                crate::on_network(*found),
                crate::on_network(*given)
            ),
            ReplayError::OutOfRange { tick, start, end } => {
                write!(f, "tick {tick} is outside the recording ({start} to {end})")
            }
            ReplayError::Snapshot(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ReplayError {}

impl Replay {
    /// The rules preset the drive was judged by: "<name> v<version>".
    pub fn rules(&self) -> &str {
        &self.rules
    }

    /// The first tick of the recording.
    pub fn start_tick(&self) -> u64 {
        self.start_tick
    }

    /// The tick after the last recorded input: the recording covers the states from `start_tick` to here.
    pub fn end_tick(&self) -> u64 {
        self.start_tick + self.inputs.len() as u64
    }

    /// What the recording holds in memory: the bytes of its key frames and its inputs as they lie there. The
    /// spare room the containers keep for growing is not counted, so a process holds a little more than this.
    pub fn held_bytes(&self) -> usize {
        let key_frames: usize = self.key_frames.iter().map(|(_, bytes)| bytes.len()).sum();
        key_frames + self.inputs.len() * size_of::<Input>()
    }

    /// The input recorded for `tick`, if the recording has one.
    pub fn input_at(&self, tick: u64) -> Option<Input> {
        let index = tick.checked_sub(self.start_tick)?;
        self.inputs.get(usize::try_from(index).ok()?).copied()
    }

    /// The simulation as it was at `tick` (after `tick` ticks): the nearest key frame at or before it, with the
    /// recorded inputs re-run up to it.
    pub fn state_at(&self, tick: u64) -> Result<Sim, ReplayError> {
        let (start, end) = (self.start_tick, self.end_tick());
        if tick < start || tick > end {
            return Err(ReplayError::OutOfRange { tick, start, end });
        }
        let (key_tick, bytes) = self
            .key_frames
            .iter()
            .rev()
            .find(|(key_tick, _)| *key_tick <= tick)
            .ok_or_else(|| ReplayError::Corrupt("no key frame at the start".to_string()))?;
        let mut sim =
            Sim::from_snapshot_on(bytes, self.road.clone()).map_err(ReplayError::Snapshot)?;
        if sim.tick() != *key_tick {
            return Err(ReplayError::Corrupt(format!(
                "the key frame labelled tick {key_tick} holds tick {}",
                sim.tick()
            )));
        }
        for t in *key_tick..tick {
            let input = self
                .input_at(t)
                .ok_or_else(|| ReplayError::Corrupt(format!("no input for tick {t}")))?;
            sim.step(input);
        }
        Ok(sim)
    }

    /// This replay cut at `tick`: the key frames at or before it and the inputs before it.
    pub fn truncated(&self, tick: u64) -> Replay {
        let keep = tick.clamp(self.start_tick, self.end_tick()) - self.start_tick;
        Replay {
            rules: self.rules.clone(),
            world: self.world,
            start_tick: self.start_tick,
            key_frames: self
                .key_frames
                .iter()
                .filter(|(t, _)| *t <= self.start_tick + keep)
                .cloned()
                .collect(),
            inputs: self.inputs.iter().take(keep as usize).copied().collect(),
            road: self.road.clone(),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let body = postcard::to_stdvec(self).expect("a replay always serialises");
        let checksum = crate::snapshot::fnv1a64(&body);
        let header = (
            MAGIC,
            FORMAT_VERSION,
            crate::SIM_BUILD_ID,
            (&self.rules, self.world),
        );
        postcard::to_stdvec(&(header, checksum, body)).expect("a header and bytes always serialise")
    }

    /// Loads a replay driven without a road network.
    pub fn from_bytes(bytes: &[u8]) -> Result<Replay, ReplayError> {
        Replay::from_bytes_on(bytes, None)
    }

    /// Loads a replay, on `road` if it names a road network: it must be that one.
    pub fn from_bytes_on(bytes: &[u8], road: Option<Arc<RoadMap>>) -> Result<Replay, ReplayError> {
        let (magic, rest) =
            postcard::take_from_bytes::<[u8; 4]>(bytes).map_err(|_| ReplayError::NotAReplay)?;
        if magic != MAGIC {
            return Err(ReplayError::NotAReplay);
        }
        let corrupt = |e: postcard::Error| ReplayError::Corrupt(e.to_string());
        let (version, rest) = postcard::take_from_bytes::<u16>(rest).map_err(corrupt)?;
        if version != FORMAT_VERSION {
            return Err(ReplayError::FormatVersion {
                found: version,
                expected: FORMAT_VERSION,
            });
        }
        let (build, rest) = postcard::take_from_bytes::<String>(rest).map_err(corrupt)?;
        if build != crate::SIM_BUILD_ID {
            return Err(ReplayError::Build {
                found: build,
                expected: crate::SIM_BUILD_ID.to_string(),
            });
        }
        let (((rules, world), checksum, body), rest) =
            postcard::take_from_bytes::<((String, Option<u64>), u64, Vec<u8>)>(rest)
                .map_err(corrupt)?;
        if !rest.is_empty() {
            return Err(ReplayError::Corrupt(format!(
                "{} bytes after the end",
                rest.len()
            )));
        }
        // Accidental damage anywhere, inputs included, even where it would still decode, ends here.
        if crate::snapshot::fnv1a64(&body) != checksum {
            return Err(ReplayError::Corrupt(
                "the replay does not match its checksum".to_string(),
            ));
        }
        let (mut replay, rest) = postcard::take_from_bytes::<Replay>(&body).map_err(corrupt)?;
        if !rest.is_empty() {
            return Err(ReplayError::Corrupt(format!(
                "{} bytes after the end",
                rest.len()
            )));
        }
        if replay.rules != rules {
            return Err(ReplayError::Corrupt(format!(
                "the header names the rules preset {rules}, the recording {}",
                replay.rules
            )));
        }
        if replay.world != world {
            return Err(ReplayError::Corrupt(
                "the header names another road network than the recording".to_string(),
            ));
        }
        // The road network given must be the one driven on; none for a drive without one (review of slice 3, round
        // 1, F2: a drive without one is not played on a network, where its streets would go unjudged).
        replay.road = match (world, road) {
            (None, None) => None,
            (Some(found), Some(map)) if map.fingerprint() == found => Some(map),
            (found, given) => {
                return Err(ReplayError::World {
                    found,
                    given: given.map(|map| map.fingerprint()),
                });
            }
        };
        replay.check()?;
        replay.verify()?;
        Ok(replay)
    }

    /// Runs the recording once from its first key frame and checks that its inputs lead to every later key
    /// frame, byte for byte. Taking over restores a key frame while playing runs the inputs, so only then do the
    /// two agree at every tick. Costs one run of the recording (tens of microseconds a tick in a debug build).
    fn verify(&self) -> Result<(), ReplayError> {
        let corrupt = |reason: String| Err(ReplayError::Corrupt(reason));
        let (start, first) = &self.key_frames[0];
        let mut sim =
            Sim::from_snapshot_on(first, self.road.clone()).map_err(ReplayError::Snapshot)?;
        if sim.tick() != *start {
            return corrupt(format!(
                "the first key frame holds tick {}, not {start}",
                sim.tick()
            ));
        }
        if sim.config().rules.id() != self.rules {
            return corrupt(format!(
                "the recording names the rules preset {}, its key frames hold {}",
                self.rules,
                sim.config().rules.id()
            ));
        }
        for (tick, bytes) in &self.key_frames[1..] {
            while sim.tick() < *tick {
                let Some(input) = self.input_at(sim.tick()) else {
                    return corrupt(format!("no input for tick {}", sim.tick()));
                };
                sim.step(input);
            }
            if sim.snapshot() != *bytes {
                return corrupt(format!(
                    "the inputs do not lead to the key frame at tick {tick}"
                ));
            }
        }
        Ok(())
    }

    /// The recording must lie within the ticks a run can reach, and its key frames must start at the start,
    /// rise strictly and stay within it; `end_tick` and `state_at` rely on it.
    fn check(&self) -> Result<(), ReplayError> {
        let corrupt = |reason: &str| Err(ReplayError::Corrupt(reason.to_string()));
        let end = u64::try_from(self.inputs.len())
            .ok()
            .and_then(|count| self.start_tick.checked_add(count));
        if !end.is_some_and(|end| end <= crate::MAX_TICK) {
            return corrupt("the recording lies beyond the ticks a run can reach");
        }
        if self.key_frames.first().map(|(tick, _)| *tick) != Some(self.start_tick) {
            return corrupt("the first key frame is not at the start");
        }
        if self
            .key_frames
            .windows(2)
            .any(|pair| pair[0].0 >= pair[1].0)
        {
            return corrupt("the key frames are out of order");
        }
        if self
            .key_frames
            .iter()
            .any(|(tick, _)| *tick > self.end_tick())
        {
            return corrupt("a key frame lies past the end of the recording");
        }
        Ok(())
    }
}

/// Records a running simulation into a replay, keeping the whole drive or only its newest `bound` bytes.
pub struct Recorder {
    replay: Replay,
    /// The most the recording may hold (`Replay::held_bytes`); `usize::MAX` keeps the whole drive.
    bound: usize,
}

impl Recorder {
    /// Starts recording at the simulation's current tick, keeping the whole drive.
    pub fn start(sim: &Sim) -> Recorder {
        Recorder {
            replay: Replay {
                rules: sim.config().rules.id(),
                world: sim.config().world.as_ref().map(|world| world.fingerprint),
                start_tick: sim.tick(),
                key_frames: vec![(sim.tick(), sim.snapshot())],
                inputs: VecDeque::new(),
                road: sim.road().cloned(),
            },
            bound: usize::MAX,
        }
    }

    /// Goes on recording after the end of `replay`, whose end must be the simulation's current state. Keeps the
    /// whole drive, `replay` included.
    pub fn resume(replay: Replay) -> Recorder {
        Recorder {
            replay,
            bound: usize::MAX,
        }
    }

    /// This recorder holding at most `bytes` of what `Replay::held_bytes` counts. It forgets whole intervals
    /// from the front, so a recording already over the bound (one resumed from a long replay) is cut at its
    /// next key frame, not at once. It never forgets its newest key frame and the inputs after it, so a bound
    /// smaller than one key frame still records the newest five seconds, and the recording then holds more than
    /// `bytes`: that key frame and the inputs after it.
    pub fn within(self, bytes: usize) -> Recorder {
        Recorder {
            bound: bytes,
            ..self
        }
    }

    /// Records the tick just run: call right after `sim.step(input)` with the same input.
    pub fn record(&mut self, input: Input, sim: &Sim) {
        self.replay.inputs.push_back(input);
        debug_assert_eq!(
            self.replay.end_tick(),
            sim.tick(),
            "a tick was run without being recorded"
        );
        if (sim.tick() - self.replay.start_tick).is_multiple_of(KEY_FRAME_INTERVAL) {
            self.replay.key_frames.push((sim.tick(), sim.snapshot()));
            self.forget_past_the_bound();
        }
    }

    /// Forgets the oldest interval, and the next, while the recording and room for the inputs of the interval
    /// just begun would pass the bound: the first key frame goes, with the inputs before the one after it, and
    /// the recording starts there. The newest key frame and the inputs after it always stay. Called right after
    /// a key frame is pushed, so from then on the recording is within its bound between two calls to `record`,
    /// unless its newest key frame and the inputs after it alone are more.
    fn forget_past_the_bound(&mut self) {
        let room = KEY_FRAME_INTERVAL as usize * size_of::<Input>();
        while self.replay.key_frames.len() > 1 && self.replay.held_bytes() + room > self.bound {
            let next = self.replay.key_frames[1].0;
            let forgotten = (next - self.replay.start_tick) as usize;
            self.replay.key_frames.remove(0);
            self.replay.inputs.drain(..forgotten);
            self.replay.start_tick = next;
        }
    }

    pub fn replay(&self) -> &Replay {
        &self.replay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Exercise, Lever, PEDAL_FULL, Presses, Rules, SimConfig, VehicleParams};

    /// A simulation of the sedan driving freely, already moved from P to D (tick 1).
    fn new_sim() -> Sim {
        let config = SimConfig {
            vehicle: VehicleParams::from_toml(include_str!("../../../data/vehicles/sedan.toml"))
                .unwrap(),
            exercise: Exercise::from_toml(include_str!("../../../data/exercises/free.toml"))
                .unwrap(),
            rules: Rules::from_toml(include_str!("../../../data/rules/presets/default.toml"))
                .unwrap(),
            world: None,
        };
        let mut sim = Sim::new(config, 3).unwrap();
        sim.step(Input {
            brake: PEDAL_FULL,
            presses: Presses::DRIVE,
            ..Input::default()
        });
        sim
    }

    /// A recording that starts at tick 50 and holds 400 ticks.
    fn recording() -> Replay {
        let mut sim = new_sim();
        let input = Input::from_fractions(0.4, 0.0, 0.2, false);
        for _ in 1..50 {
            sim.step(input);
        }
        let mut recorder = Recorder::start(&sim);
        for _ in 0..400 {
            sim.step(input);
            recorder.record(input, &sim);
        }
        recorder.replay
    }

    fn reload(replay: &Replay) -> Result<Replay, ReplayError> {
        Replay::from_bytes(&replay.to_bytes())
    }

    #[test]
    fn key_frames_come_exactly_every_interval_from_the_start() {
        let replay = recording();
        let ticks: Vec<u64> = replay.key_frames.iter().map(|(t, _)| *t).collect();
        // So a take-over re-runs at most KEY_FRAME_INTERVAL - 1 ticks of recorded input.
        assert_eq!(ticks, vec![50, 50 + KEY_FRAME_INTERVAL]);
        let snapshot = replay.key_frames[0].1.len();
        println!(
            "a 400-tick replay takes {} bytes (a snapshot {snapshot} bytes)",
            replay.to_bytes().len()
        );
    }

    #[test]
    fn a_replay_keeps_every_control_of_its_inputs() {
        const LEVERS: [Lever; 11] = [
            Lever::None,
            Lever::Neutral,
            Lever::Slot1,
            Lever::Slot2,
            Lever::Slot3,
            Lever::Slot4,
            Lever::Slot5,
            Lever::Slot6,
            Lever::Slot7,
            Lever::Slot8,
            Lever::Reverse,
        ];
        let mut sim = new_sim();
        let mut recorder = Recorder::start(&sim);
        let mut inputs = Vec::new();
        // Each new control varies on its own: the four flags by the tick's low bits, the clutch and the lever with
        // the tick, and one press after another.
        for tick in 0..400u16 {
            let i = usize::from(tick);
            let input = Input {
                clutch: tick * 163,
                steer_from_wheel: tick & 1 != 0,
                starter: tick & 2 != 0,
                tipping_up: tick & 4 != 0,
                tipping_down: tick & 8 != 0,
                lever: LEVERS[i % LEVERS.len()],
                presses: Presses::NAMED[i % Presses::NAMED.len()].1,
                ..Input::from_fractions(0.4, 0.0, 0.2, false)
            };
            sim.step(input);
            recorder.record(input, &sim);
            inputs.push(input);
        }
        let replay = reload(&recorder.replay).unwrap();
        let loaded: Vec<Input> = (replay.start_tick()..replay.end_tick())
            .map(|tick| replay.input_at(tick).unwrap())
            .collect();
        assert_eq!(loaded, inputs);
    }

    #[test]
    fn key_frames_out_of_place_are_refused_when_loading() {
        let good = recording();
        let snapshot_at_start = good.key_frames[0].1.clone();
        // Labelled before the start (with a valid snapshot of tick 50), out of order, and past the end.
        let mut before_start = good.clone();
        before_start.key_frames.push((0, snapshot_at_start.clone()));
        let mut unordered = good.clone();
        unordered.key_frames.push((200, snapshot_at_start.clone()));
        let mut past_end = good.clone();
        past_end
            .key_frames
            .push((good.end_tick() + 1, snapshot_at_start));
        for (what, replay) in [
            ("before the start", before_start),
            ("unordered", unordered),
            ("past the end", past_end),
        ] {
            assert!(
                matches!(reload(&replay), Err(ReplayError::Corrupt(_))),
                "a key frame {what} was accepted"
            );
        }
    }

    #[test]
    fn a_key_frame_holding_another_tick_than_its_label_is_refused() {
        let mut mislabelled = recording();
        // The snapshot of tick 350 labelled 300: in order and in range, so only restoring it shows the lie.
        mislabelled.key_frames[1].0 = 300;
        // Loading runs the inputs to tick 300 and finds another state there.
        assert!(matches!(reload(&mislabelled), Err(ReplayError::Corrupt(_))));
        // A take-over from such a recording in memory refuses it too.
        assert!(matches!(
            mislabelled.state_at(320),
            Err(ReplayError::Corrupt(_))
        ));
        assert_eq!(mislabelled.state_at(299).unwrap().tick(), 299);
    }

    /// Damage in the inputs after the last key frame changes no key frame, so only the checksum can see it.
    #[test]
    fn a_damaged_byte_in_the_last_inputs_is_refused() {
        let mut bytes = recording().to_bytes();
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        assert!(matches!(
            Replay::from_bytes(&bytes),
            Err(ReplayError::Corrupt(_))
        ));
    }

    /// Step 6 of slice 2: a replay names the build and the rules preset it was recorded with; one from another
    /// build is refused with a message saying so, before anything of it is used; one whose header names another
    /// preset than its recording is refused as damaged.
    #[test]
    fn a_replay_names_its_build_and_preset_and_one_from_another_build_is_refused() {
        let replay = recording();
        let preset = Rules::from_toml(include_str!("../../../data/rules/presets/default.toml"))
            .unwrap()
            .id();
        assert_eq!(replay.rules(), preset);
        let bytes = replay.to_bytes();
        type Header = ([u8; 4], u16, String, (String, Option<u64>), u64, Vec<u8>);
        let body = postcard::take_from_bytes::<Header>(&bytes).unwrap().0;
        assert_eq!(
            (body.2.as_str(), body.3.0.as_str(), body.3.1),
            (crate::SIM_BUILD_ID, preset.as_str(), None)
        );
        let rewritten = |build: &str, rules: &str| {
            postcard::to_stdvec(&(body.0, body.1, build, (rules, body.3.1), body.4, &body.5))
                .unwrap()
        };
        let refused =
            Replay::from_bytes(&rewritten("sim-core/0.1.0+0123456789abcdef", &preset)).unwrap_err();
        assert!(
            matches!(&refused, ReplayError::Build { found, .. } if found == "sim-core/0.1.0+0123456789abcdef")
        );
        let message = refused.to_string();
        assert!(message.contains(crate::SIM_BUILD_ID), "{message}");
        assert!(
            message.contains("only plays in the build that recorded it"),
            "{message}"
        );
        assert!(matches!(
            Replay::from_bytes(&rewritten(crate::SIM_BUILD_ID, "default v999")),
            Err(ReplayError::Corrupt(_))
        ));
    }

    /// Ticks beyond what any run could reach mark a damaged file: refused when loading, with no arithmetic on
    /// them that could overflow first.
    #[test]
    fn a_recording_at_ticks_no_run_reaches_is_refused_when_loading() {
        let snapshot = recording().key_frames[0].1.clone();
        let at = |start_tick: u64, inputs: usize| Replay {
            rules: "default v2".to_string(),
            world: None,
            start_tick,
            key_frames: vec![(start_tick, snapshot.clone())],
            inputs: VecDeque::from(vec![Input::default(); inputs]),
            road: None,
        };
        // The reviewer's case: its end, start + 1, does not fit in a u64.
        for (what, replay) in [
            ("ending past u64::MAX", at(u64::MAX, 1)),
            ("starting past the limit", at(crate::MAX_TICK + 1, 0)),
        ] {
            assert!(
                matches!(reload(&replay), Err(ReplayError::Corrupt(_))),
                "a recording {what} was accepted"
            );
        }
    }

    /// Review 3, F3: inputs that no longer lead to the key frames (here one tick's reset flag flipped, every key
    /// frame unchanged) would make playing the replay and taking it over disagree; such a replay is refused.
    #[test]
    fn inputs_that_no_longer_lead_to_the_key_frames_are_refused() {
        let mut sim = new_sim();
        let input = Input::from_fractions(0.6, 0.0, 0.1, false);
        let mut recorder = Recorder::start(&sim);
        for _ in 0..400 {
            sim.step(input);
            recorder.record(input, &sim);
        }
        let mut damaged = recorder.replay;
        damaged.inputs[100].reset = true;
        let loaded = reload(&damaged);
        if let Ok(loaded) = &loaded {
            let mut played = Sim::from_snapshot(&loaded.key_frames[0].1).unwrap();
            for tick in loaded.start_tick()..350 {
                played.step(loaded.input_at(tick).unwrap());
            }
            let agree = loaded.state_at(350).unwrap().snapshot() == played.snapshot();
            panic!(
                "the damaged replay was accepted; playing it and taking it over at 350 agree: {agree}"
            );
        }
        assert!(matches!(loaded, Err(ReplayError::Corrupt(_))), "{loaded:?}");
    }

    /// Enough for about five intervals of the drive below, so the oldest are forgotten while the newest stay.
    const SMALL_BOUND: usize = 60_000;

    /// One steady drive of `ticks` ticks from tick 1, recorded by a recorder for each bound (`None` keeps the
    /// whole drive); `watch` is called with the recorders and the tick just recorded.
    fn recorded_with_bounds(
        bounds: &[Option<usize>],
        ticks: u64,
        mut watch: impl FnMut(&[Recorder], u64),
    ) -> Vec<Recorder> {
        let mut sim = new_sim();
        let mut recorders: Vec<Recorder> = bounds
            .iter()
            .map(|bound| match *bound {
                Some(bytes) => Recorder::start(&sim).within(bytes),
                None => Recorder::start(&sim),
            })
            .collect();
        let input = Input::from_fractions(0.4, 0.0, 0.2, false);
        for _ in 0..ticks {
            sim.step(input);
            for recorder in &mut recorders {
                recorder.record(input, &sim);
            }
            watch(&recorders, sim.tick());
        }
        recorders
    }

    /// T-2181: a bounded recorder keeps the recording within its bound after every tick, and what it forgets it
    /// forgets from the front, in whole intervals, so the start only ever moves forward by whole intervals.
    #[test]
    fn a_bounded_recorder_forgets_whole_intervals_from_the_front_and_stays_within_its_bound() {
        let mut starts = Vec::new();
        let recorders = recorded_with_bounds(&[Some(SMALL_BOUND)], 3000, |recorders, tick| {
            let replay = recorders[0].replay();
            assert!(
                replay.held_bytes() <= SMALL_BOUND,
                "after tick {tick} the recording holds {} bytes",
                replay.held_bytes()
            );
            assert_eq!(
                replay.end_tick(),
                tick,
                "the recording ends at the tick run"
            );
            starts.push(replay.start_tick());
        });
        let replay = recorders[0].replay();
        assert!(
            starts.windows(2).all(|pair| pair[0] <= pair[1]),
            "the start moved back: {starts:?}"
        );
        assert!(
            starts
                .iter()
                .all(|&start| (start - starts[0]).is_multiple_of(KEY_FRAME_INTERVAL)),
            "the start moved by part of an interval: {starts:?}"
        );
        assert!(replay.start_tick() > starts[0], "nothing was forgotten");
        assert!(replay.key_frames.len() > 1, "only one key frame is left");
    }

    /// T-2181: what a bounded recording keeps is a replay like any other. It loads, and every tick it still
    /// covers gives the state the unbounded recording of the same drive gives; an older tick is outside it.
    #[test]
    fn what_a_bounded_recording_keeps_loads_and_holds_the_states_of_the_whole_drive() {
        let recorders = recorded_with_bounds(&[Some(SMALL_BOUND), None], 3000, |_, _| {});
        let (bounded, whole) = (recorders[0].replay(), recorders[1].replay());
        assert!(bounded.start_tick() > whole.start_tick());
        assert_eq!(bounded.end_tick(), whole.end_tick());
        let loaded = reload(bounded).unwrap();
        assert_eq!(
            (loaded.start_tick(), loaded.end_tick()),
            (bounded.start_tick(), bounded.end_tick())
        );
        for tick in [
            bounded.start_tick(),
            bounded.start_tick() + 7,
            bounded.end_tick() - 1,
            bounded.end_tick(),
        ] {
            assert_eq!(
                loaded.state_at(tick).unwrap().snapshot(),
                whole.state_at(tick).unwrap().snapshot(),
                "the state at tick {tick} differs"
            );
        }
        assert!(matches!(
            bounded.state_at(bounded.start_tick() - 1),
            Err(ReplayError::OutOfRange { .. })
        ));
    }

    /// T-2181: a bound smaller than one key frame cannot be met, so the recording keeps its newest key frame and
    /// the inputs after it, and never less than that.
    #[test]
    fn a_bound_smaller_than_one_key_frame_keeps_the_newest_key_frame_and_its_inputs() {
        let recorders = recorded_with_bounds(&[Some(1)], 1000, |recorders, tick| {
            let replay = recorders[0].replay();
            assert_eq!(replay.key_frames.len(), 1, "after tick {tick}");
            assert_eq!(replay.end_tick(), tick);
        });
        let replay = recorders[0].replay();
        // The drive ran from tick 1 to 1001, so the newest key frame is the one at tick 901.
        assert_eq!((replay.start_tick(), replay.end_tick()), (901, 1001));
        assert!(replay.held_bytes() > 1, "a bound of one byte cannot be met");
        reload(replay).unwrap();
    }

    /// T-2181: the same inputs take the same bytes in the queue they now lie in as in a vector, and so does a
    /// queue whose front was forgotten. Serde writes both as a sequence, so the file format did not change.
    #[test]
    fn the_same_inputs_take_the_same_bytes_in_a_queue_as_in_a_vector() {
        let inputs: Vec<Input> = (0..500u16)
            .map(|tick| Input {
                clutch: tick * 131,
                lever: Lever::Slot3,
                presses: Presses::NAMED[usize::from(tick) % Presses::NAMED.len()].1,
                ..Input::from_fractions(0.3, 0.1, -0.2, tick % 7 == 0)
            })
            .collect();
        let queue: VecDeque<Input> = inputs.iter().copied().collect();
        assert_eq!(
            postcard::to_stdvec(&queue).unwrap(),
            postcard::to_stdvec(&inputs).unwrap()
        );
        let mut cut = queue.clone();
        cut.drain(..300);
        assert_eq!(
            postcard::to_stdvec(&cut).unwrap(),
            postcard::to_stdvec(&&inputs[300..]).unwrap()
        );
    }

    /// T-2181: a recorder resumed from a recording already over its bound (a take-over from a replay longer
    /// than the bound) is cut at its next key frame, not at once, and holds more than the bound until then.
    #[test]
    fn a_resumed_recording_over_its_bound_is_cut_at_its_next_key_frame() {
        let recorders = recorded_with_bounds(&[None], 1200, |_, _| {});
        let whole = recorders[0].replay().clone();
        let bound = whole.held_bytes() * 3 / 4;
        let mut sim = whole.state_at(whole.end_tick()).unwrap();
        let mut recorder = Recorder::resume(whole.clone()).within(bound);
        let input = Input::from_fractions(0.4, 0.0, 0.2, false);
        sim.step(input);
        recorder.record(input, &sim);
        assert!(
            recorder.replay().held_bytes() > bound,
            "the recording was cut before its next key frame"
        );
        while sim.tick() < whole.end_tick() + KEY_FRAME_INTERVAL {
            sim.step(input);
            recorder.record(input, &sim);
        }
        assert!(recorder.replay().held_bytes() <= bound);
        assert!(recorder.replay().start_tick() > whole.start_tick());
        reload(recorder.replay()).unwrap();
    }
}
