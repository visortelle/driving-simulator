//! The drawing compiled alone, as a crate of its own (T-2209, `docs/driving-simulator/modules.md`): it knows no other
//! module of sim-core, and of sim-core's crates only serde. Anything else it takes from sim-core (a path, a macro, the
//! code a serde attribute names, a method or a trait impl written in another file) does not resolve here, and the
//! build fails. Cargo gives every test crate of sim-core all of sim-core's dependencies, and sim-core itself: here the
//! drawing keeps serde, and toml, with which the shared helper reads sim-core's manifest; the names of the others,
//! and sim-core's, are this crate's own, so a path to any of them finds nothing. The words of its text keep toml out
//! of the drawing's code, and what a release build or another machine could bring in.

// What the rest of sim-core takes from the drawing, nothing here takes.
#![allow(dead_code, unused_imports)]

extern crate self as district_gen;
extern crate self as libm;
extern crate self as postcard;
extern crate self as rapier3d;
extern crate self as road_network;
extern crate self as sim_core;

mod alone;

alone::hidden!(
    district_gen,
    libm,
    postcard,
    rapier3d,
    road_network,
    sim_core
);

/// Found through each hidden name, as each is this crate's own.
pub const THIS_CRATE: bool = true;

/// The crate of sim-core's that the drawing may use, and the one the shared helper needs.
const KEPT: &[&str] = &["serde", "toml"];

#[path = "../src/drawn.rs"]
mod drawn;

#[test]
fn the_compiler_read_no_other_file() {
    alone::read_exactly(&[
        "tests/drawn_alone.rs",
        "tests/alone/mod.rs",
        "src/drawn.rs",
        "src/drawn_tests.rs",
    ]);
}

#[test]
fn every_other_crate_of_sim_core_is_hidden() {
    alone::kept_or_hidden(KEPT, HIDDEN);
}

/// Words no line of the drawing has: one would load a crate past the names hidden above, or the toml kept for the
/// shared helper; round a number in the machine's own way; read a clock or draw by chance; or leave code out of a
/// build. The drivetrain's list (`drivetrain_alone.rs`), and `toml`.
const REFUSED: &[&str] = &[
    "extern",
    "toml",
    // Beyond the four operations and compares, the drawing needs none.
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
fn the_drawing_is_exact_in_every_build_and_loads_no_crate() {
    let text = |name: &str| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    for (index, line) in text("drawn.rs").lines().enumerate() {
        // A comment may use any word.
        let code = line.split("//").next().unwrap_or_default();
        for word in words(code) {
            let whole_or_test = word != "cfg" || code.trim() == "#[cfg(test)]";
            assert!(
                !REFUSED.contains(&word) && whole_or_test,
                "drawn.rs, line {}, has `{word}`: {line}",
                index + 1
            );
        }
    }
    // The tests' own cases may use any arithmetic.
    assert!(
        !words(&text("drawn_tests.rs")).any(|word| word == "extern"),
        "drawn_tests.rs has `extern`: an `extern crate` would load a crate past the names hidden here"
    );
}
