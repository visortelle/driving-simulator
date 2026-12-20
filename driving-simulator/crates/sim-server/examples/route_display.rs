//! Frozen packs, recordings and input hashes for game/tests/route_display_queries.gd.
//!   cargo run --example route_display -- <existing empty folder>

use sim_core::road_network::{Link, Network, pack, transform};
use sim_core::{Input, Replay, Sim};
use sim_protocol::{ClientMessage, Control, ServerMessage, StateUpdate};
use sim_server::scenario::Scenario;
use sim_server::{Host, Mode};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn file(manifest: &mut String, folder: &Path, name: &str) {
    let path = folder.join(name);
    let bytes = fs::metadata(&path).unwrap().len();
    let hash = Command::new("shasum")
        .args(["-a", "256"])
        .arg(path)
        .output()
        .expect("shasum is needed to freeze the inputs");
    assert!(hash.status.success(), "shasum failed on {name}");
    let line = String::from_utf8(hash.stdout).unwrap();
    let digest = line.split_whitespace().next().unwrap();
    assert!(digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit()));
    writeln!(manifest, "file {name} {bytes} {digest}").unwrap();
}

fn network(manifest: &mut String, folder: &Path, name: &str, map: &Network) {
    let tour = map.routes.iter().find(|r| r.name == "tour").unwrap();
    let steps = tour
        .path
        .iter()
        .filter(|l| matches!(l, Link::Lane(_)))
        .count();
    let path = format!("{name}/district.network");
    fs::create_dir(folder.join(name)).unwrap();
    fs::write(folder.join(&path), pack::pack(map)).unwrap();
    file(manifest, folder, &path);
    writeln!(
        manifest,
        "network {name} lanes {} connectors {} steps {steps}",
        map.lanes.len(),
        map.connectors.len()
    )
    .unwrap();
}

// Same outer lane and driver as district.gd::_keep_lane. Continue straight where the tour turns left.
fn straight(state: &StateUpdate) -> Input {
    let heading = sim_server::heading_deg(state.rotation).to_radians();
    let steer = -0.25 * (state.position[0] - 4.875) - 1.5 * heading;
    let (throttle, brake) = if state.speed_kmh > 33.0 {
        (0.0, 0.2)
    } else {
        (
            (0.06 * (30.0 - state.speed_kmh) + 0.12).clamp(0.0, 0.6),
            0.0,
        )
    };
    Input::from_fractions(throttle, brake, steer.clamp(-1.0, 1.0), false)
}

