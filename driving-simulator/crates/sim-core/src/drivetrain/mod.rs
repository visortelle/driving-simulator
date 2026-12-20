//! The drivetrain: the ignition, the engine, the clutch and the gearbox as state, and the force they give the driven
//! wheels in a tick (SPEC-sim-vehicles, *The drivetrain*). It knows no physics type: the vehicle hands it the body's
//! forward speed and shares its force among the wheels. `tests/drivetrain_alone.rs` compiles it without the rest.
//!
//! An engine's speed is in radians a second here, and in revolutions a minute in a file.

mod params;
#[cfg(test)]
mod params_tests;
#[cfg(test)]
mod tests;

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

pub use params::{DrivetrainParams, EngineAtStart, MIN_RADIUS_M, Scheme};

use crate::{DT, Input, Lever, Presses};
use params::{Clutch, Engine, Gearbox, MAX_RPM, StarterLock, torque_at};

/// Below this speed (m/s) the selector may move into P, or into a direction against the motion; and a lever into R.
const STOPPED_SPEED: f32 = 0.3;
/// Brake pedal position that counts as pressed for leaving P.
const PEDAL_PRESSED: f32 = 0.1;
const KMH: f32 = 1.0 / 3.6;
/// Radians a second in one revolution a minute.
const RPM: f32 = TAU / 60.0;
/// An engine turns no faster, whatever turns it.
const CEILING: f32 = MAX_RPM * RPM;
/// The fastest the body may turn the wheels, in m/s, so that the gearbox's speed is a number.
const MAX_SPEED: f32 = 1_000_000.0;

/// The automatic selector's positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selector {
    /// The transmission is locked: the driven wheels hold the car.
    Park,
    Reverse,
    Neutral,
    Drive,
}

