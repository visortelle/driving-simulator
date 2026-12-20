//! The same two attempts through the simulation and its server, indexed by the tick each input completes.
use sim_core::{Input, Lever, PEDAL_FULL, Presses};

pub const END: u64 = 640;
pub const BOUNDARIES: [u64; 36] = [
    0, 44, 45, 46, 183, 184, 185, 224, 225, 226, 299, 300, 301, 362, 363, 364, 365, 369, 370, 371,
    428, 429, 430, 449, 450, 451, 599, 600, 601, 628, 629, 630, 632, 633, 634, END,
];

pub fn input(tick: u64) -> Input {
    Input {
        reset: tick == 450,
        presses: if tick == 45 || tick == 450 {
            Presses::IGNITION
        } else {
            Presses::NONE
        },
        starter: matches!(tick, 184..=363 | 370..=429 | 450..=632),
        lever: Lever::Slot1,
        clutch: if (364..370).contains(&tick) {
            0
        } else {
            PEDAL_FULL
        },
        ..Input::default()
    }
}
