//! Write district-contact and its recorded speed bits for game/tests/contact_details.gd.
//!   cargo run --example contact_replay -- <fresh run folder>

use sim_core::{Replay, Sim, road_network};
use sim_protocol::{ClientMessage, Control, ServerMessage};
use sim_server::scenario::Scenario;
use sim_server::{Host, Mode};
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let run = PathBuf::from(std::env::args_os().nth(1).expect("give a fresh run folder"));
    let worlds = run.join("worlds");
    fs::create_dir(&worlds).unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let text = fs::read_to_string(data.join("worlds/district.toml")).unwrap();
    let network = district_gen::generate_from_toml(&text).unwrap();
    fs::write(
        worlds.join("district.network"),
        road_network::pack::pack(&network),
    )
    .unwrap();
    let (scenario, config, road) =
        Scenario::load(&data.join("scenarios/district-contact.toml"), &worlds).unwrap();
    let mut host = Host::new(
        Sim::new_on(config, scenario.seed, road.clone()).unwrap(),
        Mode::Lockstep,
    );

    // As in the fault-list test in tests/scenarios.rs, compare the client's list with the simulation's.
    let mut faults = Vec::new();
    for (tick, input) in scenario.inputs().iter().enumerate() {
        let frame = ClientMessage::Input(sim_server::frame(tick as u64, input));
        match host.handle(frame).as_slice() {
            [ServerMessage::State(state)] => faults.clone_from(&state.exercise.faults),
            other => panic!("expected one state, got {other:?}"),
        }
    }
    let [fault] = faults.as_slice() else {
        panic!("expected one contact, got {faults:?}");
    };
    let [recorded] = host.sim().faults() else {
        panic!("expected one simulated contact");
    };
    assert_eq!(fault.kind, "vehicle_contact");
    assert_eq!(fault.kind, recorded.kind.key());
    assert_eq!(fault.tick, recorded.tick);
    let speeds = fault.speeds_kmh.expect("contact speeds");
    let [mine, other] = speeds.map(f32::to_bits);
    assert_eq!(
        recorded.speeds_kmh.map(|pair| pair.map(f32::to_bits)),
        Some([mine, other])
    );

    let replies = host.handle(ClientMessage::Control(Control::GetReplay));
    let [ServerMessage::Replay { bytes, .. }] = replies.as_slice() else {
        panic!("expected the replay");
    };
    let replay = Replay::from_bytes_on(bytes, road).unwrap();
    let end = replay.end_tick();
    assert_eq!(end, scenario.ticks);
    fs::write(run.join("district-contact.replay"), bytes).unwrap();
    let tick = fault.tick;
    let details = format!("{tick} vehicle_contact {mine:08x} {other:08x}\nend {end}\n");
    fs::write(run.join("contact.txt"), details).unwrap();
    println!(
        "district-contact at {tick}, player {} km/h, other {} km/h, end {end}",
        speeds[0], speeds[1]
    );
}
