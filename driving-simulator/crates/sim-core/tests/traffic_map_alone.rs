//! The traffic's map compiled with only what it may use, as a crate of its own (T-2230,
//! `docs/driving-simulator/modules.md`): the road network, the rules' profile, the traffic's data and `DT`. Anything
//! else it takes from sim-core, the step above all (a path, a macro, the code a serde attribute names, a method or a
//! trait impl written in another file), does not resolve here, and the build fails. The profile is compiled here as
//! well, so what it uses in turn is held too. Cargo gives every test crate of sim-core all of sim-core's dependencies,
//! and sim-core itself: here the map keeps the road network, and serde and toml, which the profile and the data use;
//! the names of the others, and sim-core's, are this crate's own, so a path to any of them finds nothing.

#![allow(dead_code)]

extern crate self as district_gen;
extern crate self as libm;
extern crate self as postcard;
extern crate self as rapier3d;
extern crate self as sim_core;

mod alone;

alone::hidden!(district_gen, libm, postcard, rapier3d, sim_core);

/// Found through each hidden name, as each is this crate's own.
pub const THIS_CRATE: bool = true;

/// The crates of sim-core's that the map, the profile and the data may use.
const KEPT: &[&str] = &["road_network", "serde", "toml"];

/// sim-core's tick length, stated again rather than taken from sim-core, which this crate must not reach.
const DT: f32 = 1.0 / 60.0;

#[path = "../src/profile.rs"]
mod profile;
#[path = "../src/traffic_data.rs"]
mod traffic_data;
#[path = "../src/traffic_map.rs"]
mod traffic_map;

#[test]
fn the_compiler_read_no_other_file() {
    alone::read_exactly(&[
        "tests/traffic_map_alone.rs",
        "tests/alone/mod.rs",
        "src/profile.rs",
        "src/traffic_data.rs",
        "src/traffic_map.rs",
        // The profile's own test reads it.
        "../../data/rules/countries/generic-right.toml",
    ]);
}

#[test]
fn every_other_crate_of_sim_core_is_hidden() {
    alone::kept_or_hidden(KEPT, HIDDEN);
}
