//! The `[drivetrain]` table of a vehicle's file: the scheme, what each scheme takes, and what is refused.
//! `vehicle/params.rs` makes it part of the file.
//!
//! The limits are guards, far outside any vehicle: with them every number the drivetrain works out is finite, for any
//! input and any speed of the body, and a tick stays cheap with an edited file or snapshot.

use serde::{Deserialize, Serialize};

/// The largest engine speed, in a file and in the state, in revolutions a minute.
pub(super) const MAX_RPM: f32 = 100_000.0;
/// The largest torque, in newton metres; the governor's strength, for each radian a second, has the same limit.
const MAX_TORQUE: f32 = 100_000.0;
const MIN_INERTIA: f32 = 0.001;
const MAX_INERTIA: f32 = 1000.0;
/// Of a gear, of reverse and of the final drive.
const MIN_RATIO: f32 = 0.01;
const MAX_RATIO: f32 = 100.0;
const MAX_POINTS: usize = 32;
/// The slots of a lever.
const MAX_GEARS: usize = 8;
/// The smallest wheel an engine may turn, in metres: the gearbox turns at the vehicle's speed over it.
pub const MIN_RADIUS_M: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scheme {
    /// A force and a power at the wheels: no gears and no engine speed.
    AutomaticV0,
    /// An engine, a clutch pedal, and a lever with slots.
    Manual,
}

