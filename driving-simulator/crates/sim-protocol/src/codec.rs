//! The wire format, and the only place that knows it: every message is the protocol version followed by the
//! message itself, both in postcard. Replacing postcard means changing this file alone.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt;

/// The version of the messages in this crate. Bumped whenever a message changes shape (2: the switches, the
/// look and the selector in the input and the state; 3: the count of jumps in time in the state; 4: the epoch on
/// every message from the server, and `Declined`; 5: the road network and profile in the welcome, the route in the
/// exercise, and the speed limit where the car is, the traffic lights and the route's progress in the state; 6: the
/// epoch in `PlayFrom`; 7: the handbrake in the state's controls, for the instrument cluster; 8: the vehicles near
/// the player in the state, and the traffic's kinds of vehicle in the welcome; 9: a contact's two speeds in its
/// fault, for the fault list; 10: the clutch, the flag for steering from a wheel, the starter, the lever and the
/// tipping body's two controls in the input frame, and its presses in 32 bits; 11: any number of wheels in the
/// state, and the wheels' size axle by axle in the welcome; 12: the control for a moment the client wants to
/// watch, a row of the fault list; 13: what the vehicle's file draws in the welcome, its parts, its lamps, the
/// driver's eye and each axle's place, track and tyres; 14: the driven vehicle's class and mirrors; 15: the
/// ignition, engine phase and warning lamps in the state, and the engine start and starter refusal events).
pub const PROTOCOL_VERSION: u16 = 15;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The bytes were written for another protocol version.
    Version {
        found: u16,
    },
    Malformed(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Version { found } => {
                write!(
                    f,
                    "message of protocol version {found}, this side speaks version {PROTOCOL_VERSION}"
                )
            }
            DecodeError::Malformed(reason) => write!(f, "malformed message: {reason}"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode<T: Serialize>(message: &T) -> Vec<u8> {
    postcard::to_stdvec(&(PROTOCOL_VERSION, message)).expect("protocol messages always serialise")
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, DecodeError> {
    let (version, rest) = postcard::take_from_bytes::<u16>(bytes).map_err(malformed)?;
    if version != PROTOCOL_VERSION {
        return Err(DecodeError::Version { found: version });
    }
    let (message, rest) = postcard::take_from_bytes::<T>(rest).map_err(malformed)?;
    if !rest.is_empty() {
        return Err(DecodeError::Malformed(format!(
            "{} bytes after the message",
            rest.len()
        )));
    }
    Ok(message)
}

fn malformed(error: postcard::Error) -> DecodeError {
    DecodeError::Malformed(error.to_string())
}
