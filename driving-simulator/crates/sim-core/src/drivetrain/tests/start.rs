//! Starting is part of the same step as selection, clutch and stall.

use super::*;
use DrivetrainEvent::{EngineStarted, Moved, Refused, StarterRefused};
use params::StarterLock;

fn start() -> Input {
    Input {
        starter: true,
        clutch: PEDAL_FULL,
        presses: Presses::IGNITION,
        ..Input::default()
    }
}

fn hold() -> Input {
    Input {
        presses: Presses::NONE,
        ..start()
    }
}

fn step(
    state: &mut Drivetrain,
    table: &DrivetrainParams,
    input: Input,
    speed: f32,
    expected: &[DrivetrainEvent],
) -> Push {
    let mut events = Vec::new();
    let push = state.step(table, RADIUS, &input, speed, &mut events);
    assert_eq!(events, expected, "{input:?} leaves {state:?}");
    push
}

fn off(table: &DrivetrainParams) -> Drivetrain {
    Drivetrain::new(table, EngineAtStart::Off)
}

fn turning(turned: u16, wait_lit: bool) -> EngineState {
    EngineState::Turning { turned, wait_lit }
}

#[test]
fn ignition_and_starter_have_different_edges() {
    let table = read(AUTOMATIC).unwrap();
    let mut state = off(&table);
    let at_rest = Input::default();
    for _ in 0..2 {
        step(
            &mut state,
            &table,
            hold(),
            0.0,
            &[StarterRefused(StarterRefusal::IgnitionOff)],
        );
        step(&mut state, &table, hold(), 0.0, &[]);
        step(&mut state, &table, at_rest, 0.0, &[]);
    }
    step(
        &mut state,
        &table,
        hold(),
        0.0,
        &[StarterRefused(StarterRefusal::IgnitionOff)],
    );
    step(&mut state, &table, start(), 0.0, &[]);
    assert_eq!(state.engine, turning(1, false));
    step(&mut state, &table, start(), 0.0, &[]);
    assert!(!state.ignition && !state.view().turning);
    step(&mut state, &table, at_rest, 0.0, &[]);
    step(&mut state, &table, start(), 0.0, &[]);
    for _ in 1..47 {
        step(&mut state, &table, hold(), 0.0, &[]);
    }
    assert_eq!(state.engine, turning(47, false));
    step(&mut state, &table, at_rest, 0.0, &[]);
    assert_stalled(&state);
    for _ in 0..47 {
        step(&mut state, &table, hold(), 0.0, &[]);
    }
    let push = step(&mut state, &table, hold(), 0.0, &[EngineStarted]);
    assert!(state.view().running);
    assert_eq!(push.drive_n, 0.0);
    step(&mut state, &table, hold(), 0.0, &[]);
    step(
        &mut state,
        &table,
        Input {
            brake: PEDAL_FULL,
            presses: Presses::DRIVE,
            ..at_rest
        },
        0.0,
        &[Moved(Selector::Drive)],
    );
    let gas = Input {
        throttle: PEDAL_FULL,
        ..hold()
    };
    let push = step(
        &mut state,
        &table,
        gas,
        0.0,
        &[StarterRefused(StarterRefusal::Running)],
    );
    assert_eq!(push.drive_n, 5000.0);
    step(&mut state, &table, gas, 1.0, &[]);
    let stop = Input {
        presses: Presses::IGNITION,
        ..gas
    };
    assert_eq!(step(&mut state, &table, stop, 1.0, &[]).drive_n, 0.0);
    assert!(!state.ignition && !state.view().running);
}

