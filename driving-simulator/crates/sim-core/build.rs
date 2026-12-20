//! sim-core's build script: names this build of the simulation. It hashes everything that decides how the
//! simulation runs and what its snapshots hold: the sources of sim-core and of the road network it reads (lane
//! matching and signal plans run in every tick), their manifests, the workspace manifest (the exact versions of
//! Rapier, postcard and libm), the workspace's lock file (every crate version in the tree), this script itself and
//! the compiler's version. It hands the hash to the code as `SIM_SOURCE_HASH` for the build id, and the names of
//! what it hashed as `SIM_BUILD_INPUTS`. Any changed byte gives a new build, so a snapshot or replay of other code
//! is refused instead of being played wrongly. `tests/build_id.rs` compiles this file in to run `inputs` and `hash`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let crate_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace = crate_dir.join("../..");
    // The compiler's version as `rustc -V` prints it: its release, commit and date, not the machine it runs on, so
    // a build for a phone made by the same compiler keeps the id.
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let output = Command::new(&rustc)
        .arg("-V")
        .output()
        .unwrap_or_else(|e| panic!("{rustc} -V: {e}"));
    assert!(output.status.success(), "{rustc} -V failed");
    let compiler = String::from_utf8(output.stdout).unwrap().trim().to_string();
    let inputs = inputs(&workspace, &compiler);
    for krate in ["sim-core", "road-network"] {
        let src = workspace.join("crates").join(krate).join("src");
        println!("cargo:rerun-if-changed={}", src.display());
    }
    for (name, _) in &inputs[..inputs.len() - 1] {
        println!("cargo:rerun-if-changed={}", workspace.join(name).display());
    }
    println!("cargo:rustc-env=SIM_SOURCE_HASH={:016x}", hash(&inputs));
    let names: Vec<&str> = inputs.iter().map(|(name, _)| name.as_str()).collect();
    println!("cargo:rustc-env=SIM_BUILD_INPUTS={}", names.join(";"));
}

/// Everything the build id covers, in a fixed order, each with the name it is hashed under: every `.rs` file under
/// the `src/` of sim-core and the road network, then that crate's manifest; the workspace's manifest and lock file;
/// this script; and last the compiler's version, a name with nothing after it. Files are named relative to the
/// workspace, so the hash does not depend on where it is checked out.
pub fn inputs(workspace: &Path, compiler: &str) -> Vec<(String, Vec<u8>)> {
    let mut names = Vec::new();
    for krate in ["sim-core", "road-network"] {
        let dir = workspace.join("crates").join(krate);
        let mut sources = Vec::new();
        collect_rust_files(&dir.join("src"), &mut sources);
        sources.sort();
        for path in sources {
            let relative = path.strip_prefix(&dir).unwrap().to_string_lossy();
            names.push(format!("crates/{krate}/{}", relative.replace('\\', "/")));
        }
        names.push(format!("crates/{krate}/Cargo.toml"));
    }
    names.extend(["Cargo.toml", "Cargo.lock", "crates/sim-core/build.rs"].map(String::from));
    let mut inputs: Vec<(String, Vec<u8>)> = names
        .into_iter()
        .map(|name| {
            let path = workspace.join(&name);
            let contents =
                std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (name, contents)
        })
        .collect();
    inputs.push((compiler.to_string(), Vec::new()));
    inputs
}

/// FNV-1a 64 over each input's name, a zero byte and its contents, in order.
pub fn hash(inputs: &[(String, Vec<u8>)]) -> u64 {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    for (name, contents) in inputs {
        for byte in name.as_bytes().iter().chain(&[0]).chain(contents) {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    hash
}

fn collect_rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rust_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}
