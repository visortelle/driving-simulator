//! T-2101: which traffic a drive has. A scenario says it, "none" or a data file with the drive's traffic seed, and is
//! loaded with it, whatever its exercise says; one that does not say is refused. `traffic_setup` turns a choice into
//! the world's traffic for the scenarios and for the game alike. The district's free drive and its route have the
//! shipped traffic.

use sim_core::{
    Exercise, Input, Profile, RoadMap, Rules, Sim, SimConfig, TrafficChoice, TrafficConfig,
    TrafficSetup, VehicleParams, WorldConfig, traffic_of,
};
use sim_server::scenario::{Scenario, traffic_setup};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

/// The folder of this test's files, with the district's pack in `worlds/`, generated once per test process from its
/// description. The pack is written under a name of this process and then renamed, so a reader never sees half a
/// file.
fn folder() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("traffic-choice");
        std::fs::create_dir_all(folder.join("worlds")).unwrap();
        let text = std::fs::read_to_string(format!("{DATA}/worlds/district.toml")).unwrap();
        let network = district_gen::generate_from_toml(&text).unwrap();
        let partial = folder.join(format!("worlds/district.network.{}", std::process::id()));
        std::fs::write(&partial, sim_core::road_network::pack::pack(&network)).unwrap();
        std::fs::rename(&partial, folder.join("worlds/district.network")).unwrap();
        folder
    })
}

/// Writes a scenario of the route through the district under a name of this process, with `traffic` (a whole line,
/// or nothing) and its other files by their absolute paths; returns its path.
fn scenario(name: &str, traffic: &str) -> PathBuf {
    let path = folder().join(format!("{name}.{}.toml", std::process::id()));
    let text = format!(
        "seed = 1\nvehicle = \"{DATA}/vehicles/sedan.toml\"\nexercise = \"{DATA}/exercises/district_route.toml\"\n\
         rules = \"{DATA}/rules/presets/default.toml\"\nworld = \"district\"\n\
         profile = \"{DATA}/rules/countries/generic-right.toml\"\n{traffic}ticks = 10\nexpect_faults = []\n\
         expect_finished = false\n"
    );
    std::fs::write(&path, text).unwrap();
    path
}

/// Loads the scenario at `path` on the district, then removes its file.
fn load(path: &Path) -> Result<(Scenario, sim_core::SimConfig), String> {
    let loaded = Scenario::load(path, &folder().join("worlds"));
    std::fs::remove_file(path).unwrap();
    loaded.map(|(scenario, config, _)| (scenario, config))
}

fn shipped() -> TrafficConfig {
    let text = std::fs::read_to_string(format!("{DATA}/traffic/default.toml")).unwrap();
    TrafficConfig::from_toml(&text).unwrap()
}

#[test]
fn a_scenario_that_does_not_say_its_traffic_is_refused_naming_its_file() {
    let path = scenario("silent", "");
    let refused = load(&path).map(|_| ()).unwrap_err();
    assert!(
        refused.contains(&path.display().to_string()) && refused.contains("traffic"),
        "{refused}"
    );
}

/// "none" gives a world without traffic; a data file and a seed give the data's numbers with that seed.
#[test]
fn a_scenario_loads_with_the_traffic_it_says() {
    let traffic = |line: &str| {
        let (_, config) = load(&scenario("says", line)).unwrap();
        config.world.unwrap().traffic
    };
    assert_eq!(traffic("traffic = \"none\"\n"), None);
    let seven = format!("traffic = {{ data = \"{DATA}/traffic/default.toml\", seed = 7 }}\n");
    assert_eq!(
        traffic(&seven),
        Some(TrafficSetup {
            config: shipped(),
            seed: 7
        })
    );
}

/// A scenario that says "none" drives without traffic even where its exercise has traffic: the route's exercise says
/// the shipped traffic, and a scenario of it saying "none" loads without any.
#[test]
fn a_scenario_that_says_none_has_none_whatever_its_exercise_says() {
    let exercise =
        std::fs::read_to_string(format!("{DATA}/exercises/district_route.toml")).unwrap();
    assert!(
        matches!(traffic_of(&exercise), Ok(TrafficChoice::Data { .. })),
        "the route's exercise has no traffic: {:?}",
        traffic_of(&exercise)
    );
    let (scenario, config) = load(&scenario("none-on-the-route", "traffic = \"none\"\n")).unwrap();
    assert_eq!(scenario.traffic, TrafficChoice::None);
    assert_eq!(config.world.unwrap().traffic, None);
}

/// Item 1: the district's free drive and its route say the shipped traffic with traffic seed 1, which `traffic_setup`
/// turns into the world's traffic for the game as for a scenario. The free drive, started as the game starts it, has
/// vehicles near the car from its first tick (parked cars near the start), which the game's district check relies on.
#[test]
fn the_district_drives_have_the_shipped_traffic_and_vehicles_near_the_start_from_the_first_tick() {
    let exercises = Path::new(DATA).join("exercises");
    let text =
        |name: &str| std::fs::read_to_string(exercises.join(format!("{name}.toml"))).unwrap();
    for name in ["district", "district_route"] {
        let choice = traffic_of(&text(name)).unwrap();
        assert_eq!(
            traffic_setup(&choice, &exercises),
            Ok(Some(TrafficSetup {
                config: shipped(),
                seed: 1
            })),
            "{name}"
        );
    }
    let read = |file: &str| std::fs::read_to_string(format!("{DATA}/{file}")).unwrap();
    let network = district_gen::generate_from_toml(&read("worlds/district.toml")).unwrap();
    let map = Arc::new(RoadMap::new(network).unwrap());
    let district = text("district");
    let profile = Profile::from_toml(&read("rules/countries/generic-right.toml")).unwrap();
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(&read("vehicles/sedan.toml")).unwrap(),
        exercise: Exercise::from_toml(&district).unwrap(),
        rules: Rules::from_toml(&read("rules/presets/default.toml")).unwrap(),
        world: Some(WorldConfig {
            traffic: traffic_setup(&traffic_of(&district).unwrap(), &exercises).unwrap(),
            ..WorldConfig::new(&map, profile)
        }),
    };
    let mut sim = Sim::new_on(config, 1, Some(map)).unwrap();
    sim.step(Input::default());
    let near = sim.traffic_view();
    assert!(
        near.iter().any(|vehicle| vehicle.parked),
        "no parked car near the start at the first tick: {near:?}"
    );
}

/// `traffic_setup`: nothing for "none"; for a data file, relative to the folder given, its numbers with the seed;
/// a file it cannot read, or that is no traffic data, refused by its name.
#[test]
fn traffic_setup_reads_the_data_a_choice_names_and_names_a_file_it_cannot_use() {
    let exercises = Path::new(DATA).join("exercises");
    let data = |file: &str| TrafficChoice::Data {
        data: file.to_string(),
        seed: 5,
    };
    assert_eq!(traffic_setup(&TrafficChoice::None, &exercises), Ok(None));
    assert_eq!(
        traffic_setup(&data("../traffic/default.toml"), &exercises),
        Ok(Some(TrafficSetup {
            config: shipped(),
            seed: 5
        }))
    );
    for (file, named) in [
        ("../traffic/no-such-traffic.toml", "no-such-traffic.toml"),
        ("free.toml", "free.toml"),
    ] {
        let refused = traffic_setup(&data(file), &exercises).unwrap_err();
        assert!(refused.contains(named), "{file}: {refused}");
    }
}