#[test]
fn a_start_uses_the_lock_after_the_shift() {
    let table = read(AUTOMATIC).unwrap();
    let locked = StarterRefused(StarterRefusal::Selector);
    for (press, gear) in [
        (Presses::DRIVE, Selector::Drive),
        (Presses::REVERSE, Selector::Reverse),
    ] {
        let mut state = off(&table);
        let shift = Input {
            brake: PEDAL_FULL,
            presses: press.with(Presses::IGNITION),
            ..hold()
        };
        step(&mut state, &table, shift, 0.0, &[Moved(gear), locked]);
        assert_stalled(&state);
        step(&mut state, &table, hold(), 0.0, &[]);
        let neutral = Input {
            presses: Presses::NEUTRAL,
            ..hold()
        };
        step(
            &mut state,
            &table,
            neutral,
            5.0,
            &[Moved(Selector::Neutral)],
        );
        assert_eq!(state.engine, turning(1, false));
        step(
            &mut state,
            &table,
            Input {
                presses: press,
                ..hold()
            },
            0.0,
            &[Moved(gear), locked],
        );
        step(&mut state, &table, hold(), 0.0, &[]);
        assert_stalled(&state);
    }
    let mut state = off(&table);
    let no_brake = Input {
        presses: Presses::IGNITION.with(Presses::DRIVE),
        ..hold()
    };
    step(
        &mut state,
        &table,
        no_brake,
        0.0,
        &[Refused(Selector::Drive)],
    );
    assert!(state.view().turning);
    let shifts = Input {
        brake: PEDAL_FULL,
        presses: Presses::REVERSE.with(Presses::NEUTRAL).with(Presses::DRIVE),
        ..hold()
    };
    step(
        &mut state,
        &table,
        shifts,
        0.0,
        &[
            Moved(Selector::Reverse),
            Moved(Selector::Neutral),
            Moved(Selector::Drive),
            locked,
        ],
    );

    let mut table = manual();
    let mut state = off(&table);
    let clutch = StarterRefused(StarterRefusal::Clutch);
    let short = Input {
        clutch: 42_597,
        lever: Lever::Slot1,
        ..hold()
    };
    let open = Input {
        clutch: 42_598,
        ..short
    };
    let trying = Input {
        presses: Presses::IGNITION,
        clutch: PEDAL_FULL / 2,
        ..short
    };
    step(&mut state, &table, trying, 0.0, &[clutch]);
    step(&mut state, &table, short, 0.0, &[]);
    assert_stalled(&state);
    step(&mut state, &table, open, 0.0, &[]);
    assert_eq!(state.engine, turning(1, true));
    let lost = step(&mut state, &table, short, 0.0, &[clutch]);
    assert!(lost.holding_n > 0.0 && lost.drive_n == 0.0);
    step(&mut state, &table, short, 0.0, &[]);
    step(&mut state, &table, open, 0.0, &[]);
    assert_eq!(state.engine, turning(1, true));

    table.starter.as_mut().unwrap().lock = StarterLock::Neutral;
    let mut state = off(&table);
    let neutral = StarterRefused(StarterRefusal::Neutral);
    step(&mut state, &table, trying, 0.0, &[neutral]);
    let reverse = Input {
        lever: Lever::Reverse,
        ..hold()
    };
    step(&mut state, &table, reverse, 1.0, &[]);
    assert_eq!(
        (state.view().taken, state.view().asked),
        (Some(Gear::Neutral), Some(Gear::Reverse))
    );
    assert!(state.view().turning);
    step(&mut state, &table, reverse, 0.0, &[neutral]);
    assert_eq!(state.view().taken, Some(Gear::Reverse));
    assert_stalled(&state);
}

/// Durations in ticks, without using the production conversion to calculate expectations.
fn timed(table: &mut DrivetrainParams, n: u16, l: u16, w: u16) {
    let starter = table.starter.as_mut().unwrap();
    starter.time_s = f32::from(n) / 60.0;
    starter.wait_s = (w > 0).then_some(f32::from(w) / 60.0);
    starter.wait_factor = (w > 0).then_some(f32::from(l) / f32::from(n));
    assert_eq!(table.check(), Ok(()));
}

