//! The fault engine on the streets, version 0: after every tick on a road network, beside the exercise's checks in
//! `judge`, the road's rules are judged against the network and the country's rules profile:
//! - passing a stop line on red, on red and amber, or on amber where the profile asks drivers to stop on amber and
//!   the car could still have stopped when it first saw the light amber (its speed then, the profile's reaction time
//!   and braking, and the distance to the line along its way: `RoadMap::stop_lines_ahead`);
//! - passing a stop sign's line without having stood still with the front at most the stop zone before it;
//! - the outline reaching a solid line between lanes (a touch: one fault until it is clear of the line again);
//! - driving forwards against the lanes' direction further than the preset allows, or coming out of a junction
//!   into a lane past its no-entry sign (which counts for the whole stretch against it);
//! - the outline off the carriageway (a touch, like the solid line);
//! - through a junction, a turn from a lane that has no path for that turn, and a left or right turn without the
//!   indicator or the mirror look, both as they were when the car's middle left its lane, and dated there;
//! - a lane change without the indicator or the mirror look on its side, as they were when the outline reached the
//!   line or as they are when the middle comes across, dated there (T-2183). A lane change is the middle of a car
//!   driving forwards along the lanes coming the touch margin across a line into the lane beside going the same way,
//!   having been seen on the near side, both on a street: one judgement for each crossing.
//!
//! Speeding against the lane's limit is judged in `judge` (`Streets::limit_kmh`). The engine's memory is in
//! `StreetJudge`, part of the attempt and of the snapshot; its only time is the tick, and every place it uses comes
//! from the network's plain-arithmetic queries, so a drive is judged the same on every device and in every replay.
//!
//! Nothing here depends on how the network's lines are cut (review of slice 3, round 5, rule 1): the lanes around
//! the car are the lanes joined end to end within `RUN_REACH_M` of it (`RoadMap::run_around`), however many
//! stretches that is, and a corner is measured against their whole line (`RoadMap::locate_along`).

use road_network::{Beyond, Light, Line, Link, Location, Network, Point, RoadMap, StopKind, Turn};

/// How far along the lanes joined end to end the engine looks around the car each way: more than a car's length.
pub(crate) const RUN_REACH_M: f32 = 12.0;
use serde::{Deserialize, Serialize};

use crate::exercise::Side;
use crate::judge::{Moment, REST_SPEED, observed, signalled};
use crate::profile::{AmberRule, DrivingSide, Profile};
use crate::road::RoadState;
use crate::{DriveRules, FaultKind, Manoeuvre};

/// The road network, the country's rules and the car's place on the network after the tick being judged.
pub(crate) struct Streets<'a> {
    pub map: &'a RoadMap,
    pub profile: &'a Profile,
    pub road: &'a RoadState,
}

/// What the street checks remember between ticks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct StreetJudge {
    /// After the last tick: the middle of the car's front and of its outline, and the link its middle was on.
    last_front: Option<Point>,
    last_middle: Option<Point>,
    last_on: Option<Link>,
    /// The stop line (an index into the network's) the car has stood still in front of, within the stop zone,
    /// since it last passed a line; it counts for the whole line across the approach (`one_line`).
    stopped_at: Option<u32>,
    /// Per signal group showing amber: the stop lines of the group the car could no longer stop at when it first saw
    /// that amber (review of slice 3, round 4, F1, and round 5, rule 2). Each counts for the line across its approach
    /// (`one_line`); kept while the group shows amber.
    ambers: Vec<Amber>,
    /// The outline across lines between lanes (or a lane and a median), one crossing per line: the lane it began
    /// from, on which side, and whether it has had its fault; for a lane change, the indicator and the looks as it
    /// began and where the middle has been seen. A touch, released once clear of that line.
    straddles: Vec<Straddle>,
    /// A touch in progress: the outline off the carriageway.
    off_carriageway: bool,
    /// Driving forwards against the lanes: the metres so far, and whether this stretch has had its fault.
    against: Option<Against>,
    /// The junction the car's middle is crossing: the lane it left, when and where, and the signals and looks then.
    entry: Option<Entry>,
    /// Where the profile allows turning on red: the line passed on red after standing at it, when and where; a
    /// fault unless the car turns to the kerb side (judged as it comes out of the junction).
    red_turn: Option<RedTurn>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Straddle {
    lane: u32,
    left: bool,
    faulted: bool,
    /// The car's left, right: the indicator shown long enough, and a lane change's mirror looks that way, as they
    /// were when the outline reached the line.
    signalled: [bool; 2],
    observed: [bool; 2],
    middle: Middle,
}

