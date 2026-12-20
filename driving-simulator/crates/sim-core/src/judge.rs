//! The fault engine, version 0. After every tick it judges the state just reached (the car's outline, speed and
//! steering, the selector, the brake pedal, the switches and the look memory) against the exercise and the rules
//! preset, and records each fault with its tick, kind, place, tier and points. Everything it remembers between
//! ticks (touches in progress, the motion phase, the turn in progress, the stretch over the speed limit, the
//! goal's progress) is in this struct, which is part of the snapshot. It reads no clock and no drawing setting:
//! the integer tick is its only time, so a drive is judged the same on every device and in every replay.
//!
//! An attempt ends at its goal (the selector put into P after moving, the slalom's finish line, standing still
//! after the stop signal, at the line or near the route's end; free driving has none) or at a fault whose score in
//! the rules preset ends the drive, as a contact with another vehicle does in the default preset. No fault restarts
//! an attempt: after the finish nothing more is judged until the next reset.

use serde::{Deserialize, Serialize};

use crate::controls::Controls;
use crate::exercise::{self, Compass, Goal};
use crate::rng::Rng;
use crate::road_network::{Link, RoadMap};
use crate::route::RoutePlan;
use crate::rules::{FaultKind, Rules, Tier, ticks};
use crate::street::{StreetJudge, Streets};
use crate::{DriveRules, Event, Exercise, Indicator, Manoeuvre, Selector, Side, fmath};

/// One fault: when, what, where, how serious. Its explanation is found under its kind's key.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fault {
    /// When it happened: the tick of the state in which it was raised, or, for a movement begun without its
    /// looks or indicator (raised once the move distance confirms the movement), the tick the movement began.
    pub tick: u64,
    pub kind: FaultKind,
    /// Where the car's centre was on the ground then, [x, z].
    pub position: [f32; 2],
    pub tier: Tier,
    pub points: u32,
    /// For a contact with another vehicle: the player's speed and the other's then, km/h.
    #[serde(default)]
    pub speeds_kmh: Option<[f32; 2]>,
}

/// The car's state after a tick, as the fault engine reads it.
pub struct Moment<'a> {
    pub now: u64,
    /// The body's outline on the ground, four corners in order.
    pub outline: [[f32; 2]; 4],
    /// The centre of mass on the ground, [x, z].
    pub centre: [f32; 2],
    /// Speed along the car's axis, m/s, negative backwards.
    pub speed: f32,
    /// Road-wheel angle, radians, positive right.
    pub steering: f32,
    pub selector: Selector,
    /// The brake pedal during the tick, 0 to 1.
    pub brake: f32,
    pub controls: &'a Controls,
    /// Contacts with other vehicles begun in this tick (slice 4).
    pub contacts: &'a [crate::traffic::Contact],
}

/// Below this speed (m/s) the car is at rest. A braked car on the flat ground moves under 1 mm/s in the solver, and
/// any creep a driver can hold is faster, so this is a measurement, not a rule: it is in no preset, and no preset can
/// make a moving car count as standing. The preset's standing time says how long the car must rest to have stopped.
pub(crate) const REST_SPEED: f32 = 0.005;

/// Whether every group of looks had one of its looks within the observation window before the moment.
pub(crate) fn observed(moment: &Moment, manoeuvre: Manoeuvre, drive: DriveRules<'_>) -> bool {
    let window = ticks(drive.preset.tolerances.observation_window_s);
    drive
        .groups(manoeuvre)
        .all(|mut group| group.any(|look| moment.controls.looked_within(look, moment.now, window)))
}

/// Whether the indicator has shown `side` for at least the preset's signal time at the moment.
pub(crate) fn signalled(moment: &Moment, side: Side, rules: &Rules) -> bool {
    let indicator = match side {
        Side::Left => Indicator::Left,
        Side::Right => Indicator::Right,
    };
    moment
        .controls
        .signalling(indicator, moment.now)
        .is_some_and(|shown| shown >= ticks(rules.tolerances.signal_min_s))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Motion {
    /// Stopped at `at` (the centre on the ground), or moving within the move distance of it; `start` is when it
    /// began to move, if it has.
    Still {
        at: [f32; 2],
        start: Option<Start>,
    },
    Forward,
    Backward,
}

/// The start of a movement from a standstill, before the move distance confirms it: when and where it began,
/// which way, and whether the looks (and, for the first move-off of an attempt, the indicator) were in place at that
/// moment. The movement is judged by this record, so looks taken after the car began to move do not count, and
/// looks taken just before still count however slowly it then moves.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Start {
    tick: u64,
    place: [f32; 2],
    forward: bool,
    observed: bool,
    signalled: bool,
}