#[test]
fn the_first_turn_decides_the_duration() {
    let mut table = manual();
    timed(&mut table, 3, 9, 6);
    for (delay, duration) in [(0, 9), (5, 9), (6, 3), (7, 3)] {
        let mut state = off(&table);
        for tick in 0..delay + duration {
            let input = Input {
                starter: tick >= delay,
                presses: if tick == 0 {
                    Presses::IGNITION
                } else {
                    Presses::NONE
                },
                ..hold()
            };
            let fires = tick + 1 == delay + duration;
            let events = if fires { &[EngineStarted][..] } else { &[] };
            let push = step(&mut state, &table, input, 0.0, events);
            assert_eq!(push.drive_n, 0.0);
            assert_eq!(state.preheat, 6_u16.saturating_sub(tick));
            assert_eq!(state.view().lamps.wait, tick < 6);
            if tick < delay {
                assert_stalled(&state);
            } else if fires {
                assert!(state.view().running);
                assert_eq!(state.engine_speed, 400.0 * RPM);
            } else {
                assert_eq!(state.engine, turning(tick + 1 - delay, delay < 6));
                assert_eq!(state.engine_speed, 250.0 * RPM);
            }
        }
        let drive = pedals(1.0, 0.0, Lever::Slot1);
        let drive = Input {
            clutch: 42_598,
            ..drive
        };
        step(&mut state, &table, drive, 0.0, &[]);
        assert!(step(&mut state, &table, pedals(1.0, 0.0, Lever::Slot1), 0.0, &[]).drive_n > 0.0);
    }
    let mut state = off(&table);
    for tick in 0..6 {
        step(
            &mut state,
            &table,
            if tick == 0 { start() } else { hold() },
            0.0,
            &[],
        );
    }
    step(&mut state, &table, Input::default(), 0.0, &[]);
    assert_stalled(&state);
    step(&mut state, &table, hold(), 0.0, &[]);
    assert_eq!(state.engine, turning(1, false));
    step(&mut state, &table, start(), 0.0, &[]);
    assert!(!state.ignition && state.preheat == 0);
    step(&mut state, &table, start(), 0.0, &[]);
    assert_eq!((state.engine, state.preheat), (turning(1, true), 6));
}

#[test]
fn a_wait_longer_than_the_extended_start_ends_with_the_start() {
    let mut table = manual();
    timed(&mut table, 1, 3, 8);
    engine(&mut table).holding_torque_nm = vec![[0.0, 600.0]];
    let mut state = off(&table);
    step(&mut state, &table, start(), 0.0, &[]);
    assert_eq!(state.engine, turning(1, true));
    step(&mut state, &table, hold(), 0.0, &[]);
    assert!(state.preheat > 0);
    step(&mut state, &table, hold(), 0.0, &[EngineStarted]);
    assert_eq!(state.preheat, 0);
    step(&mut state, &table, Input::default(), 0.0, &[]);
    assert_stalled(&state);
    assert!(!state.view().lamps.wait);
    step(&mut state, &table, hold(), 0.0, &[EngineStarted]);
    assert_eq!(state.engine, EngineState::Running);
}

#[test]
fn the_starting_lamps_are_the_state_of_the_engine() {
    for mut table in [manual(), read(AUTOMATIC).unwrap()] {
        timed(&mut table, 2, 4, 2);
        let mut state = off(&table);
        let dark = EngineLamps::default();
        let lit = EngineLamps {
            battery: true,
            oil: true,
            engine: true,
            wait: false,
        };
        let wait = EngineLamps { wait: true, ..lit };
        assert_eq!(state.view().lamps, dark);
        let release = Input::default();
        let key = Input {
            starter: false,
            ..start()
        };
        for (input, lamps, phase) in [
            (key, wait, EngineState::Stopped),
            (hold(), wait, turning(1, true)),
            (hold(), lit, turning(2, true)),
            (release, lit, EngineState::Stopped),
            (hold(), lit, turning(1, false)),
            (hold(), dark, EngineState::Running),
            (release, dark, EngineState::Running),
            (key, dark, EngineState::Stopped),
        ] {
            state.step(&table, RADIUS, &input, 0.0, &mut Vec::new());
            assert_eq!(state.engine, phase);
            assert_eq!(state.view().lamps, lamps);
            if !table.has_engine() {
                assert_eq!(state.engine_speed, 0.0);
            }
        }
        assert_eq!(off(&table).view().lamps, dark);
        assert_eq!(
            Drivetrain::new(&table, EngineAtStart::Running).view().lamps,
            dark
        );
    }
}

