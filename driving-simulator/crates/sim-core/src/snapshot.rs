//! Snapshot encoding: a header (magic, format version, simulation build id, the rules preset's name and version,
//! checksum of the body) followed by the state in postcard. The one place that knows the byte format of a
//! snapshot, so the format can be changed here alone.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt;

const MAGIC: [u8; 4] = *b"DSIM";
/// Bumped whenever the layout of the saved state changes (2 added a reset request and the checksum; 3 removed
/// the reset request again, which moved to the server's checkpoint; 4 added the switches, the look memory and
/// the selector; 5 the exercise, the rules preset and the fault engine, and the preset's name in the header; 6 the
/// road network's fingerprint in the header, the world in the configuration, the lane matched, the signals and the
/// street fault engine's memory, all within slice 3, before any file of version 6 left it; 7 the layout of 6, raised
/// with the input's new controls, as the first criterion of SPEC-sim-vehicles asks; 8 a crossing's memory of the
/// indicator, the looks and the middle, for lane changes, T-2183; 9 the description of a unit with any number of
/// axles and its variant's key, T-2203; 10 the drivetrain as state, its tables and the configuration's word on the
/// engine, T-2204; 11 what the description draws, its cab, its lamps and its parts, T-2209;
/// 12 the cab's mirrors, T-2259; 13 the starter table, engine phases, wait and pedal state, T-2205;
/// 14 the preset's observation tables by class, T-2222).
const FORMAT_VERSION: u16 = 14;

/// Names the code that produced a snapshot: the crate's version and a hash, made by `build.rs`, of the sources and
/// manifests of sim-core and the road network, the workspace manifest and the lock file, the build script itself
/// and the compiler's version. A snapshot only restores into the same build: Rapier's own snapshots do not load
/// across its versions, and changed code could continue differently.
pub const SIM_BUILD_ID: &str = concat!(
    "sim-core/",
    env!("CARGO_PKG_VERSION"),
    "+",
    env!("SIM_SOURCE_HASH")
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    NotASnapshot,
    FormatVersion {
        found: u16,
        expected: u16,
    },
    Build {
        found: String,
        expected: String,
    },
    /// Made on the road network `found` (its fingerprint, or none), which is not the one given (`given`).
    World {
        found: Option<u64>,
        given: Option<u64>,
    },
    Corrupt(String),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotError::NotASnapshot => write!(f, "not a simulation snapshot"),
            SnapshotError::FormatVersion { found, expected } => {
                write!(
                    f,
                    "snapshot format {found}, this build reads format {expected}"
                )
            }
            SnapshotError::Build { found, expected } => {
                write!(
                    f,
                    "snapshot made by simulation build {found}; this is build {expected}, and a snapshot \
                     only restores into the build that made it"
                )
            }
            SnapshotError::World { found, given } => write!(
                f,
                "snapshot made {}; this simulation drives {}",
                crate::on_network(*found),
                crate::on_network(*given)
            ),
            SnapshotError::Corrupt(reason) => write!(f, "snapshot is damaged: {reason}"),
        }
    }
}

impl std::error::Error for SnapshotError {}

/// The state's bytes, with the rules preset it is judged by (`Rules::id`) and the road network it is driven on (its
/// fingerprint, if any) named in the header.
pub fn encode<T: Serialize>(state: &T, rules: &str, world: Option<u64>) -> Vec<u8> {
    let body = postcard::to_stdvec(state).expect("the simulation state always serialises");
    postcard::to_stdvec(&(
        MAGIC,
        FORMAT_VERSION,
        SIM_BUILD_ID,
        (rules, world),
        fnv1a64(&body),
        body,
    ))
    .expect("a header and bytes always serialise")
}

