//! The sedan's behaviour against the brief's targets: it stands still without creeping or shaking, reaches
//! 100 km/h in 8 to 12 s, stops from 100 km/h in 35 to 45 m, and takes a corner at city speed without rolling
//! over; plus the controls (steering direction and limit, the selector, handbrake, reset). Each test prints what
//! it measured (`cargo test -- --nocapture`).

mod common;

use common::*;
use sim_core::{Event, Input, Presses, Selector, Sim};

#[test]
fn stands_still_without_creeping_or_shaking() {
    let mut sim = new_sim(1);
    let spawn = sim.vehicle().position;
    hold(&mut sim, Input::default(), 120);
    let settled = sim.vehicle().position;
    let mut drift: f32 = 0.0;
    let mut bounce: f32 = 0.0;
    let mut fastest: f32 = 0.0;
    for _ in 0..600 {
        sim.step(Input::default());
        let view = sim.vehicle();
        drift = drift.max(horizontal_distance(view.position, settled));
        bounce = bounce.max((view.position[1] - settled[1]).abs());
        fastest = fastest.max(view.velocity.iter().map(|v| v.abs()).fold(0.0, f32::max));
        assert!(view.wheels.iter().all(|w| w.in_contact));
    }
    println!(
        "settling moved the car {:.4} m down; then over 10 s: drift {drift:.6} m, bounce {bounce:.6} m, \
         fastest {fastest:.6} m/s",
        spawn[1] - settled[1]
    );
    assert!(
        (spawn[1] - settled[1]).abs() < 0.01,
        "the car is not spawned at its ride height"
    );
    assert!(drift < 0.001, "the car creeps: {drift} m in 10 s");
    assert!(bounce < 0.001, "the car shakes: {bounce} m");
    assert!(fastest < 0.001, "the car moves at {fastest} m/s");
}

#[test]
fn reaches_100_kmh_in_8_to_12_seconds() {
    let mut sim = new_sim(1);
    hold(&mut sim, Input::default(), 60);
    let seconds = accelerate_to(&mut sim, 100.0) as f32 / 60.0;
    let view = sim.vehicle();
    println!(
        "0 to 100 km/h in {seconds:.2} s, {:.1} m off the straight line",
        view.position[0].abs()
    );
    assert!(
        (8.0..=12.0).contains(&seconds),
        "0 to 100 km/h took {seconds} s"
    );
    assert!(view.position[0].abs() < 0.5, "the car pulled to one side");
}

#[test]
fn stops_from_100_kmh_in_35_to_45_metres() {
    let mut sim = new_sim(1);
    hold(&mut sim, Input::default(), 60);
    accelerate_to(&mut sim, 100.0);
    let start = sim.vehicle();
    let full_brake = Input::from_fractions(0.0, 1.0, 0.0, false);
    let mut ticks = 0;
    while sim.vehicle().forward_speed > 0.05 {
        sim.step(full_brake);
        ticks += 1;
        assert!(ticks < 60 * 10, "the car did not stop within 10 s");
    }
    let stop = sim.vehicle();
    let distance = horizontal_distance(start.position, stop.position);
    println!(
        "100 km/h ({:.1}) to 0 in {distance:.1} m and {:.2} s; ends {:.2} m off the line, up·y {:.4}",
        kmh(&start),
        ticks as f32 / 60.0,
        (stop.position[0] - start.position[0]).abs(),
        up(&stop)[1]
    );
    assert!(
        (35.0..=45.0).contains(&distance),
        "stopping distance {distance} m"
    );
    assert!(
        (stop.position[0] - start.position[0]).abs() < 0.5,
        "the car swerved while braking"
    );
    assert_eq!(stop.selector, Selector::Drive);
}

/// Drives at `kmh_target`, then holds `steer` (positive right) with the accelerator at `throttle` for
/// `seconds`. Returns the lowest up·y seen (1 = level) and the heading change in radians (positive right).
fn corner(kmh_target: f32, steer: f32, throttle: f32, seconds: f32) -> (f32, f32) {
    let mut sim = new_sim(1);
    hold(&mut sim, Input::default(), 60);
    accelerate_to(&mut sim, kmh_target);
    let input = Input::from_fractions(throttle, 0.0, steer, false);
    let mut lowest_up: f32 = 1.0;
    let mut heading: f32 = 0.0;
    let mut last = forward(&sim.vehicle());
    for _ in 0..(seconds * 60.0) as u32 {
        sim.step(input);
        let view = sim.vehicle();
        lowest_up = lowest_up.min(up(&view)[1]);
        let now = forward(&view);
        // Signed horizontal angle from `last` to `now`, positive to the right (clockwise seen from above, which
        // is a negative rotation about +y, so the sign of the cross product's y component is flipped).
        let cross = last[0] * now[2] - last[2] * now[0];
        let dot = last[0] * now[0] + last[2] * now[2];
        heading += cross.atan2(dot);
        last = now;
    }
    (lowest_up, heading)
}

