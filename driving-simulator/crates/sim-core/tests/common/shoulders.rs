//! A preset that both a complete vehicle and one with no drawing can satisfy.
use sim_core::{Look, Rules};

pub fn rules() -> Rules {
    let mut rules =
        Rules::from_toml(include_str!("../../../../data/rules/presets/default.toml")).unwrap();
    let o = &mut rules.observation;
    o.van = None;
    o.truck = None;
    o.tractor_unit = None;
    for groups in [
        &mut o.moving_off,
        &mut o.reversing,
        &mut o.turning_left,
        &mut o.turning_right,
        &mut o.changing_lane_left,
        &mut o.changing_lane_right,
    ] {
        *groups = vec![vec![Look::LeftShoulder, Look::RightShoulder]];
    }
    rules
}