fn record(manifest: &mut String, folder: &Path, name: &str, drive: &str, packs: &str) {
    let source = Path::new(ROOT).join(format!("data/scenarios/{drive}.toml"));
    let (scenario, config, road) = Scenario::load(&source, &folder.join(packs)).unwrap();
    let mut host = Host::new(
        Sim::new_on(config, scenario.seed, road.clone()).unwrap(),
        Mode::Lockstep,
    );
    let mut off = vec![host.sim().route().unwrap().off_route];
    let mut switch = None;
    let mut first_off = None;
    let mut inputs = scenario.inputs().into_iter();
    let mut input = inputs.next().unwrap();
    loop {
        let tick = host.sim().tick();
        let reply = host.handle(ClientMessage::Input(sim_server::frame(tick, &input)));
        let [ServerMessage::State(state)] = reply.as_slice() else {
            panic!("expected state at {name} tick {tick}");
        };
        assert_eq!(state.tick, tick + 1);
        let away = state.route.unwrap().off_route;
        off.push(away);
        if name == "district-route-off" && (switch.is_some() || state.position[2] < -230.0) {
            let start = *switch.get_or_insert(state.tick);
            if away {
                first_off.get_or_insert(state.tick);
            }
            assert!(
                first_off.is_some() || state.tick < start + 60 * 60,
                "still on route"
            );
            if first_off.is_some_and(|t| state.tick == t + 180) {
                break;
            }
            input = straight(state);
        } else if let Some(next) = inputs.next() {
            input = next;
        } else {
            break;
        }
    }
    let end = if name == "district-route-off" {
        let start = switch.expect("never reached the first junction");
        let left = first_off.expect("never left the route");
        writeln!(manifest, "off-drive switch {start} first-off {left}").unwrap();
        left + 180
    } else {
        scenario.ticks
    };
    let reply = host.handle(ClientMessage::Control(Control::GetReplay));
    let [ServerMessage::Replay { bytes, .. }] = reply.as_slice() else {
        panic!("expected recording for {name}");
    };
    let replay = Replay::from_bytes_on(bytes, road).unwrap();
    assert_eq!((replay.start_tick(), replay.end_tick()), (0, end));
    let path = format!("{name}.replay");
    fs::write(folder.join(&path), bytes).unwrap();
    file(manifest, folder, &path);

    let mut intervals = Vec::new();
    let mut first = 0;
    for run in off.chunk_by(|a, b| a == b) {
        if run[0] {
            intervals.push(format!("{first}-{}", first + run.len() - 1));
        }
        first += run.len();
    }
    let count = off.iter().filter(|&&away| away).count();
    let ranges = if intervals.is_empty() {
        "none".to_owned()
    } else {
        intervals.join(",")
    };
    writeln!(
        manifest,
        "replay {name} start 0 end {end} off {count} {ranges}"
    )
    .unwrap();
    if name == "district-route-clean" {
        for tick in [0, 600, 1200] {
            let on = if off[tick] { "no" } else { "yes" };
            writeln!(manifest, "on-route {name} {tick} {on}").unwrap();
        }
    }
}

fn main() {
    let arg = std::env::args_os().nth(1).expect("give an empty folder");
    let folder = Path::new(&arg);
    assert!(
        fs::read_dir(folder).unwrap().next().is_none(),
        "folder must be empty"
    );
    let mut manifest = String::new();
    let root = Path::new(ROOT);
    for name in [
        "data/worlds/district.toml",
        "data/scenarios/district-route-clean.toml",
        "data/scenarios/district-route-traffic-clean.toml",
        "data/vehicles/sedan.toml",
        "data/exercises/bay_forwards.toml",
        "data/exercises/free.toml",
        "data/exercises/district.toml",
        "data/exercises/district_route.toml",
        "game/tests/district_route_quiet.toml",
        "data/rules/presets/default.toml",
        "data/rules/countries/generic-right.toml",
        "data/traffic/default.toml",
        "data/modes/modes.csv",
        "data/settings/controls.csv",
        "data/settings/settings.csv",
        "data/text/texts.csv",
    ] {
        file(&mut manifest, root, name);
    }
    let text = fs::read_to_string(root.join("data/worlds/district.toml")).unwrap();
    let district = district_gen::generate_from_toml(&text).unwrap();
    network(&mut manifest, folder, "worlds", &district);
    let cuts = transform::seeded_cuts(&district, 0x5EED_2280, 600);
    let cut = transform::densify(&transform::cut_across(&district, &cuts), 1.0);
    network(&mut manifest, folder, "cut", &cut);
    manifest.push_str("cut seed 0x5EED2280 cuts 600 densify 1.0\n");
    let quiet = "district-route-clean";
    let traffic = "district-route-traffic-clean";
    record(&mut manifest, folder, quiet, quiet, "worlds");
    record(&mut manifest, folder, traffic, traffic, "worlds");
    record(&mut manifest, folder, "district-route-off", quiet, "worlds");
    // Keep the measurements from the plain drives visible even if the cut pack is refused.
    print!("{manifest}");
    let plain = manifest.len();
    record(&mut manifest, folder, "cut-route-clean", quiet, "cut");
    fs::write(folder.join("input.txt"), &manifest).unwrap();
    print!("{}", &manifest[plain..]);
}