/// Where the car's middle has been seen against the line a crossing is over, on a street (T-2183).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Middle {
    /// Not on a lane since the crossing began, or since it last passed through a junction.
    Unseen,
    /// On the side the crossing began from.
    Near,
    /// The touch margin across: once a crossing, never again.
    Crossed,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct RedTurn {
    line: u32,
    tick: u64,
    place: Point,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Amber {
    group: u32,
    could_not_stop: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Against {
    travelled: f32,
    faulted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Entry {
    lane: u32,
    tick: u64,
    place: Point,
    /// Left, right: the indicator shown long enough, and the required looks for a turn that way.
    signalled: [bool; 2],
    observed: [bool; 2],
}

impl StreetJudge {
    /// The signposted limit where the car is, or none off the network: its lane's; inside a junction, the lane's it
    /// came from (as it left it, or the last it was on), not that of whichever path its middle is nearest (review of
    /// slice 3, round 1, F4); a car that never was on a lane, its junction path's.
    pub fn limit_kmh(&self, streets: &Streets) -> Option<f32> {
        let network = streets.map.network();
        let lane = match streets.road.centre.map(|location| location.on) {
            Some(Link::Lane(lane)) => Some(lane),
            on => self
                .entry
                .map(|entry| entry.lane)
                .or(match self.last_on {
                    Some(Link::Lane(lane)) => Some(lane),
                    _ => None,
                })
                .or(match on {
                    Some(Link::Connector(id)) => Some(network.connectors[id as usize].from),
                    _ => None,
                }),
        };
        lane.map(|lane| streets.profile.limit_kmh(&network.lanes[lane as usize]))
    }

    /// Judges the state just reached: pushes this tick's faults to `raised`, and to `dated` those that belong to an
    /// earlier moment (a turn judged as it began). `stopped`: the car has rested for the preset's standing time.
    pub fn update(
        &mut self,
        moment: &Moment,
        streets: &Streets,
        drive: DriveRules<'_>,
        stopped: bool,
        raised: &mut Vec<FaultKind>,
        dated: &mut Vec<(FaultKind, u64, Point)>,
    ) {
        let (map, profile) = (streets.map, streets.profile);
        let network = map.network();
        let rules = drive.preset;
        let tolerances = &rules.tolerances;
        let outline = &moment.outline;
        let front = mean(outline[0], outline[1]);
        let rear = mean(outline[2], outline[3]);
        let middle = mean(front, rear);
        // Which way the middle moved during the tick (as it faces, if it did not).
        let movement = match self.last_middle {
            Some(last) if sub(middle, last) != [0.0, 0.0] => sub(middle, last),
            _ => sub(front, rear),
        };
        let light = |group| streets.road.light(map, profile, group, moment.now);

        // Whether the car stood in front of line `index`: of it, or of a line making one with it across the approach
        // (review of slice 3, round 4, F2).
        let stopped_at = self.stopped_at;
        let stopped_for = |index: u32| stopped_at.is_some_and(|at| one_line(network, at, index));

        // Each amber is decided when the judge first sees its group show it (the amber's first tick, in a drive), from
        // where the front was as that tick began and the speed: the group's lines along the car's way, on every
        // branch, closer than it needed to stop (review of slice 3, round 5, rule 2). Any other line of the group,
        // further on or not on its way at all, is one it could have stopped at. The decision holds on any lane of the
        // approach while the group shows amber (round 4, F1).
        self.ambers
            .retain(|amber| light(amber.group) == Light::Amber);
        for group in 0..network.groups.len() as u32 {
            if light(group) != Light::Amber || self.ambers.iter().any(|amber| amber.group == group)
            {
                continue;
            }
            let needed = amber_needed_m(profile, moment.speed);
            let place = self.last_front.unwrap_or(front);
            let could_not_stop =
                approach_lines(map, place, self.last_middle.unwrap_or(middle), needed)
                    .map(|(_, lines)| lines)
                    .or_else(|| {
                        map.locate_connector(place)
                            .map(|at| map.stop_lines_ahead(&at, needed))
                    })
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|&(line, distance)| {
                        amber_excused(profile, distance, moment.speed)
                            && network.stop_lines[line as usize].kind == StopKind::Signal(group)
                    })
                    .map(|(line, _)| line)
                    .collect();
            self.ambers.push(Amber {
                group,
                could_not_stop,
            });
        }
        let ambers = &self.ambers;
        let could_stop = |group: u32, index: u32| {
            !ambers.iter().any(|amber| {
                amber.group == group
                    && amber
                        .could_not_stop
                        .iter()
                        .any(|&line| one_line(network, line, index))
            })
        };

        // Stop lines the front passed during the tick, forwards: on red (or amber), or at a stop sign. The line passed
        // is the one across the end of the lane that owns the place where the front crossed (`lane_under`, the
        // question the amber and the stop ask too: review of slice 3, round 6, F4).
        if let Some(last) = self.last_front {
            for (index, line) in network.stop_lines.iter().enumerate() {
                let lane = Link::Lane(line.lane);
                let (_, forward) = map.point_at(lane, map.length(lane));
                // The probe counts for the line on any lane joined end to end before the line's own, however short
                // that one is (review of slice 4, round 2, F3).
                let owned = crossing(last, front, line.ends, forward)
                    .and_then(|at| lane_under(map, behind(at, forward)))
                    .is_some_and(|at| matches!(at.on, Link::Lane(l) if map.run_around(line.lane, PROBE_M).contains(&l)));
                if !owned {
                    continue;
                }
                if let Some(red) = self.red_turn.take() {
                    dated.push((FaultKind::RedLight, red.tick, red.place));
                }
                let ran = match line.kind {
                    StopKind::Signal(group) => match light(group) {
                        // Where the profile allows a turn on red after a stop at the line, the turn decides.
                        Light::Red | Light::RedAmber
                            if profile.turn_on_red && stopped_for(index as u32) =>
                        {
                            self.red_turn = Some(RedTurn {
                                line: index as u32,
                                tick: moment.now,
                                place: moment.centre,
                            });
                            false
                        }
                        Light::Red | Light::RedAmber => true,
                        Light::Amber => {
                            profile.amber == AmberRule::StopIfAble
                                && could_stop(group, index as u32)
                        }
                        Light::Green => false,
                    },
                    StopKind::Stop => {
                        if !stopped_for(index as u32) {
                            raised.push(FaultKind::StopSignNotStopped);
                        }
                        false
                    }
                    StopKind::GiveWay => false,
                };
                if ran {
                    raised.push(FaultKind::RedLight);
                }
                self.stopped_at = None;
            }
        }

        // The front back behind a line passed on red where turning on red is allowed, wherever across it (also over
        // the lane beside): no turn came of it, so it was a red light (review of slice 3, round 2, F2, and round 3,
        // F2).
        if let Some(red) = self.red_turn {
            let line = &network.stop_lines[red.line as usize];
            let lane = Link::Lane(line.lane);
            let (_, forward) = map.point_at(lane, map.length(lane));
            if dot(sub(line.ends[0], front), forward) >= 0.0 {
                self.red_turn = None;
                dated.push((FaultKind::RedLight, red.tick, red.place));
            }
        }

        // A stop in front of the line ahead, within the stop zone: along the lanes from the lane that owns the
        // front's place (`lane_under`), so the stop and the crossing name the same line (review of slice 3, round 3,
        // F1, and round 6, F4); it counts for the line across the approach.
        if stopped
            && let Some((direction, lines)) =
                approach_lines(map, front, middle, tolerances.stop_zone_m)
            && dot(sub(front, rear), direction) > 0.0
            && let Some(&(index, _)) = lines.iter().find(|(line, _)| {
                matches!(
                    network.stop_lines[*line as usize].kind,
                    StopKind::Stop | StopKind::Signal(_)
                )
            })
        {
            self.stopped_at = Some(index);
        }

        // The outline on a solid line between lanes. Each corner is measured against the line of the lanes joined
        // end to end around the lane the middle is on, however it is cut (review of slice 3, round 5, rule 1); on a
        // junction path, the lanes it joins, the one it leaves first; in a junction off any path, the lane the car
        // came from (round 1, F5).
        let centre = streets.road.centre;
        let lanes: Vec<u32> = match centre.map(|location| location.on) {
            Some(Link::Lane(lane)) => vec![lane],
            Some(Link::Connector(id)) => {
                let path = &network.connectors[id as usize];
                vec![path.from, path.to]
            }
            None => self.entry.map(|entry| vec![entry.lane]).unwrap_or_default(),
        };
        let under = |corner: Point| {
            lanes.iter().find_map(|&lane| {
                map.locate_along(lane, corner, RUN_REACH_M)
                    .and_then(|at| match at.on {
                        Link::Lane(id) => Some((id, at.offset)),
                        Link::Connector(_) => None,
                    })
            })
        };
        // A corner beyond a side of the lane under it that is a line to another lane or a median: the outline is
        // across that line. Each line crossed is a crossing of its own (review of slice 3, round 4, F3), held while a
        // corner is still over it and released once clear of it. It is judged by the line on the side it began from,
        // along the lanes it began in, so a line that may be crossed from one side only is judged the right way
        // round (round 2, F3), with every corner over it (round 4, F4); one fault per crossing.
        let contacts = |margin: f32| {
            let mut found: Vec<(u32, bool)> = Vec::new();
            for corner in outline {
                let Some((lane, offset)) = under(*corner) else {
                    continue;
                };
                let data = &network.lanes[lane as usize];
                let reach = data.width / 2.0 - margin;
                let open = |side: road_network::Side| !matches!(side.beyond, Beyond::Kerb);
                if offset < -reach && open(data.left) {
                    found.push((lane, true));
                } else if offset > reach && open(data.right) {
                    found.push((lane, false));
                }
            }
            found
        };
        // A lane with the lanes joined end to end around it.
        let family = |lane: u32| map.run_around(lane, RUN_REACH_M);
        // Whether a corner over the side `left` of lane `lane` is over the line crossing `straddle` is across: seen
        // from the lanes it began in, or from the lanes beyond that line (going the same way, their other side;
        // the other way, the same side).
        let covers = |straddle: &Straddle, lane: u32, left: bool| {
            if left == straddle.left && family(straddle.lane).contains(&lane) {
                return true;
            }
            let data = &network.lanes[straddle.lane as usize];
            match (if straddle.left { data.left } else { data.right }).beyond {
                Beyond::Lane {
                    lane: other,
                    same_direction,
                } => {
                    let facing = if same_direction {
                        !straddle.left
                    } else {
                        straddle.left
                    };
                    left == facing && family(other).contains(&lane)
                }
                _ => false,
            }
        };
        // Lane changes (T-2183): the middle is seen against a crossing's line only while it is on a lane, so that a
        // crossing made through a junction is never one; it is across once the touch margin past the line, so that a
        // middle running along the line crosses nothing by rounding.
        let middle_on_lane = matches!(centre.map(|location| location.on), Some(Link::Lane(_)));
        let across = |left: bool, at: &Location| {
            let Link::Lane(id) = at.on else {
                return false;
            };
            let reach = network.lanes[id as usize].width / 2.0 + tolerances.touch_margin_m;
            if left {
                at.offset < -reach
            } else {
                at.offset > reach
            }
        };
        // The lanes each crossing began from go on with the car: of the lanes joined end to end with that lane, the
        // one beside the car's middle now (round 3, F3).
        for straddle in &mut self.straddles {
            let at = map.locate_along(straddle.lane, middle, RUN_REACH_M);
            if let Some(Link::Lane(lane)) = at.map(|at| at.on) {
                straddle.lane = lane;
            }
            let seen = at
                .filter(|_| middle_on_lane)
                .map(|at| (across(straddle.left, &at), at.direction));
            match (straddle.middle, seen) {
                (Middle::Crossed, _) => {}
                (_, None) => straddle.middle = Middle::Unseen,
                (_, Some((false, _))) => straddle.middle = Middle::Near,
                (Middle::Unseen, Some((true, _))) => straddle.middle = Middle::Crossed,
                (Middle::Near, Some((true, along))) => {
                    straddle.middle = Middle::Crossed;
                    // Into the lane beside going the same way, driving forwards and facing along the lanes, so that
                    // the line's side is the driver's.
                    let lane = &network.lanes[straddle.lane as usize];
                    let side = if straddle.left { lane.left } else { lane.right };
                    if matches!(
                        side.beyond,
                        Beyond::Lane {
                            same_direction: true,
                            ..
                        }
                    ) && moment.speed > 0.0
                        && dot(sub(front, rear), along) > 0.0
                    {
                        let (way, manoeuvre, i) = if straddle.left {
                            (Side::Left, Manoeuvre::ChangingLaneLeft, 0)
                        } else {
                            (Side::Right, Manoeuvre::ChangingLaneRight, 1)
                        };
                        if !(straddle.observed[i] || observed(moment, manoeuvre, drive)) {
                            raised.push(FaultKind::ObservationLaneChange);
                        }
                        if !(straddle.signalled[i] || signalled(moment, way, rules)) {
                            raised.push(FaultKind::SignalLaneChange);
                        }
                    }
                }
            }
        }
        let held = contacts(tolerances.release_margin_m);
        self.straddles.retain(|straddle| {
            held.iter()
                .any(|&(lane, left)| covers(straddle, lane, left))
        });
        for (lane, left) in contacts(tolerances.touch_margin_m) {
            if !self
                .straddles
                .iter()
                .any(|straddle| covers(straddle, lane, left))
            {
                // The middle placed against the new line at once, so that a middle across on the next tick is judged
                // (review of T-2183's plan, round 2).
                let seen = if middle_on_lane {
                    map.locate_along(lane, middle, RUN_REACH_M)
                        .map(|at| across(left, &at))
                } else {
                    None
                };
                self.straddles.push(Straddle {
                    lane,
                    left,
                    faulted: false,
                    signalled: [Side::Left, Side::Right].map(|side| signalled(moment, side, rules)),
                    observed: [Manoeuvre::ChangingLaneLeft, Manoeuvre::ChangingLaneRight]
                        .map(|change| observed(moment, change, drive)),
                    middle: match seen {
                        None => Middle::Unseen,
                        Some(false) => Middle::Near,
                        Some(true) => Middle::Crossed,
                    },
                });
            }
        }
        for straddle in self.straddles.iter_mut().filter(|s| !s.faulted) {
            let solid = outline.iter().any(|corner| {
                map.locate_along(straddle.lane, *corner, RUN_REACH_M)
                    .and_then(|at| match at.on {
                        Link::Lane(id) => Some((&network.lanes[id as usize], at.offset)),
                        Link::Connector(_) => None,
                    })
                    .is_some_and(|(lane, offset)| {
                        let reach = lane.width / 2.0 - tolerances.touch_margin_m;
                        let side = if straddle.left { lane.left } else { lane.right };
                        side.line == Line::Solid
                            && if straddle.left {
                                offset < -reach
                            } else {
                                offset > reach
                            }
                    })
            });
            if solid {
                straddle.faulted = true;
                raised.push(FaultKind::SolidLineCrossed);
            }
        }

        // The outline off the carriageway: a corner, moved out from the middle by the margin, is off it.
        let margin = if self.off_carriageway {
            tolerances.release_margin_m
        } else {
            tolerances.touch_margin_m
        };
        let off = outline
            .iter()
            .any(|corner| !map.on_carriageway(beyond(*corner, middle, margin)));
        if off && !self.off_carriageway {
            raised.push(FaultKind::LeftCarriageway);
        }
        self.off_carriageway = off;

        // Junctions: the middle leaves its lane into a junction (remember how), comes out into another lane (judge
        // the turn, or the way in past a no-entry sign).
        let on = centre.map(|location| location.on);
        let in_junction =
            matches!(on, Some(Link::Connector(_))) || map.junction_at(middle).is_some();
        match (on, centre) {
            (Some(Link::Lane(lane)), Some(location)) => {
                if let Some(entry) = self.entry.take() {
                    if entry.lane != lane {
                        self.judge_passage(
                            &entry, lane, &location, movement, moment, streets, dated,
                        );
                    } else if let Some(red) = self.red_turn.take() {
                        // Back into the lane it came from, having passed its line on red.
                        dated.push((FaultKind::RedLight, red.tick, red.place));
                    }
                }
            }
            _ => {
                if in_junction
                    && self.entry.is_none()
                    && let Some(Link::Lane(lane)) = self.last_on
                {
                    let sides = [Side::Left, Side::Right];
                    let turns = [Manoeuvre::TurningLeft, Manoeuvre::TurningRight];
                    self.entry = Some(Entry {
                        lane,
                        tick: moment.now,
                        place: moment.centre,
                        signalled: sides.map(|side| signalled(moment, side, rules)),
                        observed: turns.map(|turn| observed(moment, turn, drive)),
                    });
                }
            }
        }

        // Driving forwards against the lane the middle is on: the metres along it the wrong way, in one stretch.
        if let (Some(location), Some(last)) = (centre, self.last_middle)
            && matches!(location.on, Link::Lane(_))
            && moment.speed > REST_SPEED
        {
            let along = dot(sub(middle, last), location.direction);
            if along < 0.0 {
                let stretch = self.against.get_or_insert(Against {
                    travelled: 0.0,
                    faulted: false,
                });
                stretch.travelled -= along;
                if !stretch.faulted && stretch.travelled > tolerances.wrong_way_m {
                    stretch.faulted = true;
                    raised.push(FaultKind::WrongWay);
                }
            } else if along > 0.0 {
                self.against = None;
            }
        }

        self.last_front = Some(front);
        self.last_middle = Some(middle);
        self.last_on = on;
    }

    /// The middle came out of a junction into `lane` (not the one it left), moving along `movement`: into a lane
    /// against its direction (past a no-entry sign, a fault for the stretch, whether the car drives in or backs in:
    /// review of slice 3, round 1, F6), or a turn, judged as the car left its lane. A turn on red the profile allows
    /// is no fault only to the kerb side.
    #[allow(clippy::too_many_arguments)]
    fn judge_passage(
        &mut self,
        entry: &Entry,
        lane: u32,
        location: &Location,
        movement: Point,
        moment: &Moment,
        streets: &Streets,
        dated: &mut Vec<(FaultKind, u64, Point)>,
    ) {
        let (map, network) = (streets.map, streets.map.network());
        let red = self.red_turn.take();
        let ran_red = |dated: &mut Vec<(FaultKind, u64, Point)>| {
            if let Some(red) = red {
                dated.push((FaultKind::RedLight, red.tick, red.place));
            }
        };
        if dot(movement, location.direction) < 0.0 {
            ran_red(dated);
            if network.lanes[lane as usize].no_entry {
                dated.push((FaultKind::NoEntry, moment.now, moment.centre));
                self.against = Some(Against {
                    travelled: 0.0,
                    faulted: true,
                });
            }
            return;
        }
        if moment.speed < 0.0 {
            // Backing through a junction is no turn to signal.
            ran_red(dated);
            return;
        }
        // The path taken: from the lane left to the lane come out in, or else to a lane beside it the same way (a
        // move into the lane beside on the way, round a bend or straight on, is no turn: review of slice 3, round 3,
        // F4).
        let around = map.run_around(lane, RUN_REACH_M);
        let path = network
            .connectors
            .iter()
            .find(|path| path.from == entry.lane && around.contains(&path.to))
            .or_else(|| {
                network.connectors.iter().find(|path| {
                    path.from == entry.lane
                        && around
                            .iter()
                            .any(|&near| crate::route::beside_or_same(network, path.to, near))
                })
            });
        let turn = match path {
            Some(path) => Some(path.turn),
            None => {
                let from = Link::Lane(entry.lane);
                let (_, before) = map.point_at(from, map.length(from));
                let (_, after) = map.point_at(Link::Lane(lane), 0.0);
                turn_between(before, after)
            }
        };
        let Some(turn) = turn else {
            ran_red(dated);
            return;
        };
        let kerb_side = match streets.profile.driving_side {
            DrivingSide::Right => Turn::Right,
            DrivingSide::Left => Turn::Left,
        };
        if turn != kerb_side {
            ran_red(dated);
        }
        if !network
            .connectors
            .iter()
            .any(|path| path.from == entry.lane && path.turn == turn)
        {
            dated.push((FaultKind::WrongLaneForTurn, entry.tick, entry.place));
        }
        let side = match turn {
            Turn::Left => 0,
            Turn::Right => 1,
            Turn::Straight => return,
        };
        if !entry.observed[side] {
            dated.push((FaultKind::ObservationTurning, entry.tick, entry.place));
        }
        if !entry.signalled[side] {
            dated.push((FaultKind::SignalTurning, entry.tick, entry.place));
        }
    }

    /// For tests: a crossing remembered as begun on lane `lane`.
    #[cfg(test)]
    pub(crate) fn damage_straddle(&mut self, lane: u32) {
        self.straddles.push(Straddle {
            lane,
            left: false,
            faulted: false,
            signalled: [false; 2],
            observed: [false; 2],
            middle: Middle::Unseen,
        });
    }

    /// Refuses memory that does not fit the network, holds a time after `tick`, or a place that is not finite.
    pub fn check(&self, map: &RoadMap, tick: u64) -> Result<(), String> {
        let network = map.network();
        let lines = network.stop_lines.len() as u32;
        let link_ok = |link: &Link| match *link {
            Link::Lane(id) => (id as usize) < network.lanes.len(),
            Link::Connector(id) => (id as usize) < network.connectors.len(),
        };
        let mut points: Vec<Point> = [self.last_front, self.last_middle]
            .into_iter()
            .flatten()
            .collect();
        points.extend(self.entry.map(|entry| entry.place));
        points.extend(self.red_turn.map(|red| red.place));
        let fits = self.stopped_at.is_none_or(|line| line < lines)
            && self.ambers.iter().all(|amber| {
                (amber.group as usize) < network.groups.len()
                    && amber.could_not_stop.iter().all(|&line| line < lines)
            })
            && self
                .straddles
                .iter()
                .all(|straddle| (straddle.lane as usize) < network.lanes.len())
            && self
                .red_turn
                .is_none_or(|red| red.line < lines && red.tick <= tick)
            && self.last_on.as_ref().is_none_or(link_ok)
            && self.entry.is_none_or(|entry| {
                (entry.lane as usize) < network.lanes.len() && entry.tick <= tick
            })
            && self
                .against
                .is_none_or(|against| against.travelled.is_finite() && against.travelled >= 0.0)
            && points.iter().flatten().all(|v| v.is_finite());
        if fits {
            Ok(())
        } else {
            Err("the street fault engine's memory does not fit the road network".to_string())
        }
    }
}

/// Whether stop lines `a` and `b` (indices) make one line across an approach: the same line, or lines of the same
/// kind at the ends of lanes side by side going the same way (review of slice 3, round 4, F2).
fn one_line(network: &Network, a: u32, b: u32) -> bool {
    let (x, y) = (
        &network.stop_lines[a as usize],
        &network.stop_lines[b as usize],
    );
    a == b || (x.kind == y.kind && crate::route::beside_or_same(network, x.lane, y.lane))
}

/// How far before a line a road user at `speed` needs to stop for an amber, by the profile's rule: its reaction
/// distance and its braking distance. The one rule for the player's car and the other drivers (review of slice 4,
/// round 1, F6): a line closer than this when the amber begins is one it could not stop at.
pub(crate) fn amber_needed_m(profile: &Profile, speed: f32) -> f32 {
    let v = speed.max(0.0);
    v * profile.reaction_s + v * v / (2.0 * profile.amber_braking_mps2)
}

/// Whether a road user `distance` metres before a line at `speed` when an amber begins may pass that line on the
/// amber, by the profile's rule, policy included: under "proceed", always; under "stop if able", only if it could no
/// longer stop (`amber_needed_m`). The one function the fault engine and the other drivers both judge an amber by
/// (review of slice 4, round 1, F6, and round 2, F8).
pub(crate) fn amber_excused(profile: &Profile, distance: f32, speed: f32) -> bool {
    match profile.amber {
        AmberRule::Proceed => true,
        AmberRule::StopIfAble => distance < amber_needed_m(profile, speed),
    }
}

/// The lane that owns the place `p`: the one question the amber, the stop and the crossing of a line ask (review of
/// slice 3, round 6, F4). On the line between two lanes the matching gives the lane on the right, as a stop line's
/// half-open span does.
fn lane_under(map: &RoadMap, p: Point) -> Option<Location> {
    map.locate_lane(p)
}

// Twice the tolerance a line may sit off its lane's end (review of slice 4, round 1, F10).
const PROBE_M: f32 = 2.0 * road_network::JOIN_M;

fn behind(p: Point, forward: Point) -> Point {
    [p[0] - forward[0] * PROBE_M, p[1] - forward[1] * PROBE_M]
}

/// The approach direction and lines ahead of the front. Between a lane end and its paint
/// the front has left the lane. Ask behind it as for a crossing, then measure from the front.
fn approach_lines(
    map: &RoadMap,
    front: Point,
    middle: Point,
    horizon: f32,
) -> Option<(Point, Vec<(u32, f32)>)> {
    if let Some(at) = lane_under(map, front) {
        return Some((at.direction, map.stop_lines_ahead(&at, horizon)));
    }
    let direction = lane_under(map, middle)?.direction;
    let probe = lane_under(map, behind(front, direction))?;
    let mut lines = map.stop_lines_ahead(&probe, PROBE_M + road_network::JOIN_M);
    lines.retain_mut(|(index, distance)| {
        let line = &map.network().stop_lines[*index as usize];
        let lane = Link::Lane(line.lane);
        let (end, forward) = map.point_at(lane, map.length(lane));
        *distance = dot(sub(line.ends[0], front), forward);
        dot(sub(front, end), forward) >= 0.0 && (0.0..=horizon).contains(distance)
    });
    (!lines.is_empty()).then_some((probe.direction, lines))
}

/// Where a point moving from `from` to `to` crosses the line through `ends` going `forward`: from before it or on it
/// to strictly beyond it. Reaching the line is not passing it (review of slice 3, round 1, F3): a car may stop with
/// its front on the line, and passes it when it goes on. Whose line it is, the caller asks `lane_under`.
fn crossing(from: Point, to: Point, ends: [Point; 2], forward: Point) -> Option<Point> {
    let before = dot(sub(from, ends[0]), forward);
    let after = dot(sub(to, ends[0]), forward);
    if !(before <= 0.0 && after > 0.0) {
        return None;
    }
    let t = before / (before - after);
    Some([
        from[0] + (to[0] - from[0]) * t,
        from[1] + (to[1] - from[1]) * t,
    ])
}

/// The turn from travelling along `before` to travelling along `after` (unit vectors): straight within 45°, left
/// or right up to 135°, and none beyond (turning back).
fn turn_between(before: Point, after: Point) -> Option<Turn> {
    let ahead = dot(before, after);
    // Right of travel, with x east and z south: (-z, x).
    let rightwards = dot([-before[1], before[0]], after);
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    if ahead > diagonal {
        Some(Turn::Straight)
    } else if ahead < -diagonal {
        None
    } else if rightwards > 0.0 {
        Some(Turn::Right)
    } else {
        Some(Turn::Left)
    }
}

/// `corner` moved `margin` further from `middle`.
fn beyond(corner: Point, middle: Point, margin: f32) -> Point {
    let out = sub(corner, middle);
    let length = dot(out, out).sqrt();
    if length == 0.0 {
        return corner;
    }
    [
        corner[0] + out[0] / length * margin,
        corner[1] + out[1] / length * margin,
    ]
}

fn mean(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

#[cfg(test)]
#[path = "street_tests.rs"]
mod tests;
