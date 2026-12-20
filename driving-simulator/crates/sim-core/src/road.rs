//! The car on the road network: where it is, its centre and its front matched to a lane (or, inside a junction, a
//! junction path) every tick; and the traffic lights, which run their plans on the simulation's clock as part of the
//! state (the tick each plan's cycles count from, so a plan can later be switched at the end of a cycle).

use road_network::{GroupId, Light, Location, Point, RoadMap};
use serde::{Deserialize, Serialize};

use crate::profile::Profile;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct RoadState {
    /// Under the car's centre and under its front after the last tick.
    pub centre: Option<Location>,
    pub front: Option<Location>,
    /// Per signal plan of the network, the tick its cycles count from.
    pub plans_started: Vec<u64>,
}

impl RoadState {
    pub fn new(map: &RoadMap) -> RoadState {
        RoadState {
            centre: None,
            front: None,
            plans_started: vec![0; map.network().plans.len()],
        }
    }

    /// Matches the car's centre and front, given as points on the ground.
    pub fn update(&mut self, map: &RoadMap, centre: Point, front: Point) {
        let locate = |p: Point| map.locate_lane(p).or_else(|| map.locate_connector(p));
        self.centre = locate(centre);
        self.front = locate(front);
    }

    /// The light a signal group shows at `tick`; red for a group with no plan. The plan is the map's, found once
    /// when the map was built (`RoadMap::plan_of`), never by a search here: the traffic asks this for every driver
    /// at a light in every step.
    pub fn light(&self, map: &RoadMap, profile: &Profile, group: GroupId, tick: u64) -> Light {
        match map.plan_of(group) {
            Some(i) => map.network().plans[i].light(
                group,
                tick.saturating_sub(self.plans_started[i]),
                profile.red_amber,
            ),
            None => Light::Red,
        }
    }

    /// Refuses a road state that does not fit the network, or holds a time after `tick`.
    pub fn check(&self, map: &RoadMap, tick: u64) -> Result<(), String> {
        let network = map.network();
        if self.plans_started.len() != network.plans.len()
            || self.plans_started.iter().any(|start| *start > tick)
        {
            return Err("the signals' state does not fit the road network".to_string());
        }
        for location in [self.centre, self.front].into_iter().flatten() {
            let known = match location.on {
                road_network::Link::Lane(id) => (id as usize) < network.lanes.len(),
                road_network::Link::Connector(id) => (id as usize) < network.connectors.len(),
            };
            let finite = [
                location.s,
                location.offset,
                location.direction[0],
                location.direction[1],
            ]
            .iter()
            .all(|v| v.is_finite());
            if !known || !finite {
                return Err("the car's place on the road network is not on it".to_string());
            }
        }
        Ok(())
    }
}