/// The state, and the rules preset and road network the header names.
pub fn decode<T: DeserializeOwned>(
    bytes: &[u8],
) -> Result<(T, String, Option<u64>), SnapshotError> {
    let (magic, rest) =
        postcard::take_from_bytes::<[u8; 4]>(bytes).map_err(|_| SnapshotError::NotASnapshot)?;
    if magic != MAGIC {
        return Err(SnapshotError::NotASnapshot);
    }
    let (version, rest) = postcard::take_from_bytes::<u16>(rest).map_err(corrupt)?;
    if version != FORMAT_VERSION {
        return Err(SnapshotError::FormatVersion {
            found: version,
            expected: FORMAT_VERSION,
        });
    }
    let (build, rest) = postcard::take_from_bytes::<String>(rest).map_err(corrupt)?;
    if build != SIM_BUILD_ID {
        return Err(SnapshotError::Build {
            found: build,
            expected: SIM_BUILD_ID.to_string(),
        });
    }
    let (((rules, world), checksum, body), rest) =
        postcard::take_from_bytes::<((String, Option<u64>), u64, Vec<u8>)>(rest)
            .map_err(corrupt)?;
    if !rest.is_empty() {
        return Err(SnapshotError::Corrupt(format!(
            "{} bytes after the end of the state",
            rest.len()
        )));
    }
    // Accidental damage anywhere in the state, even where it would still decode, ends here.
    if fnv1a64(&body) != checksum {
        return Err(SnapshotError::Corrupt(
            "the state does not match its checksum".to_string(),
        ));
    }
    let (state, rest) = postcard::take_from_bytes::<T>(&body).map_err(corrupt)?;
    if !rest.is_empty() {
        return Err(SnapshotError::Corrupt(format!(
            "{} bytes after the end of the state",
            rest.len()
        )));
    }
    Ok((state, rules, world))
}

fn corrupt(error: postcard::Error) -> SnapshotError {
    SnapshotError::Corrupt(error.to_string())
}

/// 64-bit FNV-1a: stable across platforms and Rust versions (unlike the standard library's hasher).
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a64_matches_the_published_test_vectors() {
        assert_eq!(fnv1a64(b""), 0xCBF2_9CE4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xAF63_DC4C_8601_EC8C);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_F739_67E8);
    }

    #[test]
    fn decode_refuses_foreign_bytes_other_versions_other_builds_and_trailing_bytes() {
        let good = encode(&42u32, "test v1", Some(7));
        assert_eq!(
            decode::<u32>(&good),
            Ok((42, "test v1".to_string(), Some(7)))
        );

        assert_eq!(decode::<u32>(b"PNG?...."), Err(SnapshotError::NotASnapshot));
        assert_eq!(decode::<u32>(&[]), Err(SnapshotError::NotASnapshot));

        for found in [11_u16, 12, 13] {
            let previous = postcard::to_stdvec(&(MAGIC, found, SIM_BUILD_ID, 42u32)).unwrap();
            assert_eq!(
                decode::<u32>(&previous),
                Err(SnapshotError::FormatVersion {
                    found,
                    expected: 14
                })
            );
        }

        let old = postcard::to_stdvec(&(MAGIC, FORMAT_VERSION + 1, SIM_BUILD_ID, 42u32)).unwrap();
        assert!(matches!(
            decode::<u32>(&old),
            Err(SnapshotError::FormatVersion { .. })
        ));

        let other = postcard::to_stdvec(&(MAGIC, FORMAT_VERSION, "sim-core/0.0.0", 42u32)).unwrap();
        let refused = decode::<u32>(&other).unwrap_err();
        assert!(matches!(refused, SnapshotError::Build { .. }));
        // The message names both builds and what it means.
        let message = refused.to_string();
        assert!(message.contains("sim-core/0.0.0") && message.contains(SIM_BUILD_ID));
        assert!(message.contains("only restores into the build that made it"));

        let mut long = good.clone();
        long.push(0);
        assert!(matches!(
            decode::<u32>(&long),
            Err(SnapshotError::Corrupt(_))
        ));
    }

    /// A damaged byte that still decodes (here in a float's bits) is caught by the checksum, wherever it is.
    #[test]
    fn a_damaged_byte_that_still_decodes_is_refused() {
        let good = encode(&(7u32, 1.5f32, -2.25f32), "test v1", None);
        for position in [good.len() - 1, good.len() - 5] {
            let mut damaged = good.clone();
            damaged[position] ^= 0x01;
            assert!(
                matches!(
                    decode::<(u32, f32, f32)>(&damaged),
                    Err(SnapshotError::Corrupt(_))
                ),
                "a flip at byte {position} was accepted"
            );
        }
    }
}
