//! What the three crates that compile the traffic's data, its map and the drivetrain alone check about themselves
//! (T-2230, `docs/driving-simulator/modules.md`): the files the compiler read for them, and the crates their files may
//! not use.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Lists in `HIDDEN` the crates of sim-core's that the crate's files may not use, and fails the build unless each of
/// those names is the crate's own: through each, the crate's `THIS_CRATE` must be found. The crate binds the names
/// with `extern crate self as` lines of its own, since such a line made by a macro may not hide a crate Cargo gives.
macro_rules! hidden {
    ($($name:ident),* $(,)?) => {
        const HIDDEN: &[&str] = &[$(stringify!($name)),*];
        const _: &[bool] = &[$($name::THIS_CRATE),*];
    };
}
pub(crate) use hidden;

fn here() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Fails unless the compiler read exactly these files, given from sim-core's directory: no module, `include!` or
/// `include_str!` brought in another. Cargo has the compiler write their list beside the test binary, under the
/// binary's name with `.d`, and each line `path:` there names one file.
pub fn read_exactly(expected: &[&str]) {
    let list = std::env::current_exe()
        .expect("the test binary's path")
        .with_extension("d");
    let read: BTreeSet<PathBuf> = read(&list)
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.strip_suffix(':'))
        .map(|path| found(&path.replace("\\ ", " ")))
        .collect();
    let wanted: BTreeSet<PathBuf> = expected.iter().map(|path| found(path)).collect();
    assert_eq!(
        read,
        wanted,
        "the files the compiler read, by {}",
        list.display()
    );
}

/// The file's whole path. Cargo gives the compiler paths from the workspace's directory, which is above sim-core's.
fn found(path: &str) -> PathBuf {
    here()
        .ancestors()
        .map(|dir| dir.join(path))
        .find(|candidate| candidate.exists())
        .and_then(|candidate| candidate.canonicalize().ok())
        .unwrap_or_else(|| PathBuf::from(path))
}

/// Fails unless every crate Cargo gives sim-core's test crates is kept or hidden: sim-core's dependencies, for any
/// target, its development dependencies, and sim-core.
pub fn kept_or_hidden(kept: &[&str], hidden: &[&str]) {
    let path = here().join("Cargo.toml");
    let manifest: toml::Table =
        toml::from_str(&read(&path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut tables = vec![
        manifest.get("dependencies"),
        manifest.get("dev-dependencies"),
    ];
    for target in manifest
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|targets| targets.values())
    {
        tables.push(target.get("dependencies"));
        tables.push(target.get("dev-dependencies"));
    }
    let mut crates: Vec<String> = tables
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_table)
        .flat_map(|table| table.keys())
        .map(|name| name.replace('-', "_"))
        .collect();
    assert!(
        crates.iter().any(|name| name == "rapier3d"),
        "sim-core's dependencies were not read: {crates:?}"
    );
    crates.push("sim_core".to_string());
    for name in &crates {
        assert!(
            kept.contains(&name.as_str()) || hidden.contains(&name.as_str()),
            "the crate `{name}` is neither kept nor hidden here"
        );
    }
}
