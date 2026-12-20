//! sim-headless: runs a scenario file through the simulation server without a screen, as fast as possible.
//! Prints the car's path as CSV (one row per tick: position, heading in degrees with 0 north and positive to the
//! east, speed, selector), then one comment line per fault of the attempt, one with the
//! tick the exercise finished at and the tick of the emergency stop's signal (or `none`), and last one with the
//! final tick and the state hash:
//! `# final_tick=1200 state_hash=0123456789abcdef`. The entry point for automation.
//!
//! Usage: sim-headless <scenario.toml> [--tcp] [--check] [--worlds <folder>]
//! With --tcp the server listens on a free loopback port (127.0.0.1) and the run goes over TCP instead of the
//! in-memory channel; the output is the same. With --check the run fails (exit 1) unless it raised exactly the
//! faults the scenario lists and finished the exercise as the scenario says. A scenario on a road network reads
//! the network's pack from the folder given with --worlds (by default `local/worlds`, where `./run.sh` generates
//! the packs).

use sim_core::Sim;
use sim_protocol::{ClientMessage, Control, PROTOCOL_VERSION, ServerMessage, StateUpdate};
use sim_server::scenario::Scenario;
use sim_server::tcp::TcpClient;
use sim_server::{Connection, Pacing};
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: sim-headless <scenario.toml> [--tcp] [--check] [--worlds <folder>]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((path, mut rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let (mut tcp, mut check, mut worlds) = (false, false, PathBuf::from("local/worlds"));
    while let Some((flag, after)) = rest.split_first() {
        rest = after;
        match flag.as_str() {
            "--tcp" => tcp = true,
            "--check" => check = true,
            "--worlds" => match rest.split_first() {
                Some((folder, after)) => {
                    worlds = PathBuf::from(folder);
                    rest = after;
                }
                None => {
                    eprintln!("sim-headless: --worlds needs a folder\n{USAGE}");
                    return ExitCode::from(2);
                }
            },
            _ => {
                eprintln!("sim-headless: unknown option {flag}\n{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    match run(Path::new(path), &worlds, tcp, check) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sim-headless: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(scenario_path: &Path, worlds: &Path, tcp: bool, check: bool) -> Result<(), String> {
    let (scenario, config, road) = Scenario::load(scenario_path, worlds)?;
    let sim = Sim::new_on(config, scenario.seed, road)?;
    let last = if !tcp {
        drive(&mut sim_server::spawn(sim, Pacing::Lockstep), &scenario)?
    } else {
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|e| format!("cannot listen on loopback: {e}"))?;
        let address = listener.local_addr().map_err(|e| e.to_string())?;
        let server =
            std::thread::spawn(move || sim_server::tcp::serve_one(listener, sim, Pacing::Lockstep));
        // If the connection fails, the server still waits for a client: leave it, the process ends anyway.
        let mut client =
            TcpClient::connect(address).map_err(|e| format!("cannot connect to {address}: {e}"))?;
        let driven = drive(&mut client, &scenario);
        // Closing the connection ends the server.
        drop(client);
        let served = server
            .join()
            .map_err(|_| "the server thread panicked".to_string())?;
        served.map_err(|e| format!("server: {e}"))?;
        driven?
    };
    if check {
        let faults: Vec<&str> = last
            .exercise
            .faults
            .iter()
            .map(|fault| fault.kind.as_str())
            .collect();
        let finished = last.exercise.finished_at.is_some();
        if faults != scenario.expect_faults || finished != scenario.expect_finished {
            return Err(format!(
                "{}: expected the faults {:?} and finished = {}, the drive gave {faults:?} and finished = {finished}",
                scenario_path.display(),
                scenario.expect_faults,
                scenario.expect_finished
            ));
        }
    }
    Ok(())
}

/// Greets the server, sends the scenario's inputs tick by tick, prints the path, the faults and the final hash;
/// returns the last state.
fn drive(connection: &mut impl Connection, scenario: &Scenario) -> Result<StateUpdate, String> {
    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        build_id: "sim-headless".to_string(),
    };
    match request(connection, &hello)? {
        ServerMessage::Welcome(_) => {}
        other => return Err(format!("the server did not welcome us: {other:?}")),
    }
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let write_error = |e: std::io::Error| e.to_string();
    writeln!(out, "tick,x_m,y_m,z_m,heading_deg,speed_kmh,selector").map_err(write_error)?;
    let mut last = None;
    for (tick, input) in scenario.inputs().iter().enumerate() {
        if input.reset {
            // A restart changes the timeline and is answered at once; the reset itself acts with this tick.
            match request(connection, &ClientMessage::Control(Control::Reset))? {
                ServerMessage::State(_) => {}
                other => {
                    return Err(format!(
                        "tick {tick}: the restart was answered with {other:?}"
                    ));
                }
            }
        }
        match request(
            connection,
            &ClientMessage::Input(sim_server::frame(tick as u64, input)),
        )? {
            ServerMessage::State(state) => {
                let [x, y, z] = state.position;
                writeln!(
                    out,
                    "{},{x:.4},{y:.4},{z:.4},{:.2},{:.3},{:?}",
                    state.tick,
                    sim_server::heading_deg(state.rotation),
                    state.speed_kmh,
                    state.selector
                )
                .map_err(write_error)?;
                last = Some(state);
            }
            other => return Err(format!("tick {tick}: unexpected reply {other:?}")),
        }
    }
    let last = last.ok_or("the scenario has no ticks")?;
    for fault in &last.exercise.faults {
        let [x, z] = fault.position;
        writeln!(
            out,
            "# fault tick={} kind={} x={x:.2} z={z:.2} tier={:?} points={}",
            fault.tick, fault.kind, fault.tier, fault.points
        )
        .map_err(write_error)?;
    }
    let tick_or_none = |tick: Option<u64>| tick.map_or("none".to_string(), |tick| tick.to_string());
    writeln!(
        out,
        "# finished_at={} stop_signal_at={}",
        tick_or_none(last.exercise.finished_at),
        tick_or_none(last.exercise.stop_signal_at)
    )
    .map_err(write_error)?;
    match request(connection, &ClientMessage::Control(Control::Snapshot))? {
        ServerMessage::Snapshot {
            tick, state_hash, ..
        } => {
            writeln!(out, "# final_tick={tick} state_hash={state_hash:016x}")
                .map_err(write_error)?;
        }
        other => {
            return Err(format!(
                "unexpected reply to the snapshot request: {other:?}"
            ));
        }
    }
    out.flush().map_err(write_error)?;
    Ok(last)
}

fn send(connection: &mut impl Connection, message: &ClientMessage) -> Result<(), String> {
    connection
        .send(message)
        .map_err(|e| format!("the server stopped: {e:?}"))
}

fn request(
    connection: &mut impl Connection,
    message: &ClientMessage,
) -> Result<ServerMessage, String> {
    send(connection, message)?;
    connection
        .recv()
        .map_err(|e| format!("the server stopped: {e:?}"))
}
