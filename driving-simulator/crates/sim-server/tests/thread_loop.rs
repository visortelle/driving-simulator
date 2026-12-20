//! The server thread's loop with a clock the test controls: messages already waiting are read before overdue
//! ticks run, so every tick uses the newest controls. The clock holds the thread still at a chosen reading, so
//! the test knows exactly what is queued when the thread goes on; nothing sleeps.

use sim_core::{Exercise, Input, Rules, Sim, SimConfig, VehicleParams};
use sim_protocol::{ClientMessage, ServerMessage};
use sim_server::{Clock, Pacing};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");

fn new_sim(seed: u64) -> Sim {
    let config = SimConfig {
        vehicle: VehicleParams::from_toml(SEDAN).unwrap(),
        exercise: Exercise::from_toml(include_str!("../../../data/exercises/free.toml")).unwrap(),
        rules: Rules::from_toml(include_str!("../../../data/rules/presets/default.toml")).unwrap(),
        world: None,
    };
    Sim::new(config, seed).unwrap()
}

/// A clock whose time the test sets. At reading number `hold_at` it stops the reading thread until released.
#[derive(Clone)]
struct GatedClock(Arc<(Mutex<Gate>, Condvar)>);

struct Gate {
    now: Duration,
    readings: u64,
    hold_at: u64,
    holding: bool,
    released: bool,
}

impl GatedClock {
    fn holding_at(reading: u64) -> GatedClock {
        let gate = Gate {
            now: Duration::ZERO,
            readings: 0,
            hold_at: reading,
            holding: false,
            released: false,
        };
        GatedClock(Arc::new((Mutex::new(gate), Condvar::new())))
    }

    fn wait_until_holding(&self) {
        let (lock, wake) = &*self.0;
        let mut gate = lock.lock().unwrap();
        while !gate.holding {
            gate = wake.wait(gate).unwrap();
        }
    }

    fn release_at(&self, now: Duration) {
        let (lock, wake) = &*self.0;
        let mut gate = lock.lock().unwrap();
        gate.now = now;
        gate.released = true;
        wake.notify_all();
    }
}

impl Clock for GatedClock {
    fn now(&self) -> Duration {
        let (lock, wake) = &*self.0;
        let mut gate = lock.lock().unwrap();
        gate.readings += 1;
        if gate.readings == gate.hold_at {
            gate.holding = true;
            wake.notify_all();
            while !gate.released {
                gate = wake.wait(gate).unwrap();
            }
        }
        gate.now
    }
}

#[test]
fn input_already_waiting_is_read_before_overdue_ticks_run() {
    // Readings 1 and 2 are the loop's first round (it starts the schedule at time 0); reading 3 opens the
    // second round, where the clock holds the thread.
    let clock = GatedClock::holding_at(3);
    let client = sim_server::spawn(new_sim(1), Pacing::RealTime(Box::new(clock.clone())));
    clock.wait_until_holding();
    // While the thread is held: full throttle and full right lock (the wheels turn even in P), then everything
    // released. Then 84 ms have passed: 5 ticks due.
    let throttle = Input::from_fractions(1.0, 0.0, 1.0, false);
    client
        .send(&ClientMessage::Input(sim_server::frame(0, &throttle)))
        .unwrap();
    client
        .send(&ClientMessage::Input(sim_server::frame(
            0,
            &Input::default(),
        )))
        .unwrap();
    clock.release_at(Duration::from_millis(84));

    let mut states = Vec::new();
    while states.len() < 5 {
        match client.recv().unwrap() {
            ServerMessage::State(state) => states.push(state),
            other => panic!("unexpected {other:?}"),
        }
    }
    // All five overdue ticks ran with the newest controls: the released pedals.
    let mut direct = new_sim(1);
    for _ in 0..5 {
        direct.step(Input::default());
    }
    assert_eq!(states[4], sim_server::state_update(&direct, None));
}