/// A turn in progress: its side and the tick it began.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Turn {
    side: Side,
    since: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Progress {
    Free,
    Park,
    /// The next cone to pass.
    Slalom {
        next_cone: usize,
    },
    EmergencyStop(Phase),
    /// Whether the car has touched the stop line.
    StopLine {
        line_reached: bool,
    },
    /// The step of the route the car is on (an index into its lanes), and whether it is off the route now.
    Route {
        step: usize,
        off_route: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Phase {
    /// Waiting for the target speed.
    Approach,
    /// The target speed was reached; the signal comes at this tick, if the car keeps the target speed until then.
    Armed { signal_at: u64 },
    /// The signal came at `at`; since then the car has travelled `travelled` metres along its path, and was at
    /// `last` after the previous tick.
    Signalled {
        at: u64,
        last: [f32; 2],
        travelled: f32,
        braked: bool,
        reaction_faulted: bool,
        distance_faulted: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Judge {
    faults: Vec<Fault>,
    started_at: u64,
    finished_at: Option<u64>,
    motion: Motion,
    /// Ticks the car has stood still in a row (saturating).
    still_ticks: u64,
    /// Whether the car has moved off since the attempt began: the first move-off is from the start position.
    moved: bool,
    /// The turn in progress: begun while rolling forwards with the wheels past the turn angle, going on while
    /// they stay turned toward its side by half of it.
    turning: Option<Turn>,
    /// The faults of the turns begun since the car began to move forwards from a standstill, judged as each began:
    /// raised, dated there, once the movement is confirmed, and dropped with it if it is not.
    held: Vec<(FaultKind, u64, [f32; 2])>,
    /// Ticks in a row over the speed limit (saturating).
    over_limit_ticks: u64,
    /// One flag per line, cone, parked car and the kerb, in that order: in contact after the last tick.
    touching: Vec<bool>,
    progress: Progress,
    /// On a road network: what the street checks remember.
    street: StreetJudge,
}

/// How far along its route the car is (see `route::RoutePlan`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteView {
    pub step: usize,
    pub off_route: bool,
}

/// What the game shows of the attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttemptView {
    pub started_at: u64,
    pub finished_at: Option<u64>,
    pub stop_signal_at: Option<u64>,
}

impl Judge {
    /// A new attempt at `exercise`, starting at tick `now` with the car standing at the exercise's start.
    pub fn new(exercise: &Exercise, now: u64) -> Judge {
        let progress = match exercise.goal {
            Goal::Free => Progress::Free,
            Goal::Park { .. } => Progress::Park,
            Goal::Slalom { .. } => Progress::Slalom { next_cone: 0 },
            Goal::EmergencyStop { .. } => Progress::EmergencyStop(Phase::Approach),
            Goal::StopLine { .. } => Progress::StopLine {
                line_reached: false,
            },
            Goal::Route { .. } => Progress::Route {
                step: 0,
                off_route: false,
            },
        };
        Judge {
            faults: Vec::new(),
            started_at: now,
            finished_at: None,
            motion: Motion::Still {
                at: [exercise.start.x_m, exercise.start.z_m],
                start: None,
            },
            still_ticks: 0,
            moved: false,
            turning: None,
            held: Vec::new(),
            over_limit_ticks: 0,
            touching: vec![false; touchables(exercise)],
            progress,
            street: StreetJudge::default(),
        }
    }

    pub fn faults(&self) -> &[Fault] {
        &self.faults
    }

    /// The street checks' memory, for tests that damage it.
    #[cfg(test)]
    pub(crate) fn street_mut(&mut self) -> &mut StreetJudge {
        &mut self.street
    }

    /// The signposted limit where the car is on the streets, as the speed is judged against it; none off them.
    pub fn street_limit_kmh(&self, streets: &Streets) -> Option<f32> {
        self.street.limit_kmh(streets)
    }

    /// On a route: the step the car is on, and whether it is off the route.
    pub fn route(&self) -> Option<RouteView> {
        match self.progress {
            Progress::Route { step, off_route } => Some(RouteView { step, off_route }),
            _ => None,
        }
    }

    pub fn view(&self) -> AttemptView {
        AttemptView {
            started_at: self.started_at,
            finished_at: self.finished_at,
            stop_signal_at: match self.progress {
                Progress::EmergencyStop(Phase::Signalled { at, .. }) => Some(at),
                _ => None,
            },
        }
    }

    /// Refuses an attempt from an edited or damaged snapshot taken at `tick`: memory that does not match the
    /// exercise, or times after `tick` that the engine would subtract from it.
    pub fn check(&self, exercise: &Exercise, tick: u64) -> Result<(), String> {
        if self.touching.len() != touchables(exercise) {
            return Err("the fault engine's touch memory does not match the exercise".to_string());
        }
        let mut times = vec![self.started_at];
        times.extend(self.finished_at);
        times.extend(self.faults.iter().map(|fault| fault.tick));
        if let Motion::Still { at, start } = self.motion {
            let places = start.iter().map(|start| start.place).chain([at]);
            if places.flatten().any(|v| !v.is_finite()) {
                return Err("the fault engine's standing place is undefined".to_string());
            }
            times.extend(start.map(|start| start.tick));
        }
        let moving_off =
            matches!(self.motion, Motion::Still { start: Some(start), .. } if start.forward);
        if !self.held.is_empty() && !moving_off {
            return Err(
                "the fault engine holds turn faults with no movement to confirm".to_string(),
            );
        }
        times.extend(self.turning.map(|turn| turn.since));
        times.extend(self.held.iter().map(|(_, tick, _)| *tick));
        let matches_goal = match (&self.progress, &exercise.goal) {
            (Progress::Free, Goal::Free) | (Progress::Park, Goal::Park { .. }) => true,
            (Progress::Slalom { next_cone }, Goal::Slalom { .. }) => {
                *next_cone <= exercise.cones.len()
            }
            (Progress::StopLine { .. }, Goal::StopLine { .. })
            | (Progress::Route { .. }, Goal::Route { .. }) => true,
            (Progress::EmergencyStop(phase), Goal::EmergencyStop { .. }) => {
                if let Phase::Signalled {
                    at,
                    last,
                    travelled,
                    ..
                } = phase
                {
                    times.push(*at);
                    last.iter().all(|v| v.is_finite()) && *travelled >= 0.0 && travelled.is_finite()
                } else {
                    true
                }
            }
            _ => false,
        };
        if !matches_goal {
            return Err(
                "the fault engine's progress does not match the exercise's goal".to_string(),
            );
        }
        if times.iter().any(|time| *time > tick) {
            return Err(format!("the fault engine holds a time after tick {tick}"));
        }
        let places = self.faults.iter().map(|fault| fault.position);
        let mut places = places.chain(self.held.iter().map(|(_, _, place)| *place));
        if places.any(|place| !place.iter().all(|v| v.is_finite())) {
            return Err("a fault's place is undefined".to_string());
        }
        Ok(())
    }

    /// Refuses street memory that does not fit the road network driven on, or that exists with none, and a step
    /// beyond the exercise's route.
    pub fn check_streets(
        &self,
        exercise: &Exercise,
        map: Option<&RoadMap>,
        tick: u64,
    ) -> Result<(), String> {
        if let (Progress::Route { step, .. }, Goal::Route { name }) =
            (&self.progress, &exercise.goal)
            && map
                .and_then(|map| RoutePlan::new(map, name))
                .is_none_or(|plan| *step > plan.last())
        {
            return Err("the route's progress does not fit the road network".to_string());
        }
        match map {
            Some(map) => self.street.check(map, tick),
            None if self.street == StreetJudge::default() => Ok(()),
            None => Err("the fault engine remembers streets with no road network".to_string()),
        }
    }

    /// Judges the state just reached; on a road network, `streets` too.
    pub fn update(
        &mut self,
        moment: &Moment,
        exercise: &Exercise,
        drive: DriveRules<'_>,
        streets: Option<&Streets>,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        if self.finished_at.is_some() {
            return;
        }
        let rules = drive.preset;
        let tolerances = &rules.tolerances;
        // Faults of this tick; `dated` ones belong to an earlier moment (the start of a movement).
        let mut raised = Vec::new();
        let mut dated: Vec<(FaultKind, u64, [f32; 2])> = Vec::new();

        let speed = moment.speed;
        let at_rest = speed.abs() < REST_SPEED;
        self.still_ticks = if at_rest {
            self.still_ticks.saturating_add(1)
        } else {
            0
        };
        let stopped = self.still_ticks >= ticks(tolerances.still_s);
        let observed = |manoeuvre| observed(moment, manoeuvre, drive);
        let signalled = |side: Side| signalled(moment, side, rules);
        // Moving off (forwards from a standstill, or forwards again after reversing) and starting to reverse are
        // judged as at the moment the movement began: its looks, and for the first move-off of an attempt (pulling
        // out from the start) its indicator. On the streets, moving forwards again from a stop in a lane or a
        // junction (in traffic: at a line, a light, behind the stop sign) needs no looks; the attempt's first
        // move-off and moving off from anywhere else (a bay, the training ground) still do.
        let first_move = !self.moved;
        let in_traffic = streets.is_some_and(|streets| streets.road.centre.is_some());
        let start_now = |forward: bool| Start {
            tick: moment.now,
            place: moment.centre,
            forward,
            observed: (forward && in_traffic && !first_move)
                || observed(if forward {
                    Manoeuvre::MovingOff
                } else {
                    Manoeuvre::Reversing
                }),
            signalled: !forward
                || exercise
                    .move_off_signal
                    .filter(|_| first_move)
                    .is_none_or(signalled),
        };
        // Motion: a car at rest that begins to roll records the start; once it is the move distance from where it
        // stood, or from where this movement began (it may have turned round on the way), the movement is
        // confirmed and judged by that record, however slowly it went. A moving car has stopped once it has rested
        // for the standing time, or for an instant where it turns round (and starts again the other way), so the
        // few centimetres a braked car settles back count as nothing.
        let far = |from: [f32; 2]| {
            let (dx, dz) = (moment.centre[0] - from[0], moment.centre[1] - from[1]);
            (dx * dx + dz * dz).sqrt() > tolerances.move_distance_m
        };
        let motion = match self.motion {
            Motion::Still { at, start } => {
                let (at, next) = if stopped {
                    (moment.centre, None)
                } else if at_rest {
                    (at, start)
                } else {
                    let forward = speed > 0.0;
                    match start {
                        Some(start) if start.forward == forward => (at, Some(start)),
                        _ => (at, Some(start_now(forward))),
                    }
                };
                // A movement that ends (the car stopped, or turned round) short of the move distance did not count:
                // the turns begun in it go with it, and the turn in progress, if it began in it, is void.
                if let Some(dropped) = start.filter(|start| next != Some(*start)) {
                    self.held.clear();
                    if self.turning.is_some_and(|turn| turn.since >= dropped.tick) {
                        self.turning = None;
                    }
                }
                if !far(at) && !next.is_some_and(|start| far(start.place)) {
                    Motion::Still { at, start: next }
                } else {
                    // Left the standing place even below the rest speed: judged as starting now.
                    let start = next.unwrap_or_else(|| start_now(speed >= 0.0));
                    if !start.observed {
                        let kind = if start.forward {
                            FaultKind::ObservationMovingOff
                        } else {
                            FaultKind::ObservationReversing
                        };
                        dated.push((kind, start.tick, start.place));
                    }
                    if !start.signalled {
                        dated.push((FaultKind::SignalMovingOff, start.tick, start.place));
                    }
                    // Then the turns begun since the car began to move, in order.
                    dated.append(&mut self.held);
                    self.moved = true;
                    if start.forward {
                        Motion::Forward
                    } else {
                        Motion::Backward
                    }
                }
            }
            _ if stopped => Motion::Still {
                at: moment.centre,
                start: None,
            },
            Motion::Forward if speed < -REST_SPEED => Motion::Still {
                at: moment.centre,
                start: Some(start_now(false)),
            },
            Motion::Backward if speed > REST_SPEED => Motion::Still {
                at: moment.centre,
                start: Some(start_now(true)),
            },
            moving => moving,
        };
        self.motion = motion;

        // A turn begins when the car rolls forwards with the wheels past the turn angle, not while it stands, and is
        // judged as at that moment: the mirror on its side and the indicator for it. It goes on while the wheels
        // stay turned toward its side by half the angle, moving or not. In the first metres from a standstill, its
        // faults wait for the movement to be confirmed.
        let threshold = tolerances.turn_steer_deg.to_radians();
        let beyond = if moment.steering > threshold {
            Some(Side::Right)
        } else if moment.steering < -threshold {
            Some(Side::Left)
        } else {
            None
        };
        let toward = |side: Side| match side {
            Side::Left => -moment.steering,
            Side::Right => moment.steering,
        };
        let moving_off =
            matches!(motion, Motion::Still { start: Some(start), .. } if start.forward);
        let rolling_forward = speed > REST_SPEED && (motion == Motion::Forward || moving_off);
        let turning = match (self.turning, beyond) {
            (Some(turn), _) if toward(turn.side) >= threshold / 2.0 => Some(turn),
            (_, Some(side)) if rolling_forward => Some(Turn {
                side,
                since: moment.now,
            }),
            _ => None,
        };
        if let Some(turn) = turning.filter(|turn| turn.since == moment.now) {
            let manoeuvre = match turn.side {
                Side::Left => Manoeuvre::TurningLeft,
                Side::Right => Manoeuvre::TurningRight,
            };
            let faults = [
                (exercise.observe_turns && !observed(manoeuvre))
                    .then_some(FaultKind::ObservationTurning),
                (exercise.signal_turns && !signalled(turn.side))
                    .then_some(FaultKind::SignalTurning),
            ]
            .into_iter()
            .flatten();
            if moving_off {
                self.held
                    .extend(faults.map(|kind| (kind, moment.now, moment.centre)));
            } else {
                raised.extend(faults);
            }
        }
        self.turning = turning;

        // Over the speed limit (the ground's; on the streets the lane's with the profile's tolerance): one fault
        // for each stretch longer than the preset's time.
        let limit_kmh = streets.map_or(exercise.speed_limit_kmh, |streets| {
            self.street
                .limit_kmh(streets)
                .map_or(exercise.speed_limit_kmh, |limit| {
                    limit + streets.profile.speed_tolerance_kmh
                })
        });
        let over = speed.abs() * 3.6 > limit_kmh;
        self.over_limit_ticks = if over {
            self.over_limit_ticks.saturating_add(1)
        } else {
            0
        };
        if self.over_limit_ticks == ticks(tolerances.speeding_s) + 1 {
            raised.push(FaultKind::Speeding);
        }

        // Touches: each new contact with a line, a cone, a parked car or the kerb is one fault. A contact begins
        // within the touch margin and ends beyond the release margin, so a car resting against an obstacle is
        // not counted again at every tick.
        let outline = &moment.outline;
        let mut index = 0;
        let mut touch = |near: &dyn Fn(f32) -> bool, kind: FaultKind, raised: &mut Vec<_>| {
            let was = self.touching[index];
            let now = near(if was {
                tolerances.release_margin_m
            } else {
                tolerances.touch_margin_m
            });
            if now && !was {
                raised.push(kind);
            }
            self.touching[index] = now;
            index += 1;
        };
        for line in &exercise.lines {
            touch(
                &|margin| exercise::overlaps(outline, &line.grown(margin)),
                FaultKind::LineTouched,
                &mut raised,
            );
        }
        for cone in &exercise.cones {
            touch(
                &|margin| exercise::near_point(outline, [cone.x, cone.z], cone.r + margin),
                FaultKind::ConeTouched,
                &mut raised,
            );
        }
        for car in &exercise.parked_cars {
            touch(
                &|margin| exercise::overlaps(outline, &car.grown(margin)),
                FaultKind::ObstacleTouched,
                &mut raised,
            );
        }
        if let Goal::Park {
            kerb: Some(kerb), ..
        } = &exercise.goal
        {
            touch(
                &|margin| exercise::overlaps(outline, &kerb.rect.grown(margin)),
                FaultKind::KerbTouched,
                &mut raised,
            );
        }

        if let Some(streets) = streets {
            self.street
                .update(moment, streets, drive, stopped, &mut raised, &mut dated);
        }

        let finished = self.judge_goal(moment, exercise, rules, streets, rng, events, &mut raised);
        let now = raised
            .into_iter()
            .map(|kind| (kind, moment.now, moment.centre));
        let mut finished = finished;
        let contacts = moment.contacts.iter().map(|contact| {
            (
                FaultKind::VehicleContact,
                moment.now,
                contact.place,
                Some(contact.speeds_kmh),
            )
        });
        for (kind, tick, position, speeds_kmh) in dated
            .into_iter()
            .chain(now)
            .map(|(kind, tick, position)| (kind, tick, position, None))
            .chain(contacts)
        {
            let score = rules.score(kind);
            self.faults.push(Fault {
                tick,
                kind,
                position,
                tier: score.tier,
                points: score.points,
                speeds_kmh,
            });
            events.push(Event::Fault(kind));
            // A fault the preset says ends the drive ends the attempt here.
            finished |= score.ends_drive && self.finished_at.is_none();
        }
        if finished {
            self.finished_at = Some(moment.now);
            events.push(Event::Finished);
        }
    }

    /// Advances the goal; pushes its faults to `raised` and returns whether the exercise is finished.
    #[allow(clippy::too_many_arguments)]
    fn judge_goal(
        &mut self,
        moment: &Moment,
        exercise: &Exercise,
        rules: &Rules,
        streets: Option<&Streets>,
        rng: &mut Rng,
        events: &mut Vec<Event>,
        raised: &mut Vec<FaultKind>,
    ) -> bool {
        let stopped = self.still_ticks >= ticks(rules.tolerances.still_s);
        let outline = &moment.outline;
        match (&mut self.progress, &exercise.goal) {
            (Progress::Park, Goal::Park { bay, kerb, facing }) => {
                if !(self.moved && moment.selector == Selector::Park) {
                    return false;
                }
                if !exercise::contains(bay, outline) {
                    raised.push(FaultKind::OutsideBay);
                }
                if let Some(kerb) = kerb {
                    let nearest = outline
                        .iter()
                        .map(|corner| kerb.rect.distance_to(*corner))
                        .fold(f32::MAX, f32::min);
                    if nearest > kerb.max_distance_m {
                        raised.push(FaultKind::FarFromKerb);
                    }
                }
                if let Some(facing) = facing {
                    // The car's forward direction, from the middle of the outline's rear edge to its front edge
                    // (corners 0 and 1 are the front), against the asked heading: within the tolerance when the
                    // cosine of the angle between them is at least the tolerance's cosine.
                    let front = [outline[0][0] + outline[1][0], outline[0][1] + outline[1][1]];
                    let rear = [outline[2][0] + outline[3][0], outline[2][1] + outline[3][1]];
                    let (fx, fz) = (front[0] - rear[0], front[1] - rear[1]);
                    let length = (fx * fx + fz * fz).sqrt();
                    let (sin, cos) = fmath::sin_cos(facing.heading_deg.to_radians());
                    // Heading 0 faces north (-z), positive to the east (+x).
                    let along = (fx * sin - fz * cos) / length;
                    if along < fmath::sin_cos(facing.tolerance_deg.to_radians()).1 {
                        raised.push(FaultKind::FacingWrongWay);
                    }
                }
                true
            }
            (Progress::Slalom { next_cone }, Goal::Slalom { pass, finish }) => {
                // A cone is passed when the car's centre reaches its line across the lane (driving north).
                while let Some(cone) = exercise.cones.get(*next_cone)
                    && moment.centre[1] <= cone.z
                {
                    let side = if moment.centre[0] < cone.x {
                        Compass::West
                    } else {
                        Compass::East
                    };
                    if side != pass[*next_cone] {
                        raised.push(FaultKind::ConeMissed);
                    }
                    *next_cone += 1;
                }
                exercise::overlaps(outline, finish)
            }
            (
                Progress::EmergencyStop(phase),
                Goal::EmergencyStop {
                    target_speed_kmh,
                    signal_delay_min_s,
                    signal_delay_max_s,
                    max_reaction_s,
                    max_stopping_distance_m,
                },
            ) => match phase {
                Phase::Approach => {
                    if moment.speed * 3.6 >= *target_speed_kmh {
                        let (min, max) = (ticks(*signal_delay_min_s), ticks(*signal_delay_max_s));
                        let spread = (max - min + 1).min(u32::MAX as u64) as u32;
                        let delay = min + rng.below(spread) as u64;
                        *phase = Phase::Armed {
                            signal_at: moment.now + delay,
                        };
                    }
                    false
                }
                Phase::Armed { signal_at } => {
                    if moment.speed * 3.6 < *target_speed_kmh {
                        // Slowing (or stopping) before the signal is no emergency stop: the signal is called
                        // off, and comes a newly drawn delay after the car is back at the target speed.
                        *phase = Phase::Approach;
                    } else if moment.now >= *signal_at {
                        *phase = Phase::Signalled {
                            at: moment.now,
                            last: moment.centre,
                            travelled: 0.0,
                            braked: false,
                            reaction_faulted: false,
                            distance_faulted: false,
                        };
                        events.push(Event::StopSignal);
                    }
                    false
                }
                Phase::Signalled {
                    at,
                    last,
                    travelled,
                    braked,
                    reaction_faulted,
                    distance_faulted,
                } => {
                    // The deadline first: a first brake after the limit is late, even on the tick it comes.
                    if !*braked && !*reaction_faulted && moment.now - *at > ticks(*max_reaction_s) {
                        *reaction_faulted = true;
                        raised.push(FaultKind::SlowReaction);
                    }
                    *braked |= moment.brake >= rules.tolerances.brake_pedal;
                    // The stopping distance is the path travelled since the signal, summed tick by tick.
                    let (dx, dz) = (moment.centre[0] - last[0], moment.centre[1] - last[1]);
                    *travelled += (dx * dx + dz * dz).sqrt();
                    *last = moment.centre;
                    if !*distance_faulted && *travelled > *max_stopping_distance_m {
                        *distance_faulted = true;
                        raised.push(FaultKind::LongStoppingDistance);
                    }
                    stopped
                }
            },
            (Progress::StopLine { line_reached }, Goal::StopLine { line, zone }) => {
                if !*line_reached && exercise::overlaps(outline, line) {
                    *line_reached = true;
                    raised.push(FaultKind::NotStoppedAtLine);
                }
                // Stopped in the zone without touching the line, or stopped anywhere once the line was run.
                stopped && (*line_reached || exercise::overlaps(outline, zone))
            }
            (Progress::Route { step, off_route }, Goal::Route { name }) => {
                // Progress counts lanes; inside a junction it holds.
                let Some((streets, plan)) =
                    streets.and_then(|streets| Some((streets, RoutePlan::new(streets.map, name)?)))
                else {
                    return false;
                };
                let Some(location) = streets.road.centre else {
                    return false;
                };
                let Link::Lane(lane) = location.on else {
                    return false;
                };
                match plan.advance(streets.map, *step, lane) {
                    Some(next) => {
                        *step = next;
                        *off_route = false;
                    }
                    None => {
                        *off_route = true;
                        return false;
                    }
                }
                stopped && plan.at_end(streets.map, *step, &location)
            }
            _ => false,
        }
    }
}

/// How many things of the exercise can be touched: its lines, cones, parked cars and its kerb.
fn touchables(exercise: &Exercise) -> usize {
    let kerb = matches!(exercise.goal, Goal::Park { kerb: Some(_), .. });
    exercise.lines.len() + exercise.cones.len() + exercise.parked_cars.len() + kerb as usize
}

#[cfg(test)]
#[path = "judge_tests.rs"]
mod tests;
