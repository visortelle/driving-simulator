//! Scenario files: recorded drives for runs without a screen, and tests. A scenario names a seed, the vehicle,
//! exercise and rules files, a length in ticks, the driver's inputs, and what the drive must come to: exactly the
//! faults it lists (by kind, in the order raised) and whether the exercise is finished at the end. Each
//! `[[input]]` entry's held controls (pedals and clutch, steering and `steer_from_wheel`, handbrake, horn, starter,
//! lever, `tipping_up` and `tipping_down`, look) hold from its tick until the next entry, and a control it leaves out
//! is at rest, as in the input of before; its presses (`press = ["drive", "indicate_left"]`) and `reset = true` act
//! at that tick only. A drive on
//! a road network names the network's pack (`world`, found as `<name>.network` in a folder of packs) and the rules
//! profile. Every scenario says which other drivers it has, whatever its exercise says: `traffic = "none"`, or their
//! data file and the drive's traffic seed (`traffic = { data = "../traffic/default.toml", seed = 7 }`, on a road
//! network only). The engine runs at the start, and after a reset, unless the scenario says `engine = "off"`.
//! Examples: `data/scenarios/`.

use serde::Deserialize;
use sim_core::{
    EngineAtStart, Exercise, Input, Lever, Look, Presses, Profile, RoadMap, SimConfig,
    TrafficChoice, TrafficConfig, TrafficSetup, VehicleParams, WorldConfig, pedal_from_fraction,
};
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub seed: u64,
    /// Paths of the vehicle, exercise and rules files, relative to the scenario file.
    pub vehicle: String,
    pub exercise: String,
    pub rules: String,
    /// The road network's pack name, and the rules profile's file relative to the scenario file.
    #[serde(default)]
    pub world: Option<String>,
    #[serde(default)]
    pub profile: Option<String>,
    /// The other drivers on the road network: none, or their data file (relative to the scenario file) and the
    /// drive's traffic seed; none without a road network. Never the exercise's: a recorded drive keeps the traffic it
    /// was recorded in.
    pub traffic: TrafficChoice,
    /// Whether the engine runs at the start: "running", as without the line, or "off".
    #[serde(default)]
    pub engine: EngineAtStart,
    /// Number of ticks to run.
    pub ticks: u64,
    /// The keys of the faults the drive must raise, in the order raised; `[]` for a clean drive.
    pub expect_faults: Vec<String>,
    /// Whether the exercise must be finished after the last tick.
    pub expect_finished: bool,
    #[serde(default)]
    pub input: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub tick: u64,
    /// 0 to 1.
    #[serde(default)]
    pub throttle: f32,
    /// 0 to 1.
    #[serde(default)]
    pub brake: f32,
    /// 0 (released) to 1 (pressed).
    #[serde(default)]
    pub clutch: f32,
    /// -1 (left) to 1 (right).
    #[serde(default)]
    pub steer: f32,
    #[serde(default)]
    pub steer_from_wheel: bool,
    #[serde(default)]
    pub handbrake: bool,
    #[serde(default)]
    pub horn: bool,
    #[serde(default)]
    pub starter: bool,
    /// none, neutral, 1 to 8 or reverse.
    #[serde(default)]
    pub lever: Lever,
    #[serde(default)]
    pub tipping_up: bool,
    #[serde(default)]
    pub tipping_down: bool,
    /// ahead, left_shoulder, left_mirror, centre_mirror, right_mirror or right_shoulder.
    #[serde(default)]
    pub look: Look,
    /// Names of the presses at this tick (see `Presses::NAMED`).
    #[serde(default)]
    pub press: Vec<String>,
    #[serde(default)]
    pub reset: bool,
}

