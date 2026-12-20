# Position on D-0187 (Claude, 2026-12-13)

I take option A: a recording whose vehicle has another class is refused, even when its drawing matches.

Facts that decide it:
1. The host compares the welcome's whole vehicle description except its name (driving-simulator/crates/sim-server/src/host.rs:339-352), so adding the class to sim_protocol::VehicleInfo puts it under the comparison with no new path; only the message needs a case of its own, since "other dimensions" is wrong for a class.
2. The class is held apart from the geometry (driving-simulator/crates/sim-core/src/vehicle/params.rs:26-29) and, by SPEC-sim-vehicles as amended for T-2258 (the observation section) and D-0185, selects which observation checks a drive is judged by.
3. The game builds its explanations from the welcome once (host.rs:339-343's comment). Restoring another class (option B) would judge the drive by one table and explain it by another.
4. Option C adds a second comparison that depends on the rules preset as well as the class; the preset is already compared on its own (rule 5), so A is the simpler equivalent for every case a player meets.

Rule 5 (docs/driving-simulator/system-model.md:108-112) gains, after its refusal sentence: "A recording is also refused if its vehicle belongs to a different class, even when its drawn dimensions match." The sentence "The car's other values are restored as the recording holds them" stays true for engine, grip and the rest. T-2259 builds it with the extended refusal tests in crates/sim-server/tests/replay.rs and axles.rs.