#[test]
fn a_stall_can_start_again_in_the_same_tick() {
    let mut table = manual();
    engine(&mut table).holding_torque_nm = vec![[0.0, 600.0]];
    let released = pedals(0.0, 1.0, Lever::Slot1);
    let held = Input {
        starter: true,
        ..released
    };
    let running = || Drivetrain::new(&table, EngineAtStart::Running);
    let mut state = running();
    let stall = step(&mut state, &table, released, 0.0, &[]);
    assert_stalled(&state);
    assert!(state.view().lamps.battery && state.view().lamps.oil && state.view().lamps.engine);
    let mut state = running();
    assert_eq!(step(&mut state, &table, held, 0.0, &[]), stall);
    assert_eq!(state.engine, turning(1, false));
    timed(&mut table, 1, 1, 0);
    let mut state = Drivetrain::new(&table, EngineAtStart::Running);
    assert_eq!(step(&mut state, &table, held, 0.0, &[EngineStarted]), stall);
    assert!(state.view().running);
    // With first already taken and the clutch released, the stall's drive survives the lock refusal.
    let mut state = in_gear(FIRST, 400.0 * RPM);
    let input = Input {
        starter: true,
        clutch: 0,
        ..released
    };
    let push = step(
        &mut state,
        &table,
        input,
        0.0,
        &[StarterRefused(StarterRefusal::Clutch)],
    );
    assert!(push.drive_n > 0.0 && push.holding_n == 0.0);
    assert_stalled(&state);
}

/// Break one relationship at a time. Construct the turning states directly, without calling step.
#[test]
fn invalid_turns_and_countdowns_are_refused() {
    const SEED: u64 = 0x5eed_2205_0002;
    let mut dice = Dice(SEED);
    for case in 0..96 {
        let mut table = manual();
        let wait = 2 + (dice.roll() % 3599) as u16;
        let n = 2 + (dice.roll() % 3599) as u16;
        let l = 2 * n;
        timed(&mut table, n, l, wait);
        let mut valid = Drivetrain {
            engine: turning(1, true),
            engine_speed: 250.0 * RPM,
            preheat: wait,
            starter_held: true,
            clutch_open: true,
            ..in_gear(FIRST, 0.0)
        };
        let refuse = |bad: Drivetrain, reason: &str| {
            let error = bad.check(&table);
            assert!(
                matches!(error, Err(ref e) if e.contains(reason)),
                "seed {SEED:#x}, case {case}, wanted {reason}, got {error:?}; {bad:?}, {table:?}"
            );
        };
        assert_eq!(valid.check(&table), Ok(()), "seed {SEED:#x}, case {case}");
        refuse(
            Drivetrain {
                preheat: wait + 1,
                ..valid.clone()
            },
            "preheat",
        );
        refuse(
            Drivetrain {
                engine: turning(2, true),
                ..valid.clone()
            },
            "preheat",
        );
        refuse(
            Drivetrain {
                preheat: 0,
                ..valid.clone()
            },
            "preheat",
        );
        refuse(
            Drivetrain {
                engine: turning(1, false),
                ..valid.clone()
            },
            "preheat",
        );
        refuse(
            Drivetrain {
                starter_held: false,
                ..valid.clone()
            },
            "starter held",
        );
        refuse(
            Drivetrain {
                clutch_open: false,
                ..valid.clone()
            },
            "Clutch",
        );
        refuse(
            Drivetrain {
                held: true,
                ..valid.clone()
            },
            "clutch",
        );
        refuse(
            Drivetrain {
                ignition: false,
                ..valid.clone()
            },
            "preheat",
        );
        refuse(
            Drivetrain {
                engine_speed: valid.engine_speed.next_up(),
                ..valid.clone()
            },
            "starter turns",
        );
        for (lit, duration) in [(true, l), (false, n)] {
            valid.preheat = 0;
            for k in [0, duration, duration + 1, u16::MAX] {
                refuse(
                    Drivetrain {
                        engine: turning(k, lit),
                        ..valid.clone()
                    },
                    "starter has turned",
                );
            }
        }
        let running = in_gear(FIRST, 70.0);
        refuse(
            Drivetrain {
                preheat: 1,
                ..running.clone()
            },
            "preheat",
        );
        refuse(
            Drivetrain {
                clutch_open: true,
                held: true,
                ..running.clone()
            },
            "clutch",
        );
        refuse(
            Drivetrain {
                clutch_open: true,
                gearbox: GearboxState::Lever {
                    taken: Gear::Neutral,
                    asked: FIRST,
                },
                ..running
            },
            "asked",
        );
    }
    let table = read(AUTOMATIC).unwrap();
    let mut bad = Drivetrain {
        ignition: true,
        starter_held: true,
        engine: turning(2, true),
        ..off(&table)
    };
    assert!(bad.check(&table).unwrap_err().contains("preheat"));
    bad.engine = turning(2, false);
    bad.clutch_open = true;
    assert!(bad.check(&table).unwrap_err().contains("clutch"));
}

