//! sim-headless end to end: the binary runs the example scenario and prints the same path, faults and final state
//! hash as a direct run of the same inputs, over the in-memory channel and over loopback TCP alike.

use sim_core::Sim;
use sim_server::scenario::Scenario;
use std::path::Path;
use std::process::Command;

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/scenarios/pull-away-brake-turn.toml"
);

#[test]
fn sim_headless_prints_the_path_the_faults_and_the_hash_of_the_direct_run() {
    let output = Command::new(env!("CARGO_BIN_EXE_sim-headless"))
        .args([EXAMPLE, "--check"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();

    let (scenario, config, _) = Scenario::load(Path::new(EXAMPLE), Path::new("unused")).unwrap();
    let mut direct = Sim::new(config, scenario.seed).unwrap();
    let mut rows = Vec::new();
    for input in scenario.inputs() {
        direct.step(input);
        let view = direct.vehicle();
        let [x, y, z] = view.position;
        rows.push(format!(
            "{},{x:.4},{y:.4},{z:.4},{:.2},{:.3},{:?}",
            direct.tick(),
            sim_server::heading_deg(view.rotation),
            view.forward_speed * 3.6,
            view.selector
        ));
    }
    for fault in direct.faults() {
        let [x, z] = fault.position;
        rows.push(format!(
            "# fault tick={} kind={} x={x:.2} z={z:.2} tier={:?} points={}",
            fault.tick,
            fault.kind.key(),
            fault.tier,
            fault.points
        ));
    }
    rows.push("# finished_at=none stop_signal_at=none".to_string());
    rows.push(format!(
        "# final_tick=1200 state_hash={:016x}",
        direct.state_hash()
    ));

    assert_eq!(lines[0], "tick,x_m,y_m,z_m,heading_deg,speed_kmh,selector");
    assert_eq!(&lines[1..], rows.as_slice());
    // The scenario does what its comment says: the car went forward, reversed, and was reset.
    assert!(rows.iter().any(|row| row.ends_with("Reverse")));
}

#[test]
fn over_loopback_tcp_sim_headless_prints_exactly_the_same() {
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_sim-headless"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    let in_memory = run(&[EXAMPLE]);
    let over_tcp = run(&[EXAMPLE, "--tcp"]);
    assert_eq!(
        String::from_utf8(over_tcp).unwrap(),
        String::from_utf8(in_memory).unwrap()
    );
}