/// Whether the engine runs when a drive starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineAtStart {
    #[default]
    Running,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StarterLock {
    ParkOrNeutral,
    Clutch,
    Neutral,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Starter {
    pub lock: StarterLock,
    pub time_s: f32,
    pub speed_rpm: Option<f32>,
    pub wait_s: Option<f32>,
    pub wait_factor: Option<f32>,
}

/// Round the rate first: the reciprocal of DT lies just below 60. A positive duration lasts at least one tick.
fn ticks(seconds: f32) -> u16 {
    (seconds * (1.0 / crate::DT).round()).round().max(1.0) as u16
}

impl Starter {
    pub(super) fn speed(&self) -> f32 {
        self.speed_rpm.unwrap_or(0.0) * super::RPM
    }

    pub(super) fn wait(&self) -> u16 {
        self.wait_s.map_or(0, ticks)
    }

    pub(super) fn duration(&self, wait_lit: bool) -> u16 {
        if wait_lit {
            ticks(self.time_s * self.wait_factor.unwrap_or(1.0))
        } else {
            ticks(self.time_s)
        }
    }

    fn check(&self, engine: Option<&Engine>) -> Result<(), String> {
        let entry = "drivetrain.starter.";
        match engine {
            None => {
                let found = match self.lock {
                    StarterLock::ParkOrNeutral => None,
                    StarterLock::Clutch => Some("clutch"),
                    StarterLock::Neutral => Some("neutral"),
                };
                if let Some(lock) = found {
                    return Err(format!(
                        "{entry}lock must be park_or_neutral with the scheme automatic_v0, found {lock}"
                    ));
                }
                if let Some(speed) = self.speed_rpm {
                    return Err(format!(
                        "{entry}speed_rpm is the scheme manual's, found {speed} with the scheme automatic_v0"
                    ));
                }
            }
            Some(engine) => {
                if self.lock == StarterLock::ParkOrNeutral {
                    return Err(format!(
                        "{entry}lock must be clutch or neutral with the scheme manual, found park_or_neutral"
                    ));
                }
                let speed = self.speed_rpm.ok_or_else(|| {
                    format!("{entry}speed_rpm must be given with the scheme manual, found none")
                })?;
                above_zero(entry, &[("speed_rpm", speed)], MAX_RPM)?;
                let stall = engine.stall_rpm;
                if speed >= stall {
                    return Err(format!(
                        "{entry}speed_rpm must be below stall_rpm, found {speed} against {stall}"
                    ));
                }
            }
        }
        above_zero(entry, &[("time_s", self.time_s)], 60.0)?;
        match (self.wait_s, self.wait_factor) {
            (None, None) => {}
            (Some(_), None) => {
                return Err(format!(
                    "{entry}wait_factor must be given with wait_s, found none"
                ));
            }
            (None, Some(_)) => {
                return Err(format!(
                    "{entry}wait_s must be given with wait_factor, found none"
                ));
            }
            (Some(wait), Some(factor)) => {
                above_zero(entry, &[("wait_s", wait)], 60.0)?;
                if !(factor > 1.0 && factor <= 10.0) {
                    return Err(format!(
                        "{entry}wait_factor must be above 1 and at most 10, found {factor}"
                    ));
                }
                let ordinary = self.duration(false);
                let extended = self.duration(true);
                if extended <= ordinary {
                    return Err(format!(
                        "{entry}wait_factor must lengthen the start, found {extended} ticks against {ordinary}"
                    ));
                }
            }
        }
        Ok(())
    }
}

/// The three numbers are the scheme `automatic_v0`'s and the three tables the scheme `manual`'s: a file gives those of
/// its scheme and no others.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrivetrainParams {
    pub scheme: Scheme,
    #[serde(default)]
    pub max_force_n: f32,
    #[serde(default)]
    pub max_power_kw: f32,
    #[serde(default)]
    pub reverse_max_speed_kmh: f32,
    #[serde(default)]
    pub engine: Option<Engine>,
    #[serde(default)]
    pub clutch: Option<Clutch>,
    #[serde(default)]
    pub gearbox: Option<Gearbox>,
    pub starter: Option<Starter>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    pub idle_rpm: f32,
    /// A running engine that turns slower stops.
    pub stall_rpm: f32,
    /// Above it the full torque is cut.
    pub max_rpm: f32,
    pub inertia_kgm2: f32,
    /// What the idle governor adds for each radian a second below idle, and at most.
    pub governor_nm_per_rad_s: f32,
    pub governor_max_nm: f32,
    /// The torque with the accelerator all the way down: points of a speed, in revolutions a minute, and the torque.
    pub full_torque_nm: Vec<[f32; 2]>,
    /// The torque that holds the engine back with the accelerator released, in the same form.
    pub holding_torque_nm: Vec<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clutch {
    pub max_torque_nm: f32,
    /// Of the pedal's travel: at the first and below it passes its largest torque, at the second and above none.
    pub bite_range: [f32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gearbox {
    /// The forward gears', the first gear first.
    pub ratios: Vec<f32>,
    pub reverse_ratio: f32,
    pub final_drive: f32,
    pub efficiency: f32,
    /// A slot is taken without the clutch when the engine's speed is within this of the gear's.
    pub window_rpm: f32,
}

impl DrivetrainParams {
    /// Whether the scheme has an engine with a speed of its own, which a clutch joins to the wheels.
    pub fn has_engine(&self) -> bool {
        self.scheme == Scheme::Manual
    }

    /// A manual's three tables.
    pub(super) fn manual(&self) -> Option<(&Engine, &Clutch, &Gearbox)> {
        Some((
            self.engine.as_ref()?,
            self.clutch.as_ref()?,
            self.gearbox.as_ref()?,
        ))
    }

    /// Refuses a table the drivetrain could not run, naming the first wrong value.
    pub fn check(&self) -> Result<(), String> {
        let numbers = [
            ("max_force_n", self.max_force_n),
            ("max_power_kw", self.max_power_kw),
            ("reverse_max_speed_kmh", self.reverse_max_speed_kmh),
        ];
        let tables = [
            ("engine", self.engine.is_some()),
            ("clutch", self.clutch.is_some()),
            ("gearbox", self.gearbox.is_some()),
        ];
        match self.scheme {
            Scheme::AutomaticV0 => {
                if let Some((name, _)) = tables.iter().find(|(_, given)| *given) {
                    return Err(format!(
                        "drivetrain.{name} is the scheme manual's, found with the scheme automatic_v0"
                    ));
                }
                let positive = |value: f32| value > 0.0 && value.is_finite();
                refuse("drivetrain.", &numbers, positive, "be a positive number")
            }
            Scheme::Manual => {
                if let Some((name, value)) = numbers.iter().find(|(_, value)| *value != 0.0) {
                    return Err(format!(
                        "drivetrain.{name} is the scheme automatic_v0's, found {value} with the scheme manual"
                    ));
                }
                if let Some((name, _)) = tables.iter().find(|(_, given)| !*given) {
                    return Err(format!(
                        "drivetrain.{name} must be given with the scheme manual, found none"
                    ));
                }
                self.manual().map_or(Ok(()), |(engine, clutch, gearbox)| {
                    engine.check()?;
                    clutch.check()?;
                    gearbox.check()
                })
            }
        }?;
        self.starter
            .as_ref()
            .ok_or_else(|| "drivetrain.starter must be given, found none".to_string())?
            .check(self.engine.as_ref())
    }

    pub(super) fn firing_speed(&self) -> f32 {
        self.engine
            .as_ref()
            .map_or(0.0, |engine| engine.stall_rpm * super::RPM)
    }

    pub(super) fn starter(&self) -> &Starter {
        self.starter
            .as_ref()
            .expect("a checked drivetrain has a starter")
    }
}

impl Engine {
    fn check(&self) -> Result<(), String> {
        let entry = "drivetrain.engine.";
        let (stall, idle, max) = (self.stall_rpm, self.idle_rpm, self.max_rpm);
        let speeds = [("idle_rpm", idle), ("stall_rpm", stall), ("max_rpm", max)];
        above_zero(entry, &speeds, MAX_RPM)?;
        for (name, low, above, high) in [
            ("stall_rpm", stall, "idle_rpm", idle),
            ("idle_rpm", idle, "max_rpm", max),
        ] {
            if low >= high {
                return Err(format!(
                    "{entry}{name} must be below {above}, found {low} against {high}"
                ));
            }
        }
        from_to(
            entry,
            &[("inertia_kgm2", self.inertia_kgm2)],
            MIN_INERTIA,
            MAX_INERTIA,
        )?;
        let governor = [
            ("governor_nm_per_rad_s", self.governor_nm_per_rad_s),
            ("governor_max_nm", self.governor_max_nm),
        ];
        from_to(entry, &governor, 0.0, MAX_TORQUE)?;
        check_points("full_torque_nm", &self.full_torque_nm)?;
        check_points("holding_torque_nm", &self.holding_torque_nm)
    }
}

/// What holds of a torque table's points.
fn check_points(name: &str, points: &[[f32; 2]]) -> Result<(), String> {
    if !(1..=MAX_POINTS).contains(&points.len()) {
        return Err(format!(
            "drivetrain.engine.{name} must have 1 to {MAX_POINTS} points, found {}",
            points.len()
        ));
    }
    let mut before = None;
    for (index, [speed, torque]) in points.iter().enumerate() {
        let entry = format!("drivetrain.engine.{name} point {}: ", index + 1);
        from_to(&entry, &[("its speed", *speed)], 0.0, MAX_RPM)?;
        from_to(&entry, &[("its torque", *torque)], 0.0, MAX_TORQUE)?;
        if let Some(before) = before.filter(|before| speed <= before) {
            return Err(format!(
                "{entry}its speed must be above the point before, found {speed} after {before}"
            ));
        }
        before = Some(*speed);
    }
    Ok(())
}

impl Clutch {
    fn check(&self) -> Result<(), String> {
        above_zero(
            "drivetrain.clutch.",
            &[("max_torque_nm", self.max_torque_nm)],
            MAX_TORQUE,
        )?;
        let [low, high] = self.bite_range;
        if !(low >= 0.0 && low < high && high <= 1.0) {
            return Err(format!(
                "drivetrain.clutch.bite_range must be two rising pedal travels from 0 to 1, found {:?}",
                self.bite_range
            ));
        }
        Ok(())
    }
}

impl Gearbox {
    fn check(&self) -> Result<(), String> {
        let entry = "drivetrain.gearbox.";
        if !(1..=MAX_GEARS).contains(&self.ratios.len()) {
            return Err(format!(
                "{entry}ratios must have 1 to {MAX_GEARS} gears, found {}",
                self.ratios.len()
            ));
        }
        for (index, ratio) in self.ratios.iter().enumerate() {
            let name = format!("ratios: gear {}", index + 1);
            from_to(entry, &[(&name, *ratio)], MIN_RATIO, MAX_RATIO)?;
        }
        let ratios = [
            ("reverse_ratio", self.reverse_ratio),
            ("final_drive", self.final_drive),
        ];
        from_to(entry, &ratios, MIN_RATIO, MAX_RATIO)?;
        above_zero(entry, &[("efficiency", self.efficiency)], 1.0)?;
        from_to(entry, &[("window_rpm", self.window_rpm)], 0.0, MAX_RPM)
    }
}

/// The torque a table gives at a speed in revolutions a minute: straight lines between its points, and its ends held.
pub(super) fn torque_at(points: &[[f32; 2]], rpm: f32) -> f32 {
    let mut before: Option<[f32; 2]> = None;
    for &[speed, torque] in points {
        if speed > rpm {
            return before.map_or(torque, |[speed_before, torque_before]| {
                let share = (rpm - speed_before) / (speed - speed_before);
                torque_before + (torque - torque_before) * share
            });
        }
        before = Some([speed, torque]);
    }
    before.map_or(0.0, |[_, torque]| torque)
}

/// Refuses the first of `values`, named after `entry`, that is not above zero and at most `max`. Like the one below, it
/// is written so that NaN fails too.
fn above_zero(entry: &str, values: &[(&str, f32)], max: f32) -> Result<(), String> {
    let holds = |value: f32| value > 0.0 && value <= max;
    refuse(
        entry,
        values,
        holds,
        &format!("be above 0 and at most {max}"),
    )
}

fn from_to(entry: &str, values: &[(&str, f32)], min: f32, max: f32) -> Result<(), String> {
    let holds = |value: f32| (min..=max).contains(&value);
    refuse(entry, values, holds, &format!("be from {min} to {max}"))
}

fn refuse(
    entry: &str,
    values: &[(&str, f32)],
    holds: impl Fn(f32) -> bool,
    rule: &str,
) -> Result<(), String> {
    match values.iter().find(|(_, value)| !holds(*value)) {
        Some((name, value)) => Err(format!("{entry}{name} must {rule}, found {value}")),
        None => Ok(()),
    }
}
