//! The drivetrain compiled alone with the input it is driven by, as a crate of its own (T-2204,
//! `docs/driving-simulator/modules.md`): it knows no physics type, and nothing of the vehicle it drives. Anything else
//! it takes from sim-core (a path, a macro, the code a serde attribute names, a method or a trait impl written in
//! another file) does not resolve here, and the build fails. Cargo gives every test crate of sim-core all of
//! sim-core's dependencies, and sim-core itself: here the drivetrain keeps serde, and toml and postcard, which its
//! tests and the input's use; the names of the others, and sim-core's, are this crate's own, so a path to any of them
//! finds nothing. What a release build or another machine could bring in is held by the words of its text.

// What the rest of sim-core takes from the drivetrain, nothing here takes.
#![allow(dead_code, unused_imports)]

extern crate self as district_gen;
extern crate self as libm;
extern crate self as rapier3d;
extern crate self as road_network;
extern crate self as sim_core;

mod alone;

alone::hidden!(district_gen, libm, rapier3d, road_network, sim_core);

/// Found through each hidden name, as each is this crate's own.
pub const THIS_CRATE: bool = true;

/// The crates of sim-core's that the drivetrain and the input may use.
const KEPT: &[&str] = &["postcard", "serde", "toml"];

/// sim-core's tick length, stated again rather than taken from sim-core, which this crate must not reach.
const DT: f32 = 1.0 / 60.0;

#[path = "../src/drivetrain/mod.rs"]
mod drivetrain;
#[path = "../src/input.rs"]
mod input;

use input::{Input, Lever, Presses};

#[test]
fn the_compiler_read_no_other_file() {
    alone::read_exactly(&[
        "tests/drivetrain_alone.rs",
        "tests/alone/mod.rs",
        "src/input.rs",
        "src/drivetrain/mod.rs",
        "src/drivetrain/params.rs",
        "src/drivetrain/params_tests.rs",
        "src/drivetrain/tests/start.rs",
        "src/drivetrain/tests.rs",
    ]);
}

#[test]
fn every_other_crate_of_sim_core_is_hidden() {
    alone::kept_or_hidden(KEPT, HIDDEN);
}

/// Words no line of the drivetrain has: one would load a crate past the names hidden above, round a number in the
/// machine's own way, read a clock or draw by chance, or leave code out of a build.
const REFUSED: &[&str] = &[
    "extern",
    // Beyond the four operations, `min`, `max`, `clamp`, `abs` and `round`, the drivetrain needs none.
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sin_cos",
    "sinh",
    "cosh",
    "tanh",
    "asinh",
    "acosh",
    "atanh",
    "exp",
    "exp2",
    "exp_m1",
    "ln",
    "ln_1p",
    "log",
    "log2",
    "log10",
    "powf",
    "powi",
    "sqrt",
    "cbrt",
    "hypot",
    "mul_add",
    "Instant",
    "SystemTime",
    "time",
    "rand",
    "random",
    "thread_rng",
    "HashMap",
    "HashSet",
    "env",
    "unsafe",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "cfg_attr",
];

fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !(c.is_alphanumeric() || c == '_'))
}

#[test]
fn the_drivetrain_is_exact_in_every_build_and_loads_no_crate() {
    let text = |name: &str| {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/drivetrain");
        let path = folder.join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    for name in ["mod.rs", "params.rs"] {
        for (index, line) in text(name).lines().enumerate() {
            // A comment may use any word.
            let code = line.split("//").next().unwrap_or_default();
            for word in words(code) {
                let whole_or_test = word != "cfg" || code.trim() == "#[cfg(test)]";
                assert!(
                    !REFUSED.contains(&word) && whole_or_test,
                    "drivetrain/{name}, line {}, has `{word}`: {line}",
                    index + 1
                );
            }
        }
    }
    // The tests' own cases may use any arithmetic.
    for name in ["params_tests.rs", "tests.rs", "tests/start.rs"] {
        assert!(
            !words(&text(name)).any(|word| word == "extern"),
            "drivetrain/{name} has `extern`: an `extern crate` would load a crate past the names hidden here"
        );
    }
}
