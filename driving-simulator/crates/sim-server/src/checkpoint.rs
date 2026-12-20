//! Checkpoints: what a Snapshot control returns and Restore takes. A checkpoint is the simulation's snapshot plus
//! what the host has accepted for the coming ticks: the held controls, a pending reset, presses not yet applied,
//! and the real-time schedule (when the next ticks fall due). The format, like snapshots and replays: a magic, a
//! format version, a checksum of the body (so accidental damage anywhere, controls included, is refused), then
//! the body in postcard.

use serde::{Deserialize, Serialize};
use sim_core::{Input, Presses, fnv1a64};
use std::time::Duration;

const MAGIC: [u8; 4] = *b"DCHK";
/// 2: presses waiting for the next tick. 3: the held controls and the waiting presses carry the input's new
/// controls.
const FORMAT_VERSION: u16 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    /// The simulation's snapshot (it carries its own header, build id and checksum).
    pub simulation: Vec<u8>,
    pub held: Input,
    pub reset_next: bool,
    pub presses_next: Presses,
    /// The instant, on the host's clock, at which a tick was due, and that tick; None before the clock started.
    pub schedule: Option<(Duration, u64)>,
}

impl Checkpoint {
    pub fn to_bytes(&self) -> Vec<u8> {
        let body = postcard::to_stdvec(self).expect("a checkpoint always serialises");
        postcard::to_stdvec(&(MAGIC, FORMAT_VERSION, fnv1a64(&body), body))
            .expect("a header and bytes always serialise")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Checkpoint, String> {
        let malformed = |e: postcard::Error| format!("not a checkpoint: {e}");
        let (magic, rest) = postcard::take_from_bytes::<[u8; 4]>(bytes).map_err(malformed)?;
        if magic != MAGIC {
            return Err("not a checkpoint".to_string());
        }
        let (version, rest) = postcard::take_from_bytes::<u16>(rest).map_err(malformed)?;
        if version != FORMAT_VERSION {
            return Err(format!(
                "checkpoint format {version}, this server reads format {FORMAT_VERSION}"
            ));
        }
        let ((checksum, body), rest) =
            postcard::take_from_bytes::<(u64, Vec<u8>)>(rest).map_err(malformed)?;
        if !rest.is_empty() || fnv1a64(&body) != checksum {
            return Err("the checkpoint is damaged".to_string());
        }
        let (checkpoint, rest) =
            postcard::take_from_bytes::<Checkpoint>(&body).map_err(malformed)?;
        if !rest.is_empty() {
            return Err("the checkpoint is damaged".to_string());
        }
        Ok(checkpoint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::Lever;

    #[test]
    fn a_checkpoint_round_trips_and_any_damaged_byte_is_refused() {
        let checkpoint = Checkpoint {
            simulation: vec![1, 2, 3, 4],
            held: Input {
                clutch: 40_000,
                steer_from_wheel: true,
                starter: true,
                lever: Lever::Slot2,
                tipping_up: true,
                ..Input::from_fractions(0.5, 0.0, -0.25, true)
            },
            reset_next: false,
            presses_next: Presses::HAZARD.with(Presses::LIFT_AXLE),
            schedule: Some((Duration::from_millis(1234), 77)),
        };
        let bytes = checkpoint.to_bytes();
        assert_eq!(Checkpoint::from_bytes(&bytes), Ok(checkpoint));
        for position in 0..bytes.len() {
            let mut damaged = bytes.clone();
            damaged[position] ^= 0x01;
            assert!(
                Checkpoint::from_bytes(&damaged).is_err(),
                "a flip at byte {position} was accepted"
            );
        }
        assert!(Checkpoint::from_bytes(&bytes[..bytes.len() - 1]).is_err());
    }
}