const SEED: u64 = 0x5eed_2205_0001;
const TIMINGS: [(u16, u16, u16); 12] = [
    (1, 1, 0),
    (1, 3, 7),
    (2, 3, 1),
    (3, 3, 0),
    (3, 9, 6),
    (3, 6, 12),
    (3, 6, 5),
    (3, 6, 6),
    (3, 6, 7),
    (48, 48, 0),
    (60, 180, 180),
    (3600, 36000, 3600),
];
const SELECTORS: [Selector; 4] = [
    Selector::Park,
    Selector::Neutral,
    Selector::Reverse,
    Selector::Drive,
];

/// Include both steep and flat segments. Raw rpm points must be distinct even where their angular speeds coincide.
fn varied_table(base: &DrivetrainParams, case: usize, dice: &mut Dice) -> DrivetrainParams {
    let mut table = base.clone();
    if !table.has_engine() {
        table.max_force_n = dice.one_of(&[f32::from_bits(1), 5000.0, f32::MAX]);
        table.max_power_kw = dice.one_of(&[f32::from_bits(1), 85.0, f32::MAX]);
        return table;
    }
    for corner in CORNERS {
        if dice.one_in(3) {
            dice.one_of(&corner)(&mut table);
        }
    }
    let count = case % 8 + 1;
    gearbox(&mut table)
        .ratios
        .resize(count, dice.between(0.01, 99.0));
    let engine = engine(&mut table);
    let at = match case % 3 {
        0 => 0.0,
        1 => 800.02515_f32,
        _ => f32::from_bits(MAX_RPM.to_bits() - 31),
    };
    let points = |high: bool| {
        (0..32_u32)
            .map(|i| {
                let rpm = f32::from_bits(at.to_bits() + i);
                [
                    rpm,
                    if i.is_multiple_of(2) == high {
                        100_000.0
                    } else {
                        0.0
                    },
                ]
            })
            .collect()
    };
    engine.full_torque_nm = points(true);
    engine.holding_torque_nm = points(false);
    table
}