#[test]
fn takes_a_corner_at_city_speed_without_rolling_over() {
    for (speed, steer) in [(50.0, 1.0), (50.0, -1.0), (30.0, 1.0), (40.0, 0.6)] {
        let (lowest_up, heading) = corner(speed, steer, 0.3, 4.0);
        println!(
            "{speed} km/h, steer {steer}: lowest up·y {lowest_up:.3}, turned {:.0} degrees",
            heading.to_degrees()
        );
        assert!(
            lowest_up > 0.95,
            "the body rolled too far at {speed} km/h: up·y {lowest_up}"
        );
        assert!(
            heading * steer > 1.5,
            "the car turned only {heading} rad at {speed} km/h, steer {steer}"
        );
    }
}

#[test]
fn steering_turns_the_way_it_is_told_and_tightens_with_speed() {
    let mut sim = new_sim(1);
    hold(&mut sim, Input::from_fractions(0.0, 0.0, 1.0, false), 60);
    let at_rest = sim.vehicle().steering.to_degrees();

    accelerate_to(&mut sim, 20.0);
    hold(&mut sim, Input::from_fractions(0.2, 0.0, 0.5, false), 120);
    let view = sim.vehicle();
    assert!(
        view.position[0] > 1.0 && forward(&view)[0] > 0.3,
        "steering right did not turn right"
    );

    let mut fast = new_sim(1);
    accelerate_to(&mut fast, 100.0);
    hold(&mut fast, Input::from_fractions(0.0, 0.0, 1.0, false), 30);
    let at_100 = fast.vehicle().steering.to_degrees();
    println!("largest road-wheel angle: {at_rest:.1} degrees at rest, {at_100:.1} at 100 km/h");
    assert!((at_rest - 35.0).abs() < 0.01);
    // 35 / (1 + (100 / 40)^2) = 4.83 degrees.
    assert!(
        (at_100 - 4.83).abs() < 0.2,
        "steering limit at 100 km/h is {at_100} degrees"
    );
}

#[test]
fn the_selector_holds_in_p_drives_in_r_and_d_and_refuses_moves_the_car_does_not_allow() {
    let mut sim = Sim::new(sedan(), 1).unwrap();
    let throttle = Input::from_fractions(1.0, 0.0, 0.0, false);
    let press = |sim: &mut Sim, presses: Presses, base: Input| {
        sim.step(Input { presses, ..base });
        sim.events().to_vec()
    };
    // A new car stands in P: the accelerator does not move it, and P is left only with the brake pressed.
    assert_eq!(sim.vehicle().selector, Selector::Park);
    hold(&mut sim, throttle, 60);
    assert!(sim.vehicle().forward_speed.abs() < 0.01);
    assert_eq!(
        press(&mut sim, Presses::REVERSE, Input::default()),
        vec![Event::SelectorRefused(Selector::Reverse)]
    );
    let brake = Input::from_fractions(0.0, 1.0, 0.0, false);
    assert_eq!(
        press(&mut sim, Presses::REVERSE, brake),
        vec![Event::SelectorMoved(Selector::Reverse)]
    );
    // In R the accelerator drives backwards, held at the reverse limit; P, and D, are refused while rolling back.
    let mut slowest: f32 = 0.0;
    for _ in 0..300 {
        sim.step(throttle);
        slowest = slowest.min(sim.vehicle().forward_speed);
    }
    let reverse_kmh = -kmh(&sim.vehicle());
    println!("reverse: {reverse_kmh:.1} km/h after 5 s");
    assert!(
        reverse_kmh > 15.0 && -slowest * 3.6 < 21.0,
        "reverse speed {reverse_kmh} km/h (limit 20)"
    );
    assert_eq!(
        press(&mut sim, Presses::PARK.with(Presses::DRIVE), throttle),
        vec![
            Event::SelectorRefused(Selector::Park),
            Event::SelectorRefused(Selector::Drive)
        ]
    );
    // N anywhere: the car rolls on without drive. Stopped by the brake, D is allowed and drives forwards.
    assert_eq!(
        press(&mut sim, Presses::NEUTRAL, Input::default()),
        vec![Event::SelectorMoved(Selector::Neutral)]
    );
    hold(&mut sim, brake, 120);
    assert_eq!(
        press(&mut sim, Presses::DRIVE, brake),
        vec![Event::SelectorMoved(Selector::Drive)]
    );
    hold(&mut sim, throttle, 120);
    assert!(sim.vehicle().forward_speed > 3.0);
    assert_eq!(
        press(&mut sim, Presses::REVERSE, throttle),
        vec![Event::SelectorRefused(Selector::Reverse)]
    );
}

#[test]
fn the_handbrake_slows_the_car_and_reset_puts_it_back() {
    let mut sim = new_sim(1);
    accelerate_to(&mut sim, 40.0);
    let before = sim.vehicle().forward_speed;
    hold(&mut sim, Input::from_fractions(0.0, 0.0, 0.0, true), 60);
    let after = sim.vehicle().forward_speed;
    println!(
        "handbrake: {:.1} to {:.1} km/h in 1 s",
        before * 3.6,
        after * 3.6
    );
    assert!(before - after > 1.5, "the handbrake barely slowed the car");

    sim.step(Input {
        reset: true,
        ..Input::default()
    });
    assert_eq!(sim.events(), &[Event::Reset]);
    let view = sim.vehicle();
    assert!(horizontal_distance(view.position, [0.0, 0.0, 0.0]) < 0.01);
    assert!(view.forward_speed.abs() < 0.05);
    assert_eq!(view.selector, Selector::Park);
}
