//! Writes the replay for game/tests/row_gone.gd. Restore a checkpoint of parallel-faults after the kerb
//! and before the parked car. Recording starts afresh at the checkpoint, while the attempt keeps its faults.
//! The kerb is gone, the parked car has two seconds of lead and the finish has the full three.
//!   cargo run --example replay_after_a_fault -- <the file to write>

use sim_core::{Input, Replay, Sim};
use sim_protocol::{ClientMessage, Control, ServerMessage};
use sim_server::scenario::Scenario;
use sim_server::{Host, Mode};
use std::path::Path;

const RESTORE_AT: usize = 1600;

fn drive(host: &mut Host, inputs: &[Input]) {
    for input in inputs {
        let tick = host.sim().tick();
        host.handle(ClientMessage::Input(sim_server::frame(tick, input)));
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            panic!("give the file to write: cargo run --example replay_after_a_fault -- <file>")
        }
    };
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let (scenario, config, road) =
        Scenario::load(&data.join("scenarios/parallel-faults.toml"), &data).unwrap();
    let mut host = Host::new(
        Sim::new_on(config, scenario.seed, road).unwrap(),
        Mode::Lockstep,
    );
    let inputs = scenario.inputs();
    let (before, after) = inputs.split_at(RESTORE_AT);
    drive(&mut host, before);
    let checkpoint = match host
        .handle(ClientMessage::Control(Control::Snapshot))
        .as_slice()
    {
        [ServerMessage::Snapshot { bytes, .. }] => bytes.clone(),
        other => panic!("expected a checkpoint, got {other:?}"),
    };
    host.handle(ClientMessage::Control(Control::Restore(checkpoint)));
    drive(&mut host, after);
    let bytes = match host
        .handle(ClientMessage::Control(Control::GetReplay))
        .as_slice()
    {
        [ServerMessage::Replay { bytes, .. }] => bytes.clone(),
        other => panic!("expected the replay, got {other:?}"),
    };
    let file = Replay::from_bytes(&bytes).expect("what was recorded loads");
    std::fs::write(&path, &bytes).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
    println!(
        "parallel-faults: ticks {} to {}, {} bytes written to {path}",
        file.start_tick(),
        file.end_tick(),
        bytes.len()
    );
}