/// Independent construction by the admission rows. Never call check or step to choose a predecessor.
fn predecessor(
    table: &DrivetrainParams,
    at_start: EngineAtStart,
    (n, l, w): (u16, u16, u16),
    case: usize,
    dice: &mut Dice,
) -> (Drivetrain, u64) {
    let off_start = at_start == EngineAtStart::Off;
    let starter = table.starter.as_ref().unwrap();
    let stall = table.engine.as_ref().map_or(0.0, |e| e.stall_rpm * RPM);
    let mut state = Drivetrain {
        ignition: !off_start,
        engine: if off_start {
            EngineState::Stopped
        } else {
            EngineState::Running
        },
        engine_speed: if off_start {
            0.0
        } else {
            table.engine.as_ref().map_or(0.0, |e| e.idle_rpm * RPM)
        },
        gearbox: if table.has_engine() {
            GearboxState::Lever {
                taken: Gear::Neutral,
                asked: Gear::Neutral,
            }
        } else {
            GearboxState::Selector(Selector::Park)
        },
        held: false,
        clutch_open: false,
        preheat: 0,
        starter_held: false,
    };
    let kind = (case / 8) % 12;
    if kind == 0 {
        return (state, 0);
    }
    let reload = if off_start { 1 } else { 2 };
    let fire = u64::from(l.min(w + n));
    let dark = if !table.has_engine() {
        reload + u64::from(w)
    } else if off_start {
        (1 + u64::from(w)).min(fire + 1)
    } else {
        1
    };
    state.ignition = kind != 1;
    state.starter_held = dice.one_in(2);
    state.engine = EngineState::Stopped;
    state.engine_speed = 0.0;
    let turning = (5..=8).contains(&kind);
    let ordinary = (kind < 7 || w == 0) && n > 1;
    let mut age = match kind {
        1 => 1,
        2 if w > 0 => {
            state.preheat = 1 + (dice.roll() % u64::from(w)) as u16;
            reload + u64::from(w - state.preheat)
        }
        3 | 4 | 9 | 10 => {
            state.engine = EngineState::Running;
            state.engine_speed = stall;
            if kind == 3 && off_start {
                state.starter_held = true;
                fire
            } else {
                if table.has_engine() {
                    let interior = dice.between(stall, CEILING);
                    state.engine_speed =
                        dice.one_of(&[stall, 70.0_f32.max(stall), CEILING, interior]);
                }
                if off_start { fire + 1 } else { 2 }
            }
        }
        _ if turning && (ordinary || w > 0) => {
            state.starter_held = true;
            let duration = if ordinary { n } else { l };
            let inside = 1 + (dice.roll() % u64::from(duration - 1)) as u16;
            let k = dice.one_of(&[1, duration - 1, inside]);
            state.engine = EngineState::Turning {
                turned: k,
                wait_lit: !ordinary,
            };
            state.engine_speed = starter.speed_rpm.unwrap_or(0.0) * RPM;
            if ordinary {
                dark + u64::from(k) - 1
            } else if k == 1 || (k <= w && dice.one_in(2)) {
                state.preheat = 1 + (dice.roll() % u64::from(w - k + 1)) as u16;
                reload + u64::from(w - state.preheat)
            } else {
                reload + u64::from(w.max(k - 1))
            }
        }
        _ => dark,
    };
    if case.is_multiple_of(11) {
        age = 1_000_000_000;
    }
    let lock_needed = matches!(state.engine, EngineState::Turning { .. })
        || (off_start && age == fire && state.engine == EngineState::Running);
    let unlocked = if let Some(gears) = &table.gearbox {
        let highest = Gear::Forward(gears.ratios.len() as u8);
        let asked = dice.one_of(&[Gear::Neutral, Gear::Reverse, FIRST, highest]);
        state.clutch_open = dice.one_in(2) || (lock_needed && starter.lock == StarterLock::Clutch);
        let pending = if age == 1 {
            !off_start
                && state.ignition
                && !state.clutch_open
                && table.engine.as_ref().unwrap().idle_rpm * RPM > gears.window_rpm * RPM
        } else {
            (!state.clutch_open || asked == Gear::Reverse) && dice.one_in(2)
        };
        let (taken, asked) = if lock_needed && starter.lock == StarterLock::Neutral && !pending {
            (Gear::Neutral, Gear::Neutral)
        } else if pending {
            (Gear::Neutral, asked)
        } else {
            (asked, asked)
        };
        state.gearbox = GearboxState::Lever { taken, asked };
        state.held = state.engine == EngineState::Running
            && !lock_needed
            && !state.clutch_open
            && taken != Gear::Neutral
            && dice.one_in(2);
        if starter.lock == StarterLock::Clutch {
            state.clutch_open
        } else {
            taken == Gear::Neutral
        }
    } else {
        let selector = if lock_needed {
            dice.one_of(&SELECTORS[..2])
        } else {
            dice.one_of(&SELECTORS)
        };
        state.gearbox = GearboxState::Selector(selector);
        SELECTORS[..2].contains(&selector)
    };
    if unlocked && state.ignition && state.engine == EngineState::Stopped {
        state.starter_held = false;
    }
    (state, age)
}

fn varied_input(dice: &mut Dice) -> Input {
    let mut presses = dice.one_of(&[
        Presses::PARK,
        Presses::REVERSE,
        Presses::DRIVE,
        Presses::NEUTRAL,
        Presses::GEAR_UP,
        Presses::GEAR_DOWN,
        Presses(u32::MAX),
        Presses::NONE,
    ]);
    if dice.one_in(4) {
        presses = presses.with(Presses::IGNITION);
    }
    Input {
        throttle: dice.one_of(&[0, 1, 9377, PEDAL_FULL]),
        brake: dice.one_of(&[0, 6553, 6554, PEDAL_FULL]),
        clutch: dice.one_of(&[0, 1, 22_937, 22_938, 32_767, 42_597, 42_598, PEDAL_FULL]),
        lever: if dice.one_in(2) {
            dice.one_of(&SLOTS)
        } else {
            dice.one_of(&[Lever::None, Lever::Neutral, Lever::Reverse])
        },
        starter: dice.one_in(2),
        presses,
        ..Input::default()
    }
}

