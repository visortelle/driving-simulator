//! The pack file of a road network: a header (magic, format version, the content fingerprint) and the network in
//! postcard. The fingerprint is FNV-1a 64 over the network's bytes, so any change to the network, however it was
//! made, gives another fingerprint; snapshots and replays name the network by it.

use std::fmt;

use crate::{Network, RoadMap};

const MAGIC: [u8; 4] = *b"DNET";
/// Bumped whenever the network's layout changes.
/// 2: a route's start along its first lane (review of slice 3, round 4, F5).
pub const FORMAT_VERSION: u16 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackError {
    NotAPack,
    FormatVersion { found: u16, expected: u16 },
    Damaged(String),
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackError::NotAPack => write!(f, "not a road network pack"),
            PackError::FormatVersion { found, expected } => write!(
                f,
                "road network format {found}, this build reads format {expected}"
            ),
            PackError::Damaged(reason) => write!(f, "the road network pack is damaged: {reason}"),
        }
    }
}

impl std::error::Error for PackError {}

/// FNV-1a 64 over the network's bytes: its content fingerprint.
pub fn fingerprint(network: &Network) -> u64 {
    fnv1a64(&postcard::to_stdvec(network).expect("a network always serialises"))
}

pub fn pack(network: &Network) -> Vec<u8> {
    let body = postcard::to_stdvec(network).expect("a network always serialises");
    postcard::to_stdvec(&(MAGIC, FORMAT_VERSION, fnv1a64(&body), body))
        .expect("a pack always serialises")
}

/// Reads a pack: the header, the fingerprint against the body, the network, and its check.
pub fn unpack(bytes: &[u8]) -> Result<RoadMap, PackError> {
    let ((magic, version, sum, body), rest): (([u8; 4], u16, u64, Vec<u8>), _) =
        postcard::take_from_bytes(bytes).map_err(|_| PackError::NotAPack)?;
    if magic != MAGIC {
        return Err(PackError::NotAPack);
    }
    if version != FORMAT_VERSION {
        return Err(PackError::FormatVersion {
            found: version,
            expected: FORMAT_VERSION,
        });
    }
    if !rest.is_empty() || fnv1a64(&body) != sum {
        return Err(PackError::Damaged(
            "its fingerprint does not match its contents".to_string(),
        ));
    }
    let network: Network =
        postcard::from_bytes(&body).map_err(|e| PackError::Damaged(e.to_string()))?;
    RoadMap::new(network).map_err(PackError::Damaged)
}

/// FNV-1a 64.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ *byte as u64).wrapping_mul(0x0000_0100_0000_01B3)
    })
}