/// A gear of a gearbox with a lever. The first forward gear is `Forward(1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gear {
    Neutral,
    Forward(u8),
    Reverse,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum GearboxState {
    Selector(Selector),
    /// The gear taken, and the slot asked for, which is taken as soon as the clutch or the speeds allow it.
    Lever {
        taken: Gear,
        asked: Gear,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum EngineState {
    Stopped,
    /// Ticks turned without interruption, and whether the wait lamp was lit on the first.
    Turning {
        turned: u16,
        wait_lit: bool,
    },
    Running,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngineLamps {
    pub battery: bool,
    pub oil: bool,
    pub engine: bool,
    pub wait: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarterRefusal {
    IgnitionOff,
    Running,
    Selector,
    Clutch,
    Neutral,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drivetrain {
    ignition: bool,
    engine: EngineState,
    /// Ticks left on the diesel wait lamp.
    preheat: u16,
    /// Last level, including refused starts. An uninterrupted hold is one press.
    starter_held: bool,
    /// A manual's pedal is at or beyond the end of the bite.
    clutch_open: bool,
    /// Radians a second: 0 while the engine is stopped, and always for the scheme automatic_v0.
    engine_speed: f32,
    /// The clutch held as the last tick ended: the next one begins at the speed the body turns the gearbox at.
    held: bool,
    gearbox: GearboxState,
}

/// What a tick gives the driven wheels, all of them together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    /// The gear's: 1 forwards, -1 backwards, 0 in neutral and P.
    pub direction: f32,
    /// The force that drives the vehicle along its direction, and the one that holds it back, in newtons: neither is
    /// below zero, and at most one is above it.
    pub drive_n: f32,
    pub holding_n: f32,
    /// P locks the transmission.
    pub park_lock: bool,
}

/// Selector outcomes in press order, then any starting event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrivetrainEvent {
    Moved(Selector),
    Refused(Selector),
    EngineStarted,
    StarterRefused(StarterRefusal),
}

/// What the game can display and tests measure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrivetrainView {
    pub ignition: bool,
    pub running: bool,
    pub turning: bool,
    pub lamps: EngineLamps,
    /// Radians a second; 0 for the scheme automatic_v0, whose engine has no speed.
    pub engine_speed: f32,
    /// The gear's: 1 forwards, -1 backwards, 0 in neutral and P.
    pub direction: f32,
    /// The clutch held as the tick ended.
    pub held: bool,
    /// A lever's gear taken, and its slot asked for.
    pub taken: Option<Gear>,
    pub asked: Option<Gear>,
}

impl Drivetrain {
    /// At rest: the selector in P or the lever's gear neutral, and the engine as the drive's configuration says.
    pub fn new(params: &DrivetrainParams, at_start: EngineAtStart) -> Drivetrain {
        let running = at_start == EngineAtStart::Running;
        let idle = params.engine.as_ref();
        let idle = idle.map_or(0.0, |engine| engine.idle_rpm * RPM);
        Drivetrain {
            ignition: running,
            engine: if running {
                EngineState::Running
            } else {
                EngineState::Stopped
            },
            preheat: 0,
            starter_held: false,
            clutch_open: false,
            engine_speed: if running { idle } else { 0.0 },
            held: false,
            gearbox: match params.scheme {
                Scheme::AutomaticV0 => GearboxState::Selector(Selector::Park),
                Scheme::Manual => GearboxState::Lever {
                    taken: Gear::Neutral,
                    asked: Gear::Neutral,
                },
            },
        }
    }

    /// One tick: what the driver's `input` gives the wheels, whose radius is `radius_m`, while the body rolls forward
    /// at `speed` (m/s). Ignition acts before the force, the starter after the force and any gear change.
    pub fn step(
        &mut self,
        params: &DrivetrainParams,
        radius_m: f32,
        input: &Input,
        speed: f32,
        events: &mut Vec<DrivetrainEvent>,
    ) -> Push {
        if input.presses.contains(Presses::IGNITION) {
            self.ignition = !self.ignition;
            if self.ignition {
                self.preheat = params.starter().wait();
            } else {
                self.stop();
                self.preheat = 0;
            }
        } else {
            self.preheat = self.preheat.saturating_sub(1);
        }

        let push = match self.gearbox {
            GearboxState::Selector(selector) => {
                self.step_automatic(params, selector, input, speed, events)
            }
            GearboxState::Lever { taken, asked } => {
                self.step_manual(params, taken, asked, radius_m, input, speed)
            }
        };
        self.start(params, input.starter, events);
        push
    }

    fn stop(&mut self) {
        self.engine = EngineState::Stopped;
        self.engine_speed = 0.0;
        self.held = false;
    }

    /// The lock reads this tick's pedal and the gear actually taken, even when a change is pending.
    fn locked(&self, lock: StarterLock) -> Option<StarterRefusal> {
        match lock {
            StarterLock::ParkOrNeutral
                if !matches!(self.selector(), Selector::Park | Selector::Neutral) =>
            {
                Some(StarterRefusal::Selector)
            }
            StarterLock::Clutch if !self.clutch_open => Some(StarterRefusal::Clutch),
            StarterLock::Neutral if self.selector() != Selector::Neutral => {
                Some(StarterRefusal::Neutral)
            }
            _ => None,
        }
    }

    fn start(&mut self, params: &DrivetrainParams, held: bool, events: &mut Vec<DrivetrainEvent>) {
        let pressed = held && !self.starter_held;
        self.starter_held = held;
        if self.engine == EngineState::Running {
            if pressed {
                events.push(DrivetrainEvent::StarterRefused(StarterRefusal::Running));
            }
            return;
        }
        let starter = params.starter();
        let (turned, wait_lit) = match self.engine {
            EngineState::Turning { turned, wait_lit } => (turned, wait_lit),
            _ => (0, self.preheat > 0),
        };
        if !held {
            self.stop();
            return;
        }
        let refusal = if self.ignition {
            self.locked(starter.lock)
        } else {
            Some(StarterRefusal::IgnitionOff)
        };
        if let Some(reason) = refusal {
            if pressed || turned > 0 {
                events.push(DrivetrainEvent::StarterRefused(reason));
            }
            self.stop();
            return;
        }

        // At most 36,000 ticks. The first permitted tick counts, even on the tick of a stall.
        let turned = turned + 1;
        if turned == starter.duration(wait_lit) {
            self.engine = EngineState::Running;
            self.engine_speed = params.firing_speed();
            self.preheat = 0;
            self.held = false;
            events.push(DrivetrainEvent::EngineStarted);
        } else {
            self.engine = EngineState::Turning { turned, wait_lit };
            self.engine_speed = starter.speed();
        }
    }

    fn step_automatic(
        &mut self,
        params: &DrivetrainParams,
        mut selector: Selector,
        input: &Input,
        speed: f32,
        events: &mut Vec<DrivetrainEvent>,
    ) -> Push {
        let (throttle, brake) = (input.throttle_fraction(), input.brake_fraction());

        // The selector moves when pressed, if the car allows it: P only when stopped, R not while rolling forward,
        // D not while rolling backward, and out of P only with the brake pressed (the shift lock).
        for (press, wanted) in [
            (Presses::PARK, Selector::Park),
            (Presses::REVERSE, Selector::Reverse),
            (Presses::NEUTRAL, Selector::Neutral),
            (Presses::DRIVE, Selector::Drive),
        ] {
            if !input.presses.contains(press) || wanted == selector {
                continue;
            }
            let motion_allows = match wanted {
                Selector::Park => speed.abs() < STOPPED_SPEED,
                Selector::Reverse => speed < STOPPED_SPEED,
                Selector::Drive => speed > -STOPPED_SPEED,
                Selector::Neutral => true,
            };
            let lock_allows = selector != Selector::Park || brake > PEDAL_PRESSED;
            if motion_allows && lock_allows {
                selector = wanted;
                events.push(DrivetrainEvent::Moved(wanted));
            } else {
                events.push(DrivetrainEvent::Refused(wanted));
            }
        }
        self.gearbox = GearboxState::Selector(selector);

        let direction = self.direction();
        let speed_along = speed * direction;
        let mut traction = direction.abs()
            * throttle
            * params
                .max_force_n
                .min(params.max_power_kw * 1000.0 / speed_along.max(1.0));
        let over_reverse_limit =
            selector == Selector::Reverse && speed_along >= params.reverse_max_speed_kmh * KMH;
        if brake > 0.0 || over_reverse_limit || self.engine != EngineState::Running {
            traction = 0.0;
        }
        Push {
            direction,
            drive_n: traction,
            holding_n: 0.0,
            park_lock: selector == Selector::Park,
        }
    }

    fn step_manual(
        &mut self,
        params: &DrivetrainParams,
        taken: Gear,
        asked: Gear,
        radius_m: f32,
        input: &Input,
        speed: f32,
    ) -> Push {
        let (engine, clutch, gearbox) = params
            .manual()
            .expect("a checked manual has its three tables");
        let travel = input.clutch_fraction();
        self.clutch_open = travel >= clutch.bite_range[1];

        // A lever that has left its slot is in neutral until the next one is taken: with the clutch past its bite, or
        // where the engine turns at the gear's speed or near it; reverse only at a stand.
        let asked = slot_asked(asked, input, gearbox.ratios.len());
        let gear = if asked == taken {
            taken
        } else {
            self.held = false;
            let side = gear_side(speed, radius_m, total_ratio(gearbox, asked));
            let fits = (self.engine_speed - side).abs() <= gearbox.window_rpm * RPM;
            let stands = speed.abs() < STOPPED_SPEED;
            if (self.clutch_open || fits) && (stands || asked != Gear::Reverse) {
                asked
            } else {
                Gear::Neutral
            }
        };
        self.gearbox = GearboxState::Lever { taken: gear, asked };

        // The torque passed, above zero toward the wheels. A stopped engine only holds back.
        let ratio = total_ratio(gearbox, gear);
        let limit = if gear == Gear::Neutral {
            0.0
        } else {
            clutch_limit(clutch, travel)
        };
        let passed = if self.engine == EngineState::Running {
            let side = gear_side(speed, radius_m, ratio);
            self.turn_engine(engine, input.throttle_fraction(), side, limit)
        } else {
            -limit.min(torque_at(&engine.holding_torque_nm, 0.0))
        };
        let force = passed.abs() * ratio.abs() * gearbox.efficiency / radius_m;
        Push {
            direction: self.direction(),
            drive_n: if passed > 0.0 { force } else { 0.0 },
            holding_n: if passed < 0.0 { force } else { 0.0 },
            park_lock: false,
        }
    }

    /// A tick of a running engine, the gearbox turning its side of the clutch at `side` and the clutch passing at
    /// most `limit`: the mean of the torque passed, above zero toward the wheels. An engine that ends the tick below
    /// its stall speed has stopped, with the ignition on; what it passed in the tick, it passed.
    fn turn_engine(&mut self, engine: &Engine, accelerator: f32, side: f32, limit: f32) -> f32 {
        if self.held && limit > 0.0 {
            self.engine_speed = side;
        }
        let torque = engine_torque(engine, self.engine_speed, accelerator);
        let tick = clutch_tick(self.engine_speed, side, torque, limit, engine.inertia_kgm2);
        self.engine_speed = tick.speed.min(CEILING);
        self.held = tick.held;
        if self.engine_speed < engine.stall_rpm * RPM {
            self.stop();
        }
        tick.passed
    }

    /// The selector's position; for a lever, its gear's direction in the selector's words.
    pub fn selector(&self) -> Selector {
        match self.gearbox {
            GearboxState::Selector(selector) => selector,
            GearboxState::Lever { taken, .. } => match taken {
                Gear::Neutral => Selector::Neutral,
                Gear::Forward(_) => Selector::Drive,
                Gear::Reverse => Selector::Reverse,
            },
        }
    }

    fn direction(&self) -> f32 {
        match self.selector() {
            Selector::Drive => 1.0,
            Selector::Reverse => -1.0,
            Selector::Park | Selector::Neutral => 0.0,
        }
    }

    pub fn view(&self) -> DrivetrainView {
        let (taken, asked) = match self.gearbox {
            GearboxState::Selector(_) => (None, None),
            GearboxState::Lever { taken, asked } => (Some(taken), Some(asked)),
        };
        let running = self.engine == EngineState::Running;
        let warning = self.ignition && !running;
        DrivetrainView {
            ignition: self.ignition,
            running,
            turning: matches!(self.engine, EngineState::Turning { .. }),
            lamps: EngineLamps {
                battery: warning,
                oil: warning,
                engine: warning,
                wait: self.preheat > 0,
            },
            engine_speed: self.engine_speed,
            direction: self.direction(),
            held: self.held,
            taken,
            asked,
        }
    }

    /// Structural checks against the saved vehicle. The attempt's clock is checked separately, after the judge's.
    pub fn check(&self, params: &DrivetrainParams) -> Result<(), String> {
        let speed = self.engine_speed;
        let starter = params.starter();
        match (self.gearbox, params.manual()) {
            (GearboxState::Selector(_), None) => {
                if speed != 0.0 {
                    return Err(format!(
                        "the engine turns at {speed} rad/s, and the scheme automatic_v0 gives it no speed"
                    ));
                }
                if self.held || self.clutch_open {
                    return Err(
                        "the clutch is held or open, and the scheme automatic_v0 has none"
                            .to_string(),
                    );
                }
            }
            (GearboxState::Lever { taken, asked }, Some((engine, _, gearbox))) => {
                let gears = gearbox.ratios.len();
                for gear in [taken, asked] {
                    if let Gear::Forward(slot) = gear
                        && !(1..=gears).contains(&usize::from(slot))
                    {
                        return Err(format!("gear {slot} is none of the gearbox's {gears}"));
                    }
                }
                if taken != asked
                    && (taken != Gear::Neutral || (self.clutch_open && asked != Gear::Reverse))
                {
                    return Err(format!(
                        "gear {taken:?} taken with {asked:?} asked for, clutch open: {}",
                        self.clutch_open
                    ));
                }
                if self.held
                    && (self.engine != EngineState::Running
                        || taken == Gear::Neutral
                        || self.clutch_open)
                {
                    return Err("the clutch is held without a running engine in gear and the pedal short of the end of the bite".to_string());
                }
                let stall = engine.stall_rpm * RPM;
                if self.engine == EngineState::Running && !(stall..=CEILING).contains(&speed) {
                    return Err(format!(
                        "the running engine turns at {speed} rad/s, not from its stall speed, {stall}, to {CEILING}"
                    ));
                }
            }
            (GearboxState::Selector(_), Some(_)) => {
                return Err("the gearbox has a selector, with the scheme manual".to_string());
            }
            (GearboxState::Lever { .. }, None) => {
                return Err("the gearbox has a lever, with the scheme automatic_v0".to_string());
            }
        }

        let wait = starter.wait();
        let left = self.preheat;
        if left > wait || (left > 0 && (!self.ignition || self.engine == EngineState::Running)) {
            return Err(format!(
                "preheat {left} of {wait} ticks, ignition on: {}, engine {:?}",
                self.ignition, self.engine
            ));
        }
        let lock = self.locked(starter.lock);
        match self.engine {
            EngineState::Stopped => {
                if speed != 0.0 {
                    return Err(format!("the stopped engine turns at {speed} rad/s"));
                }
                if self.ignition && self.starter_held && lock.is_none() {
                    return Err(
                        "the engine is stopped with ignition on, starter held and lock satisfied"
                            .to_string(),
                    );
                }
            }
            EngineState::Running => {
                if !self.ignition {
                    return Err("the engine runs with the ignition off".to_string());
                }
            }
            EngineState::Turning { turned, wait_lit } => {
                if !self.ignition || !self.starter_held || lock.is_some() {
                    return Err(format!(
                        "starter turning with ignition on: {}, starter held: {}, lock refusal: {lock:?}",
                        self.ignition, self.starter_held
                    ));
                }
                let expected = starter.speed();
                if speed != expected {
                    return Err(format!(
                        "starter turns at {speed} rad/s, expected {expected}"
                    ));
                }
                let duration = starter.duration(wait_lit);
                if !(1..duration).contains(&turned) {
                    return Err(format!(
                        "starter has turned {turned} ticks, expected at least 1 and fewer than {duration}"
                    ));
                }
                // During a lit start, each tick spent turning consumes one of the original wait ticks.
                // The first dark tick of that turn must be at least its second.
                let linked = if !wait_lit {
                    left == 0
                } else if left == 0 {
                    wait > 0 && turned >= 2
                } else {
                    u64::from(left) + u64::from(turned) - 1 <= u64::from(wait)
                };
                if !linked {
                    return Err(format!(
                        "preheat {left} of {wait} ticks does not fit turn {turned} with initial wait lamp {wait_lit}"
                    ));
                }
            }
        }
        Ok(())
    }

    /// After `check`, apply the necessary timing bounds, without trying to recover a pedal history.
    /// The reset tick already counts as a step of the new attempt.
    pub fn check_steps(
        &self,
        params: &DrivetrainParams,
        at_start: EngineAtStart,
        steps: u64,
    ) -> Result<(), String> {
        if steps == 0 {
            return if *self == Self::new(params, at_start) {
                Ok(())
            } else {
                Err(format!(
                    "drivetrain at zero steps differs from its configured start {at_start:?}"
                ))
            };
        }
        if steps == 1
            && let GearboxState::Lever { taken, asked } = self.gearbox
        {
            let (engine, _, gearbox) = params.manual().expect("a checked lever is manual");
            // Before the first selection the car stands still and even reverse has no motion interlock.
            let before = if at_start == EngineAtStart::Running && self.ignition {
                engine.idle_rpm * RPM
            } else {
                0.0
            };
            let fits = self.clutch_open || before <= gearbox.window_rpm * RPM;
            let expected = if fits { asked } else { Gear::Neutral };
            if taken != expected {
                return Err(format!(
                    "first step takes {expected:?} with {asked:?} asked for, found {taken:?}"
                ));
            }
            if self.held && (self.engine_speed != 0.0 || engine.stall_rpm * RPM != 0.0) {
                return Err(format!(
                    "first step holds the clutch at {} rad/s, expected zero with zero stall speed",
                    self.engine_speed
                ));
            }
        }
        if !self.ignition {
            return Ok(());
        }
        let starter = params.starter();
        let off = at_start == EngineAtStart::Off;
        let reload = if off { 1 } else { 2 };
        let wait = u64::from(starter.wait());
        let ordinary = u64::from(starter.duration(false));
        // From off, either turn through the extended duration or wait and then turn.
        let fire = u64::from(starter.duration(true)).min(wait + ordinary);
        // A manual can also have a dark wait lamp because it just stalled.
        let dark = if params.has_engine() {
            (reload + wait).min(if off { fire + 1 } else { 1 })
        } else {
            reload + wait
        };
        let minimum = match self.engine {
            EngineState::Running if off => {
                if steps == fire
                    && (!self.starter_held
                        || self.locked(starter.lock).is_some()
                        || self.held
                        || self.engine_speed != params.firing_speed())
                {
                    return Err(format!(
                        "earliest firing at step {fire} needs the starter held, its lock satisfied, no clutch hold and {} rad/s",
                        params.firing_speed()
                    ));
                }
                fire
            }
            EngineState::Running => 1,
            _ if self.preheat > 0 => reload + wait - u64::from(self.preheat),
            EngineState::Turning {
                turned,
                wait_lit: true,
            } => (reload + wait).max(reload + u64::from(turned) - 1),
            EngineState::Turning {
                turned,
                wait_lit: false,
            } => dark + u64::from(turned) - 1,
            EngineState::Stopped => dark,
        };
        if steps < minimum {
            return Err(format!(
                "attempt age {steps}, {:?} with preheat {} needs at least {minimum} ticks",
                self.engine, self.preheat
            ));
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn set_turn(&mut self, turned: u16, wait_lit: bool, preheat: u16) {
        self.engine = EngineState::Turning { turned, wait_lit };
        self.preheat = preheat;
    }

    #[cfg(test)]
    pub fn set_pedals(&mut self, starter_held: bool, clutch_open: bool) {
        self.starter_held = starter_held;
        self.clutch_open = clutch_open;
    }

    #[cfg(test)]
    pub fn set_gear(&mut self, taken: Gear, asked: Gear, held: bool) {
        self.gearbox = GearboxState::Lever { taken, asked };
        self.held = held;
    }

    /// Puts the selector where a test wants it.
    #[cfg(test)]
    pub fn set_selector(&mut self, selector: Selector) {
        self.gearbox = GearboxState::Selector(selector);
    }

    /// Gives the engine a speed (tests damage a state with it).
    #[cfg(test)]
    pub fn set_engine_speed(&mut self, engine_speed: f32) {
        self.engine_speed = engine_speed;
    }
}

/// The slot asked for, when the one before was `asked`: the lever's; without a lever, a press's step along the row R,
/// N, 1 to the last of `gears`. A lever in a slot the gearbox lacks is in none of its slots.
fn slot_asked(asked: Gear, input: &Input, gears: usize) -> Gear {
    let slot = match input.lever {
        Lever::None => {
            let up = input.presses.contains(Presses::GEAR_UP);
            let down = input.presses.contains(Presses::GEAR_DOWN);
            return match (asked, up, down) {
                (Gear::Reverse, true, false) => Gear::Neutral,
                (Gear::Neutral, true, false) => Gear::Forward(1),
                (Gear::Forward(slot), true, false) if usize::from(slot) < gears => {
                    Gear::Forward(slot + 1)
                }
                (Gear::Forward(1), false, true) => Gear::Neutral,
                (Gear::Forward(slot), false, true) => Gear::Forward(slot - 1),
                (Gear::Neutral, false, true) => Gear::Reverse,
                _ => asked,
            };
        }
        Lever::Neutral => return Gear::Neutral,
        Lever::Reverse => return Gear::Reverse,
        Lever::Slot1 => 1,
        Lever::Slot2 => 2,
        Lever::Slot3 => 3,
        Lever::Slot4 => 4,
        Lever::Slot5 => 5,
        Lever::Slot6 => 6,
        Lever::Slot7 => 7,
        Lever::Slot8 => 8,
    };
    if usize::from(slot) <= gears {
        Gear::Forward(slot)
    } else {
        Gear::Neutral
    }
}

/// The turns of the engine for one of the wheels: below zero in reverse, 0 in neutral.
fn total_ratio(gearbox: &Gearbox, gear: Gear) -> f32 {
    let ratio = match gear {
        Gear::Neutral => 0.0,
        Gear::Forward(slot) => gearbox.ratios[usize::from(slot) - 1],
        Gear::Reverse => -gearbox.reverse_ratio,
    };
    ratio * gearbox.final_drive
}

/// How fast the gearbox turns its side of the clutch, in radians a second, with the body rolling forward at `speed`
/// (m/s): above zero where it rolls the way of its gear.
fn gear_side(speed: f32, radius_m: f32, ratio: f32) -> f32 {
    (speed.clamp(-MAX_SPEED, MAX_SPEED) / radius_m * ratio).clamp(-CEILING, CEILING)
}

/// What a tick's torque adds to an engine's speed.
fn speed_gained(net_nm: f32, inertia_kgm2: f32) -> f32 {
    net_nm / inertia_kgm2 * DT
}

/// The engine's own torque at `speed`: the accelerator's share of the full torque, less the rest's of the holding
/// torque, and what the idle governor adds below idle.
fn engine_torque(engine: &Engine, speed: f32, accelerator: f32) -> f32 {
    let rpm = speed / RPM;
    let full = if speed > engine.max_rpm * RPM {
        0.0
    } else {
        torque_at(&engine.full_torque_nm, rpm)
    };
    let holding = torque_at(&engine.holding_torque_nm, rpm);
    let below_idle = engine.idle_rpm * RPM - speed;
    let governor = (engine.governor_nm_per_rad_s * below_idle).clamp(0.0, engine.governor_max_nm);
    accelerator * full - (1.0 - accelerator) * holding + governor
}

/// The most torque the clutch passes with its pedal at `travel`.
fn clutch_limit(clutch: &Clutch, travel: f32) -> f32 {
    let [low, high] = clutch.bite_range;
    if travel >= high {
        0.0
    } else if travel <= low {
        clutch.max_torque_nm
    } else {
        clutch.max_torque_nm * ((high - travel) / (high - low))
    }
}

/// What a tick of a running engine and its clutch comes to.
#[derive(Debug)]
struct ClutchTick {
    /// The engine's, as the tick ends.
    speed: f32,
    /// The mean of the torque passed, above zero toward the wheels.
    passed: f32,
    held: bool,
}

/// A tick of an engine at `speed` that gives `torque`, with a clutch that passes `limit` at most and the gearbox
/// turning its other side at `side`. The clutch slips: it passes all it can from the faster side to the slower, until
/// the two meet. From there it holds and passes the engine's torque; or, where that is more than it can pass, slips on
/// the way the torque goes.
fn clutch_tick(speed: f32, side: f32, torque: f32, limit: f32, inertia: f32) -> ClutchTick {
    let gained = |passed: f32| speed_gained(torque - passed, inertia);
    if limit == 0.0 {
        return ClutchTick {
            speed: speed + gained(0.0),
            passed: 0.0,
            held: false,
        };
    }
    // What passes until the two meet, and the share of the tick that takes.
    let gap = side - speed;
    let (first, share) = if gap == 0.0 {
        (0.0, 0.0)
    } else {
        let slipping = if gap < 0.0 { limit } else { -limit };
        let step = gained(slipping);
        let meets = if gap < 0.0 { step <= gap } else { step >= gap };
        if !meets {
            return ClutchTick {
                speed: speed + step,
                passed: slipping,
                held: false,
            };
        }
        (slipping, gap / step)
    };
    let rest = 1.0 - share;
    let then = torque.clamp(-limit, limit);
    ClutchTick {
        speed: side + gained(then) * rest,
        passed: first * share + then * rest,
        held: then == torque,
    }
}