fn admitted(
    state: &Drivetrain,
    table: &DrivetrainParams,
    at_start: EngineAtStart,
    age: u64,
) -> Result<(), String> {
    state.check(table)?;
    state.check_steps(table, at_start, age)
}

#[test]
fn every_admitted_drivetrain_steps_to_an_admitted_drivetrain() {
    println!("drivetrain seed {SEED:#x}");
    let mut dice = Dice(SEED);
    for lock in [
        StarterLock::ParkOrNeutral,
        StarterLock::Neutral,
        StarterLock::Clutch,
    ] {
        let mut base = if lock == StarterLock::ParkOrNeutral {
            read(AUTOMATIC).unwrap()
        } else {
            manual()
        };
        base.starter.as_mut().unwrap().lock = lock;
        for timing in TIMINGS {
            timed(&mut base, timing.0, timing.1, timing.2);
            for at_start in [EngineAtStart::Off, EngineAtStart::Running] {
                for case in 0..192 {
                    let table = varied_table(&base, case, &mut dice);
                    assert_eq!(
                        table.check(),
                        Ok(()),
                        "seed {SEED:#x}, case {case}, {table:?}"
                    );
                    let (mut state, mut age) =
                        predecessor(&table, at_start, timing, case, &mut dice);
                    for _ in 0..4 {
                        let input = varied_input(&mut dice);
                        let radius = dice.one_of(&[RADIUS, MIN_RADIUS_M, f32::MAX]);
                        let fit = table.gearbox.as_ref().map_or(0.0, |g| {
                            (state.engine_speed + g.window_rpm * RPM) * radius.min(RADIUS)
                                / (g.ratios[0] * g.final_drive)
                        });
                        let speed = if age == 0 {
                            0.0
                        } else {
                            dice.one_of(&[
                                0.0,
                                0.3,
                                -0.3,
                                0.3_f32.next_down(),
                                (-0.3_f32).next_up(),
                                0.3_f32.next_up(),
                                (-0.3_f32).next_down(),
                                f32::MAX,
                                f32::MIN,
                                MAX_SPEED,
                                -MAX_SPEED,
                                fit.next_down(),
                                fit,
                                fit.next_up(),
                            ])
                        };
                        let before = state.clone();
                        let trace = || {
                            format!(
                                "seed {SEED:#x}, case {case}, {table:?}, {at_start:?}, age {age}, {before:?}, {input:?}, {speed} m/s, radius {radius}"
                            )
                        };
                        assert_eq!(
                            admitted(&state, &table, at_start, age),
                            Ok(()),
                            "{}",
                            trace()
                        );
                        let bytes = postcard::to_stdvec(&state).unwrap();
                        let decoded: Drivetrain = postcard::from_bytes(&bytes).unwrap();
                        assert_eq!(decoded, state, "{}", trace());
                        let mut events = Vec::new();
                        let push = state.step(&table, radius, &input, speed, &mut events);
                        assert_eq!(
                            admitted(&state, &table, at_start, age + 1),
                            Ok(()),
                            "{}",
                            trace()
                        );
                        let view = state.view();
                        let forces = [push.drive_n, push.holding_n];
                        assert!(
                            forces.iter().all(|n| n.is_finite() && *n >= 0.0)
                                && forces.contains(&0.0),
                            "{} {push:?}",
                            trace()
                        );
                        assert_eq!(
                            push.park_lock,
                            state.selector() == Selector::Park,
                            "{}",
                            trace()
                        );
                        assert_eq!(view.direction, push.direction, "{}", trace());
                        assert!(
                            view.engine_speed.is_finite()
                                && [-1.0, 0.0, 1.0].contains(&view.direction),
                            "{}",
                            trace()
                        );
                        if view.direction == 0.0 {
                            assert_eq!(forces, [0.0; 2], "{}", trace());
                        }
                        if before.engine != EngineState::Running || !view.ignition {
                            assert_eq!(push.drive_n, 0.0, "{}", trace());
                        }
                        let lit = state.ignition && state.engine != EngineState::Running;
                        assert_eq!(
                            view.lamps,
                            EngineLamps {
                                battery: lit,
                                oil: lit,
                                engine: lit,
                                wait: state.preheat > 0
                            },
                            "{}",
                            trace()
                        );
                        assert_eq!(state.starter_held, input.starter, "{}", trace());
                        let mut ending = false;
                        for event in events {
                            assert!(!ending, "{}", trace());
                            match event {
                                Moved(_) | Refused(_) => {
                                    assert!(!table.has_engine(), "{}", trace())
                                }
                                EngineStarted | StarterRefused(_) => {
                                    ending = true;
                                    assert!(input.starter, "{}", trace());
                                    assert!(event != EngineStarted || view.running, "{}", trace());
                                }
                            }
                        }
                        age += 1;
                    }
                }
            }
        }
    }
}

