//! The build id covers everything that decides a result (rule 5 of the system model): besides the sources and the
//! manifests, the build script that computes it and the compiler's version (T-2186). The build script is compiled in
//! here, so these tests run the very `inputs` and `hash` that make the build id.

mod common;

#[allow(dead_code)]
#[path = "../build.rs"]
mod build;

use sim_core::{SIM_BUILD_ID, SnapshotError};

/// What the build script hashed into this build's id, as it names each: a file by its name relative to the
/// workspace, or the compiler's version as `rustc -V` prints it. A build script that does not name them fails
/// this test's build.
fn inputs() -> Vec<&'static str> {
    env!("SIM_BUILD_INPUTS").split(';').collect()
}

#[test]
fn the_build_id_covers_the_build_script_and_the_compilers_version() {
    let inputs = inputs();
    for file in [
        "crates/sim-core/build.rs",
        "crates/sim-core/src/lib.rs",
        "crates/road-network/src/lib.rs",
        "Cargo.toml",
        "Cargo.lock",
    ] {
        assert!(inputs.contains(&file), "{file} is not hashed: {inputs:?}");
    }
    assert!(
        inputs
            .last()
            .is_some_and(|input| input.starts_with("rustc ")),
        "the compiler's version is not hashed last: {inputs:?}"
    );
}

/// The build script's own computation, on a workspace of its own: the same files and compiler give the same hash,
/// and one byte more in the build script alone, or another compiler alone, gives another. A snapshot that carries
/// another build's id, here the one the other compiler gives, is refused before anything of it is used.
#[test]
fn a_new_build_script_or_compiler_gives_a_new_build_id_and_old_snapshots_are_refused() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("sim-core-build-id-{}-{nanos}", std::process::id()));
    for (name, text) in [
        ("crates/sim-core/src/lib.rs", "pub fn step() {}\n"),
        ("crates/sim-core/src/vehicle/mod.rs", "pub fn wheel() {}\n"),
        (
            "crates/sim-core/Cargo.toml",
            "[package]\nname = \"sim-core\"\n",
        ),
        ("crates/sim-core/build.rs", "fn main() {}\n"),
        ("crates/road-network/src/lib.rs", "pub fn lane() {}\n"),
        (
            "crates/road-network/Cargo.toml",
            "[package]\nname = \"road-network\"\n",
        ),
        ("Cargo.toml", "[workspace]\n"),
        ("Cargo.lock", "version = 4\n"),
    ] {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let id = |compiler: &str| build::hash(&build::inputs(&root, compiler));
    let compiler = "rustc 1.91.0 (f8297e351 2025-10-28)";
    let first = id(compiler);
    assert_eq!(id(compiler), first, "the same inputs gave another hash");

    let script = root.join("crates/sim-core/build.rs");
    std::fs::write(&script, "fn main() {}\n\n").unwrap();
    assert_ne!(id(compiler), first, "a changed build script kept the hash");
    std::fs::write(&script, "fn main() {}\n").unwrap();
    assert_eq!(id(compiler), first);

    let other = id("rustc 1.92.0 (ded5c06cf 2025-12-08)");
    assert_ne!(other, first, "another compiler kept the hash");
    std::fs::remove_dir_all(&root).unwrap();

    let mut sim = common::new_sim(1);
    let snapshot = sim.snapshot();
    let other = format!("sim-core/{}+{other:016x}", env!("CARGO_PKG_VERSION"));
    assert_eq!(other.len(), SIM_BUILD_ID.len());
    let at = snapshot
        .windows(SIM_BUILD_ID.len())
        .position(|bytes| bytes == SIM_BUILD_ID.as_bytes())
        .unwrap();
    let mut old = snapshot.clone();
    old[at..at + other.len()].copy_from_slice(other.as_bytes());
    assert_eq!(
        sim.restore(&old),
        Err(SnapshotError::Build {
            found: other,
            expected: SIM_BUILD_ID.to_string(),
        })
    );
    assert_eq!(sim.restore(&snapshot), Ok(()));
}
