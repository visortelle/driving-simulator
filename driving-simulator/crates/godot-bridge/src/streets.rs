//! The road network as the game draws it: plain functions from the network the simulation drives on to Godot's
//! types, and the route's next instruction. Drawing only; nothing here is judged.

use crate::route_work::{Branch, RouteWork};
use godot::prelude::*;
use sim_core::RoadMap;
use sim_core::road_network::{AreaKind, Beyond, Line, Link, Point, SignKind, StopKind};
use sim_core::route::RoutePlan;

pub fn points(line: &[Point]) -> PackedVector2Array {
    let mut packed = PackedVector2Array::new();
    for [x, z] in line {
        packed.push(Vector2::new(*x, *z));
    }
    packed
}

pub fn point([x, z]: Point) -> Vector2 {
    Vector2::new(x, z)
}

/// The polygons of one kind: "junction", "crossing", "bay", "pavement", "block", "median", "training_ground".
pub fn polygons(map: &RoadMap, kind: &str) -> Array<PackedVector2Array> {
    let network = map.network();
    let mut all = Array::new();
    let mut add = |line: &[Point]| all.push(&points(line));
    match kind {
        "junction" => network.junctions.iter().for_each(|j| add(&j.area)),
        "crossing" => network.crossings.iter().for_each(|c| add(&c.area)),
        "bay" => network.bays.iter().for_each(|b| add(&b.area)),
        _ => {
            let wanted = match kind {
                "pavement" => AreaKind::Pavement,
                "block" => AreaKind::Block,
                "median" => AreaKind::Median,
                "training_ground" => AreaKind::TrainingGround,
                _ => return all,
            };
            for area in network.areas.iter().filter(|area| area.kind == wanted) {
                add(&area.polygon);
            }
        }
    }
    all
}

/// What lies on one side of a lane: "kerb", "lane" (going the same way), "opposite" or "median"; and the line there:
/// "none", "broken" or "solid".
pub fn side(map: &RoadMap, lane: usize, right: bool) -> Option<(&'static str, &'static str)> {
    let lane = map.network().lanes.get(lane)?;
    let side = if right { lane.right } else { lane.left };
    let beyond = match side.beyond {
        Beyond::Kerb => "kerb",
        Beyond::Lane {
            same_direction: true,
            ..
        } => "lane",
        Beyond::Lane { .. } => "opposite",
        Beyond::Median => "median",
    };
    let line = match side.line {
        Line::None => "none",
        Line::Broken => "broken",
        Line::Solid => "solid",
    };
    Some((beyond, line))
}

pub fn stop_kind(kind: StopKind) -> &'static str {
    match kind {
        StopKind::Signal(_) => "signal",
        StopKind::Stop => "stop",
        StopKind::GiveWay => "give_way",
    }
}

/// A sign's kind as the game names it, and the speed of a limit sign (else 0).
pub fn sign_kind(kind: SignKind) -> (&'static str, i32) {
    match kind {
        SignKind::Stop => ("stop", 0),
        SignKind::GiveWay => ("give_way", 0),
        SignKind::PriorityRoad => ("priority_road", 0),
        SignKind::SpeedLimit(kmh) => ("speed_limit", i32::from(kmh)),
        SignKind::NoEntry => ("no_entry", 0),
        SignKind::OneWay => ("one_way", 0),
        SignKind::PedestrianCrossing => ("pedestrian_crossing", 0),
    }
}

/// Where to write a street's name on the map: the middle of its longest lane, and that lane's direction, as
/// (x, z, direction x, direction z); zero for a street with no lane.
pub fn street_label(map: &RoadMap, street: usize) -> Vector4 {
    let network = map.network();
    let longest = (0..network.lanes.len())
        .filter(|&id| network.lanes[id].street as usize == street)
        .map(|id| (map.length(Link::Lane(id as u32)), id))
        .fold(
            None,
            |best: Option<(f32, usize)>, (length, id)| match best {
                Some((b, _)) if b >= length => best,
                _ => Some((length, id)),
            },
        );
    let Some((length, id)) = longest else {
        return Vector4::ZERO;
    };
    let ([x, z], [dx, dz]) = map.point_at(Link::Lane(id as u32), length / 2.0);
    Vector4::new(x, z, dx, dz)
}

/// The route's line from its start to its end, for the map (`sim_core::route::overlay`, where it is tested): where
/// the route moves into the lane beside, the line moves across on the stretch the route allows it on.
pub fn route_points(map: &RoadMap, name: &str) -> PackedVector2Array {
    points(&sim_core::route::overlay(map, name))
}

pub fn plan(map: &RoadMap, name: &str, work: &RouteWork) -> Option<RoutePlan> {
    work.count(Branch::Plan);
    RoutePlan::new(map, name)
}

/// The next instruction of the route for a car at `car` on step `step` (the key of its words, and how far
/// away it is), or the note for being off the route.
pub fn instruction(
    map: &RoadMap,
    plan: Option<&RoutePlan>,
    step: usize,
    off_route: bool,
    car: Point,
    work: &RouteWork,
) -> (String, f32) {
    if off_route {
        work.count(Branch::OffRoute);
        return ("route.off".to_string(), -1.0);
    }
    let Some(plan) = plan else {
        work.count(Branch::NoPlan);
        return (String::new(), -1.0);
    };
    let Some(&lane) = plan.lanes.get(step) else {
        work.count(Branch::NoLane);
        return (String::new(), -1.0);
    };
    let link = Link::Lane(lane);
    work.count(Branch::Answered);
    // Keep the distance from the lane's end whenever the projection falls outside the lane.
    let s = match map.locate_on(link, car) {
        Some(location) => location.s,
        None => {
            work.count(Branch::BeyondLane);
            map.length(link)
        }
    };
    let next = plan.instruction(map, step, s);
    (next.key(), next.distance_m())
}