/// Walk actual automatic transitions breadth first. A turn's first appearance must agree with the
/// lower age bound, for every selector, countdown and saved edge that the step can produce.
#[test]
fn small_automatic_countdowns_have_the_same_bounds_as_the_steps() {
    for (n, l, w) in [(1, 1, 0), (1, 3, 7), (3, 3, 0), (3, 6, 12), (3, 9, 6)] {
        let mut table = read(AUTOMATIC).unwrap();
        timed(&mut table, n, l, w);
        for at_start in [EngineAtStart::Running, EngineAtStart::Off] {
            let initial = Drivetrain::new(&table, at_start);
            let mut queue = std::collections::VecDeque::from([(initial.clone(), 0)]);
            let mut seen =
                std::collections::BTreeSet::from([postcard::to_stdvec(&initial).unwrap()]);
            while let Some((state, age)) = queue.pop_front() {
                assert_eq!(admitted(&state, &table, at_start, age), Ok(()));
                if matches!(state.engine, EngineState::Turning { .. }) {
                    assert!(
                        admitted(&state, &table, at_start, age - 1).is_err(),
                        "{state:?} reached at {age}"
                    );
                }
                for selector in [
                    Presses::PARK,
                    Presses::NEUTRAL,
                    Presses::REVERSE,
                    Presses::DRIVE,
                ] {
                    for ignition in [Presses::NONE, Presses::IGNITION] {
                        for starter in [false, true] {
                            let input = Input {
                                presses: selector.with(ignition),
                                starter,
                                brake: PEDAL_FULL,
                                ..Input::default()
                            };
                            let mut next = state.clone();
                            next.step(&table, RADIUS, &input, 0.0, &mut Vec::new());
                            assert_eq!(admitted(&next, &table, at_start, age + 1), Ok(()));
                            if seen.insert(postcard::to_stdvec(&next).unwrap()) {
                                queue.push_back((next, age + 1));
                            }
                        }
                    }
                }
            }
            assert!(seen.len() > SELECTORS.len());
        }
    }
}

#[test]
fn each_manual_prefix_keeps_both_slots_and_the_countdowns() {
    for (n, l, w) in TIMINGS {
        for lock in [StarterLock::Neutral, StarterLock::Clutch] {
            let mut table = manual();
            table.starter.as_mut().unwrap().lock = lock;
            timed(&mut table, n, l, w);
            for at_start in [EngineAtStart::Off, EngineAtStart::Running] {
                for delay in [0, w] {
                    let mut state = Drivetrain::new(&table, at_start);
                    let on = if at_start == EngineAtStart::Off { 1 } else { 2 };
                    let fires = on + delay + if delay == 0 { l } else { n } - 1;
                    for age in 1..=fires + 2 {
                        let input = Input {
                            presses: if age <= on {
                                Presses::IGNITION
                            } else {
                                Presses::NONE
                            },
                            lever: if age > fires {
                                Lever::Reverse
                            } else {
                                Lever::Neutral
                            },
                            starter: age >= on + delay,
                            ..hold()
                        };
                        let moving = age > fires;
                        state.step(
                            &table,
                            RADIUS,
                            &input,
                            if moving { 1.0 } else { 0.0 },
                            &mut Vec::new(),
                        );
                        assert_eq!(
                            admitted(&state, &table, at_start, u64::from(age)),
                            Ok(()),
                            "age {age}, {state:?}, {table:?}"
                        );
                        let view = state.view();
                        assert_eq!(view.running, age >= fires);
                        assert_eq!(view.taken, Some(Gear::Neutral));
                        assert_eq!(
                            view.asked,
                            Some(if moving { Gear::Reverse } else { Gear::Neutral })
                        );
                    }
                }
            }
        }
    }
}
