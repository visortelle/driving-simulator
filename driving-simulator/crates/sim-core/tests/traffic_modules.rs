//! The traffic's data and its map are modules below the traffic (T-2230, `docs/driving-simulator/modules.md`): built
//! before the first step and only read by the steps, they never use the step. The compiler holds them there. Beside
//! this file, `traffic_data_alone.rs` compiles the data as a crate of its own, and `traffic_map_alone.rs` the map with
//! only what it may use. Each checks that the compiler read no other file, and makes the names of the crates its files
//! may not use its own. One way past those names is held here: an `extern crate`, which loads a crate by its own name.
//! No file those two crates compile may have one.

use std::path::Path;

/// The files the two crates compile.
const COMPILED: [&str; 3] = ["profile.rs", "traffic_data.rs", "traffic_map.rs"];

#[test]
fn the_files_compiled_alone_load_no_crate() {
    for file in COMPILED {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file);
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let words: Vec<&str> = text
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .collect();
        assert!(
            !words.contains(&"extern"),
            "{file} has `extern`: an `extern crate` would load a crate past the names the two crates hide"
        );
    }
}
