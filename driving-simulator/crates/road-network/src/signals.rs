//! Fixed-time signal plans, read on the simulation's clock: the light a group shows a given number of ticks after
//! its plan started. Integer arithmetic only.

use serde::{Deserialize, Serialize};

use crate::{GroupId, SignalPlan};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Light {
    Red,
    /// Red and amber together, shortly before green, where the rules profile shows it.
    RedAmber,
    Green,
    Amber,
}

impl SignalPlan {
    /// The light of `group` `ticks` after the plan started, with red and amber shown together before green when
    /// `red_amber` is true. A group the plan never gives green stays red.
    pub fn light(&self, group: GroupId, ticks: u64, red_amber: bool) -> Light {
        let cycle = self.cycle_ticks;
        let t = ((ticks + (cycle - self.offset_ticks) as u64) % cycle as u64) as u32;
        let windows = || self.greens.iter().filter(|green| green.group == group);
        if windows().any(|green| (green.from..green.to).contains(&t)) {
            return Light::Green;
        }
        // Ticks since a window ended, and until one starts, counted round the cycle.
        if windows().any(|green| (t + cycle - green.to) % cycle < self.amber_ticks) {
            return Light::Amber;
        }
        if red_amber
            && windows().any(|green| {
                let until = (green.from + cycle - t) % cycle;
                until > 0 && until <= self.red_amber_ticks
            })
        {
            return Light::RedAmber;
        }
        Light::Red
    }
}
