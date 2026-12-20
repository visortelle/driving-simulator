//! Work done for the route display. Only the test-support build keeps counts, one set per node.

#[cfg(feature = "test-support")]
use godot::prelude::*;
#[cfg(feature = "test-support")]
use sim_core::{
    RoadMap,
    road_network::{Link, Point},
    route::RoutePlan,
};

#[derive(Default)]
pub struct RouteWork {
    #[cfg(feature = "test-support")]
    counts: std::cell::Cell<[u64; 9]>,
}

pub enum Branch {
    Plan,
    NoRoute,
    NoState,
    NoProgress,
    OffRoute,
    NoPlan,
    NoLane,
    Answered,
    // A subset of Answered: locate_on returned no point on this lane.
    BeyondLane,
}

impl RouteWork {
    #[inline]
    pub fn count(&self, _branch: Branch) {
        #[cfg(feature = "test-support")]
        {
            let mut counts = self.counts.get();
            counts[_branch as usize] += 1;
            self.counts.set(counts);
        }
    }

    #[cfg(feature = "test-support")]
    pub fn counts(&self) -> VarDictionary {
        let mut result = VarDictionary::new();
        let counts = self.counts.get();
        for (branch, name) in [
            (Branch::Plan, "plans"),
            (Branch::NoRoute, "no_route"),
            (Branch::NoState, "no_state"),
            (Branch::NoProgress, "no_progress"),
            (Branch::OffRoute, "off_route"),
            (Branch::NoPlan, "no_plan"),
            (Branch::NoLane, "no_lane"),
            (Branch::Answered, "answered"),
            (Branch::BeyondLane, "beyond_lane"),
        ] {
            result.set(name, counts[branch as usize] as i64);
        }
        result
    }
}

// The original display path. Build a fresh plan here without counting it as production work.
#[cfg(feature = "test-support")]
fn reference_instruction(
    map: &RoadMap,
    name: &str,
    step: usize,
    off_route: bool,
    car: Point,
) -> (String, f32) {
    if off_route {
        return ("route.off".to_string(), -1.0);
    }
    let Some(plan) = RoutePlan::new(map, name) else {
        return (String::new(), -1.0);
    };
    let Some(&lane) = plan.lanes.get(step) else {
        return (String::new(), -1.0);
    };
    let link = Link::Lane(lane);
    // Past the lane's end (in the junction after it): the instruction for that junction, here.
    let s = map
        .locate_on(link, car)
        .map_or(map.length(link), |location| location.s);
    let next = plan.instruction(map, step, s);
    (next.key(), next.distance_m())
}

#[cfg(feature = "test-support")]
pub fn sweep(map: &RoadMap, name: &str, plan: &RoutePlan, work: &RouteWork) -> VarDictionary {
    let before = work.counts.get()[Branch::BeyondLane as usize];
    let mut samples = 0;
    let mut mismatches = PackedStringArray::new();
    let mut check = |step: usize, car: Point| {
        for off in [false, true] {
            samples += 1;
            let old = reference_instruction(map, name, step, off, car);
            let new = crate::streets::instruction(map, Some(plan), step, off, car, work);
            if old.0 != new.0 || old.1.to_bits() != new.1.to_bits() {
                let message = format!("step {step} at {car:?} off={off}: {old:?} vs {new:?}");
                mismatches.push(&GString::from(message.as_str()));
            }
        }
    };
    for (step, &lane) in plan.lanes.iter().enumerate() {
        let link = Link::Lane(lane);
        let length = map.length(link);
        let half = map.network().lanes[lane as usize].width * 0.5;
        let inside = half - 0.1;
        let outside = half + 1.0;
        for fraction in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let ([x, z], [dx, dz]) = map.point_at(link, fraction * length);
            for offset in [0.0, inside, -inside, outside, -outside] {
                check(step, [x - dz * offset, z + dx * offset]);
            }
        }
        // point_at clamps to the lane, so extend along each end's tangent ourselves.
        for along in [-3.0, -0.5, 0.5, 3.0, 10.0] {
            let ([x, z], [dx, dz]) = map.point_at(link, if along < 0.0 { 0.0 } else { length });
            check(step, [x + dx * along, z + dz * along]);
        }
    }
    let start = map.point_at(Link::Lane(plan.lanes[0]), 0.0).0;
    check(plan.lanes.len(), start);
    check(1_000_000, start);
    let beyond = work.counts.get()[Branch::BeyondLane as usize] - before;
    let mut result = VarDictionary::new();
    result.set("samples", samples);
    result.set("beyond", beyond as i64);
    result.set("mismatches", &mismatches);
    result
}