impl Scenario {
    pub fn parse(text: &str) -> Result<Scenario, String> {
        let scenario: Scenario = toml::from_str(text).map_err(|e| e.to_string())?;
        if scenario
            .input
            .windows(2)
            .any(|pair| pair[0].tick >= pair[1].tick)
        {
            return Err("input entries must be in increasing tick order".to_string());
        }
        for entry in &scenario.input {
            presses(entry)?;
        }
        if let Some(unknown) = scenario
            .expect_faults
            .iter()
            .find(|key| sim_core::FaultKind::from_key(key).is_none())
        {
            return Err(format!("no fault kind is called {unknown:?}"));
        }
        if scenario.traffic != TrafficChoice::None && scenario.world.is_none() {
            return Err("traffic drives on a road network: `traffic` needs `world`".to_string());
        }
        Ok(scenario)
    }

    /// Reads the scenario file at `path` and the vehicle, exercise and rules files it names (and its road network
    /// from the folder of packs `worlds`, with its profile and its traffic), and builds the simulation's
    /// configuration.
    pub fn load(
        path: &Path,
        worlds: &Path,
    ) -> Result<(Scenario, SimConfig, Option<Arc<RoadMap>>), String> {
        let read = |path: &Path| {
            std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let scenario =
            Scenario::parse(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        let folder = path.parent().unwrap_or(Path::new("."));
        let named = |file: &str| {
            let path = folder.join(file);
            read(&path).map(|text| (path, text))
        };
        let in_file = |path: &Path, e: String| format!("{}: {e}", path.display());
        let (path, text) = named(&scenario.vehicle)?;
        let mut vehicle = VehicleParams::from_toml(&text).map_err(|e| in_file(&path, e))?;
        vehicle.engine_at_start = Some(scenario.engine);
        let (path, text) = named(&scenario.exercise)?;
        let exercise = Exercise::from_toml(&text).map_err(|e| in_file(&path, e))?;
        let (path, text) = named(&scenario.rules)?;
        let rules = SimConfig::rules_from_toml(&vehicle, &text).map_err(|e| in_file(&path, e))?;
        let (mut world, road) = match (&scenario.world, &scenario.profile) {
            (None, None) => (None, None),
            (Some(name), Some(profile)) => {
                let pack = worlds.join(format!("{name}.network"));
                let bytes = std::fs::read(&pack).map_err(|e| format!("{}: {e}", pack.display()))?;
                let map = sim_core::road_network::pack::unpack(&bytes)
                    .map_err(|e| format!("{}: {e}", pack.display()))?;
                let (path, text) = named(profile)?;
                let profile = Profile::from_toml(&text).map_err(|e| in_file(&path, e))?;
                (Some(WorldConfig::new(&map, profile)), Some(Arc::new(map)))
            }
            _ => return Err("a road network needs both `world` and `profile`".to_string()),
        };
        // `parse` refuses traffic without a world.
        if let Some(world) = world.as_mut() {
            world.traffic = traffic_setup(&scenario.traffic, folder)?;
        }
        Ok((
            scenario,
            SimConfig {
                vehicle,
                exercise,
                rules,
                world,
            },
            road,
        ))
    }

    /// The input of every tick, from 0 to `ticks - 1`; presses and a reset mark the tick their entry starts at.
    pub fn inputs(&self) -> Vec<Input> {
        let mut current = Input::default();
        let mut next = 0;
        (0..self.ticks)
            .map(|tick| {
                let mut input = current;
                if let Some(entry) = self.input.get(next).filter(|entry| entry.tick == tick) {
                    current = Input {
                        clutch: pedal_from_fraction(entry.clutch),
                        steer_from_wheel: entry.steer_from_wheel,
                        horn: entry.horn,
                        starter: entry.starter,
                        lever: entry.lever,
                        tipping_up: entry.tipping_up,
                        tipping_down: entry.tipping_down,
                        look: entry.look,
                        ..Input::from_fractions(
                            entry.throttle,
                            entry.brake,
                            entry.steer,
                            entry.handbrake,
                        )
                    };
                    input = Input {
                        presses: presses(entry).expect("checked when parsed"),
                        reset: entry.reset,
                        ..current
                    };
                    next += 1;
                }
                input
            })
            .collect()
    }
}

/// The traffic a choice gives a world: none, or the numbers of its data file, read relative to `folder` (the folder
/// of the file that made the choice), with its seed. A data file it cannot read or parse is refused by name.
pub fn traffic_setup(
    choice: &TrafficChoice,
    folder: &Path,
) -> Result<Option<TrafficSetup>, String> {
    let TrafficChoice::Data { data, seed } = choice else {
        return Ok(None);
    };
    let path = folder.join(data);
    let in_file = |e: String| format!("{}: {e}", path.display());
    let text = std::fs::read_to_string(&path).map_err(|e| in_file(e.to_string()))?;
    let config = TrafficConfig::from_toml(&text).map_err(in_file)?;
    Ok(Some(TrafficSetup {
        config,
        seed: *seed,
    }))
}

fn presses(entry: &Entry) -> Result<Presses, String> {
    entry.press.iter().try_fold(Presses::NONE, |all, name| {
        Presses::from_name(name)
            .map(|press| all.with(press))
            .ok_or_else(|| format!("tick {}: no press is called {name:?}", entry.tick))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::PEDAL_FULL;

    /// The lines every scenario needs, before its own.
    const HEAD: &str = "seed = 1\nvehicle = \"v\"\nexercise = \"e\"\nrules = \"r\"\ntraffic = \"none\"\n\
                        ticks = 5\nexpect_faults = []\nexpect_finished = false\n";

    #[test]
    fn entries_hold_until_the_next_and_presses_and_resets_last_one_tick() {
        let scenario = Scenario::parse(&format!(
            "{HEAD}[[input]]\ntick = 1\nthrottle = 1.0\nlook = \"left_mirror\"\npress = [\"drive\", \"lights\"]\n\
             [[input]]\ntick = 3\nbrake = 0.5\nreset = true\nhorn = true\n",
        ))
        .unwrap();
        let inputs = scenario.inputs();
        assert_eq!(inputs.len(), 5);
        assert_eq!(inputs[0], Input::default());
        let held = Input {
            look: Look::LeftMirror,
            ..Input::from_fractions(1.0, 0.0, 0.0, false)
        };
        assert_eq!(
            inputs[1],
            Input {
                presses: Presses::DRIVE.with(Presses::LIGHTS),
                ..held
            }
        );
        assert_eq!(inputs[2], held);
        let braking = Input {
            horn: true,
            ..Input::from_fractions(0.0, 0.5, 0.0, false)
        };
        assert_eq!(
            inputs[3],
            Input {
                reset: true,
                ..braking
            }
        );
        assert_eq!(inputs[4], braking);
    }

    #[test]
    fn an_entry_takes_the_new_controls_and_one_without_them_is_todays_input() {
        let scenario = Scenario::parse(&format!(
            "{}[[input]]\ntick = 1\nstarter = true\nclutch = 0.25\nlever = \"3\"\n\
             press = [\"gear_up\", \"gear_down\", \"range\", \"split\", \"ignition\", \"coupling\", \"supports\", \
             \"lift_axle\"]\n\
             [[input]]\ntick = 3\nsteer_from_wheel = true\nclutch = 0.5\nlever = \"neutral\"\n\
             [[input]]\ntick = 5\ntipping_up = true\nclutch = 0.75\nlever = \"reverse\"\n\
             [[input]]\ntick = 7\ntipping_down = true\nclutch = 1.5\nlever = \"8\"\n\
             [[input]]\ntick = 9\n",
            HEAD.replace("ticks = 5", "ticks = 12")
        ))
        .unwrap();
        let inputs = scenario.inputs();
        assert_eq!(inputs.len(), 12);
        let rest = Input::default();
        // Each entry sets one flag, a clutch and a level of its own; the clutch past 1 is clamped, as the pedals are.
        let held = [
            (
                1,
                Input {
                    starter: true,
                    clutch: pedal_from_fraction(0.25),
                    lever: Lever::Slot3,
                    ..rest
                },
            ),
            (
                3,
                Input {
                    steer_from_wheel: true,
                    clutch: pedal_from_fraction(0.5),
                    lever: Lever::Neutral,
                    ..rest
                },
            ),
            (
                5,
                Input {
                    tipping_up: true,
                    clutch: pedal_from_fraction(0.75),
                    lever: Lever::Reverse,
                    ..rest
                },
            ),
            (
                7,
                Input {
                    tipping_down: true,
                    clutch: PEDAL_FULL,
                    lever: Lever::Slot8,
                    ..rest
                },
            ),
        ];
        let new_presses = Presses::NAMED[9..]
            .iter()
            .fold(Presses::NONE, |all, (_, press)| all.with(*press));
        assert_eq!(inputs[0], rest);
        for (tick, input) in held {
            let presses = if tick == 1 {
                new_presses
            } else {
                Presses::NONE
            };
            assert_eq!(inputs[tick], Input { presses, ..input }, "tick {tick}");
            assert_eq!(inputs[tick + 1], input, "tick {}", tick + 1);
        }
        // An entry without the new keys is the input of today.
        for (tick, input) in inputs.iter().enumerate().skip(9) {
            assert_eq!(*input, rest, "tick {tick}");
        }
        let lever = format!("{HEAD}[[input]]\ntick = 0\nlever = \"9\"\n");
        let refused = Scenario::parse(&lever).unwrap_err();
        assert!(refused.contains("unknown variant `9`"), "{refused}");
    }

    #[test]
    fn unordered_entries_unknown_keys_presses_and_fault_kinds_are_refused() {
        let unordered = format!("{HEAD}[[input]]\ntick = 3\n[[input]]\ntick = 2\n");
        assert!(Scenario::parse(&unordered).is_err());
        assert!(Scenario::parse(&format!("{HEAD}speed = 3\n")).is_err());
        let press = format!("{HEAD}[[input]]\ntick = 0\npress = [\"fly\"]\n");
        assert!(Scenario::parse(&press).unwrap_err().contains("fly"));
        let kind = HEAD.replace("expect_faults = []", "expect_faults = [\"too_slow\"]");
        assert!(Scenario::parse(&kind).unwrap_err().contains("too_slow"));
    }

    #[test]
    fn a_scenario_says_whether_the_engine_runs_at_the_start_and_one_that_does_not_has_it_running() {
        let engine =
            |line: &str| Scenario::parse(&format!("{HEAD}{line}")).map(|scenario| scenario.engine);
        assert_eq!(engine("engine = \"off\"\n"), Ok(EngineAtStart::Off));
        assert_eq!(engine("engine = \"running\"\n"), Ok(EngineAtStart::Running));
        assert_eq!(engine(""), Ok(EngineAtStart::Running));
        let refused = engine("engine = \"stalled\"\n").unwrap_err();
        assert!(refused.contains("unknown variant `stalled`"), "{refused}");
    }

    #[test]
    fn a_scenario_with_traffic_names_its_data_and_seed_and_one_without_a_world_is_refused() {
        let world = "world = \"district\"\nprofile = \"p\"\n";
        let traffic = "traffic = { data = \"../traffic/default.toml\", seed = 7 }\n";
        // `HEAD` says "none"; these say their traffic in its place.
        let saying = |line: &str| HEAD.replace("traffic = \"none\"\n", line);
        let scenario = Scenario::parse(&format!("{}{world}", saying(traffic))).unwrap();
        assert_eq!(
            scenario.traffic,
            TrafficChoice::Data {
                data: "../traffic/default.toml".to_string(),
                seed: 7
            }
        );
        let alone = Scenario::parse(&format!("{HEAD}{world}")).unwrap();
        assert_eq!(alone.traffic, TrafficChoice::None);
        let refused = Scenario::parse(&saying(traffic)).unwrap_err();
        assert!(
            refused.contains("traffic") && refused.contains("world"),
            "{refused}"
        );
        let unknown = traffic.replace("seed = 7", "seed = 7, density = 2");
        let unknown = Scenario::parse(&format!("{}{world}", saying(&unknown))).unwrap_err();
        assert!(unknown.contains("density"), "{unknown}");
        // T-2101: every scenario says its traffic.
        let silent = Scenario::parse(&format!("{}{world}", saying(""))).unwrap_err();
        assert!(silent.contains("traffic"), "{silent}");
    }
}
