//! The traffic's data compiled alone, as a crate of its own (T-2230, `docs/driving-simulator/modules.md`). It may use
//! serde, toml and nothing in sim-core, so anything it takes from elsewhere in the crate (a path, a macro, the code a
//! serde attribute names, a method or a trait impl written in another file) does not resolve here, and the build fails.
//! Cargo gives every test crate of sim-core all of sim-core's dependencies, and sim-core itself: here the names of
//! those the data may not use are this crate's own, so a path to any of them finds nothing.

#![allow(dead_code)]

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

/// The crates of sim-core's that the data may use.
const KEPT: &[&str] = &["serde", "toml"];

#[path = "../src/traffic_data.rs"]
mod traffic_data;

#[test]
fn the_compiler_read_no_other_file() {
    alone::read_exactly(&[
        "tests/traffic_data_alone.rs",
        "tests/alone/mod.rs",
        "src/traffic_data.rs",
    ]);
}

#[test]
fn every_other_crate_of_sim_core_is_hidden() {
    alone::kept_or_hidden(KEPT, HIDDEN);
}
