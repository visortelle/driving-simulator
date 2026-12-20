//! Diagnostics of the hitch measurement, added on 2026-12-06 after its first run (55 marks passed, 11 failed) to find
//! what the failed numbers are made of. Nothing here has a pass mark, and no manoeuvre or mark of `hitch_spike.rs` is
//! changed by it: this file only records. It is a child module of `hitch_spike.rs` (added to the copy beside it) and
//! runs after the marks when the environment variable HITCH_DIAG is set.

use super::*;

/// What a diagnostic run changes against the measurement, which ran with both off.
#[derive(Clone, Copy)]
struct Setting {
    /// Each wheel's sideways share is 4 over the wheels of the whole combination, not of its own unit.
    whole: bool,
    /// The library's warm start for joints (the first thing README.md says is tried when a mark fails).
    warm: bool,
}

const AS_RUN: Setting = Setting { whole: false, warm: false };
const SETTINGS: [Setting; 4] = [
    AS_RUN,
    Setting { whole: false, warm: true },
    Setting { whole: true, warm: false },
    Setting { whole: true, warm: true },
];

impl Setting {
    fn name(&self) -> String {
        format!(
            "share by {}, joint {}",
            if self.whole { "combination" } else { "unit" },
            if self.warm { "warm-started" } else { "cold" }
        )
    }
}

fn make(units: Vec<Unit>, hitch: Hitch, setting: Setting) -> Rig {
    let mut rig = Rig::new(units, hitch, true, 900.0);
    rig.physics.integration_parameters.warmstart_joints = setting.warm;
    if setting.whole {
        let wheels: usize = rig.units.iter().map(|unit| 2 * unit.axles.len()).sum();
        let share = (4.0 / wheels as f32).min(1.0);
        for built in &mut rig.built {
            for wheel in built.controller.wheels_mut() {
                wheel.side_friction_stiffness = share;
            }
        }
    }
    rig
}

/// A body's velocity (x to the right, y up, z backwards at the start) and its turning about the same axes.
fn parts(rig: &Rig, index: usize) -> [f32; 6] {
    let body = &rig.physics.bodies[rig.built[index].body];
    let (v, w) = (body.linvel(), body.angvel());
    [v.x, v.y, v.z, w.x, w.y, w.z]
}

fn speed(p: &[f32; 6]) -> f32 {
    (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
}

fn show(index: usize, p: &[f32; 6]) -> String {
    format!(
        "body {index}: speed mm/s x {:+9.3} y {:+9.3} z {:+9.3}; turning mrad/s about x {:+9.3} y {:+9.3} z {:+9.3}",
        p[0] * 1000.0,
        p[1] * 1000.0,
        p[2] * 1000.0,
        p[3] * 1000.0,
        p[4] * 1000.0,
        p[5] * 1000.0
    )
}

/// Standing for 10 s, as H1 (or with the brake held, as the end of H2): each body's largest speed after 1, 3 and 5 s,
/// and with `detail` its velocity in parts at ticks 60 and 61 and at the last four.
fn rest(label: &str, units: Vec<Unit>, hitch: Hitch, setting: Setting, brake: f32, detail: bool) {
    let mut rig = make(units, hitch, setting);
    let bodies = rig.built.len();
    let mut peaks = vec![[0.0f32; 3]; bodies];
    let mut shown = Vec::new();
    for tick in 1..=600 {
        rig.step(Drive { brake, ..Drive::default() });
        for index in 0..bodies {
            let p = parts(&rig, index);
            for (slot, from) in [60, 180, 300].into_iter().enumerate() {
                if tick > from {
                    peaks[index][slot] = peaks[index][slot].max(speed(&p));
                }
            }
            if detail && (tick == 60 || tick == 61 || tick > 596) {
                shown.push((tick, index, p));
            }
        }
    }
    println!(
        "  rest, {label} ({}{}):",
        setting.name(),
        if brake > 0.0 { ", brake held" } else { "" }
    );
    for (index, peak) in peaks.iter().enumerate() {
        println!(
            "    body {index}: largest speed after 1 s {:9.3}, after 3 s {:9.3}, after 5 s {:9.3} mm/s",
            peak[0] * 1000.0,
            peak[1] * 1000.0,
            peak[2] * 1000.0
        );
    }
    for (tick, index, p) in shown {
        println!("    tick {tick:>3} {}", show(index, &p));
    }
}

/// H2's straight braking: the largest speed of a body in each second after the towing vehicle slows below 0.3 m/s.
fn stop(label: &str, units: Vec<Unit>, hitch: Hitch, kmh: f32, setting: Setting, detail: bool) {
    let mut rig = make(units, hitch, setting);
    let mut samples = Vec::new();
    accelerate(&mut rig, kmh, &mut samples);
    let drive = Drive { brake: 1.0, ..Drive::default() };
    let mut ticks = 0;
    while rig.forward().abs() >= 0.3 {
        rig.step(drive);
        ticks += 1;
        assert!(ticks < 3_600, "slows below 0.3 m/s within 60 s");
    }
    let bodies = rig.built.len();
    let mut seconds = Vec::new();
    let mut end = Vec::new();
    for second in 0..9 {
        let mut peak = 0.0f32;
        for tick in 0..60 {
            rig.step(drive);
            for index in 0..bodies {
                let p = parts(&rig, index);
                peak = peak.max(speed(&p));
                if detail && second == 8 && tick >= 58 {
                    end.push((index, p));
                }
            }
        }
        seconds.push(format!("{:.2}", peak * 1000.0));
    }
    println!(
        "  stop from {kmh} km/h, {label} ({}): largest speed of a body in each second after slowing below 0.3 m/s, mm/s: {}",
        setting.name(),
        seconds.join(" ")
    );
    for (index, p) in end {
        println!("    at the end {}", show(index, &p));
    }
}

/// H3's circle: where the towing vehicle's turning centre really is, and the hitch angle geometry gives from there.
fn circle(label: &str, units: Vec<Unit>, hitch: Hitch, setting: Setting) {
    let mut rig = make(units, hitch, setting);
    for _ in 0..3_600 {
        let drive = hold(&rig, 10.0, 20.0, false);
        rig.step(drive);
    }
    let s = rig.sample();
    // A unit's turning centre against the middle of its rear axles: metres to the side, and metres ahead.
    let centre_of = |index: usize| {
        let body = &rig.physics.bodies[rig.built[index].body];
        let pose = body.position();
        let forward = pose.rotation * Vector::NEG_Z;
        let right = pose.rotation * Vector::X;
        let rear = *pose * Vector::new(0.0, 0.0, rig.units[index].rear_middle());
        let offset = body.velocity_at_point(rear).cross(Vector::Y) / body.angvel().y;
        (offset.dot(right).abs(), -offset.dot(forward))
    };
    let (side, along) = centre_of(0);
    let ideal = (rig.units[0].wheelbase() / s.steer.tan()).abs();
    println!(
        "  circle, {label} ({}): the towing vehicle turns about a point {side:.3} m to the side of the middle of its rear axles (wheels that do not slip: {ideal:.3} m) and {along:+.3} m ahead of it (wheels that do not slip: 0)",
        setting.name()
    );
    if rig.built.len() < 2 {
        return;
    }
    let ahead = rig.units[0].rear_middle() - rig.units[0].hitch_z;
    let behind = rig.units[1].rear_middle() - rig.units[1].hitch_z;
    let (trailer_side, trailer_along) = centre_of(1);
    let solve = |radius: f32, ahead: f32, behind: f32| {
        let mut angle = (behind / radius).clamp(-1.0, 1.0).asin();
        for _ in 0..50 {
            angle = ((behind - ahead * angle.cos()) / radius).clamp(-1.0, 1.0).asin();
        }
        angle / DEG
    };
    println!(
        "    hitch angle: measured {:.3} deg; geometry from the steering angle {:.3}; from the towing vehicle's real turning centre {:.3}; the same with the trailer turning about the point it really turns about ({trailer_along:+.3} m ahead of the middle of its axles, {trailer_side:.3} m to the side) {:.3}",
        s.hitch_angle.abs() / DEG,
        solve(ideal, ahead, behind),
        solve(side, ahead - along, behind),
        solve(side, ahead - along, behind - trailer_along)
    );
}

/// W1 again, with the sideways speed taken at the ground under the middle of the rear axles as well as at the height
/// of the centre of mass (where W1 took it), and the body's turning, each over the push.
fn push(front: &[f32], rear: &[f32], normalise: bool, speed: f32) {
    let unit = rigid(front, rear);
    let wheels = 2 * unit.axles.len();
    let (behind, down) = (unit.rear_middle(), unit.com_height);
    let mut rig = Rig::new(vec![unit], Hitch::Ball, normalise, 0.0);
    for _ in 0..120 {
        rig.step(Drive::default());
    }
    let body = rig.built[0].body;
    rig.physics.bodies[body].set_linvel(Vector::new(speed, 0.0, 0.0), true);
    let (mut high, mut low) = (Vec::new(), Vec::new());
    for _ in 0..60 {
        rig.step(Drive::default());
        let body = &rig.physics.bodies[body];
        let pose = body.position();
        let right = pose.rotation * Vector::X;
        high.push(body.velocity_at_point(*pose * Vector::new(0.0, 0.0, behind)).dot(right) / speed);
        low.push(body.velocity_at_point(*pose * Vector::new(0.0, -down, behind)).dot(right) / speed);
    }
    let first = |values: &[f32]| {
        values.iter().take(12).map(|v| format!("{v:+.3}")).collect::<Vec<_>>().join(" ")
    };
    let back = |values: &[f32]| values.iter().fold(0.0f32, |worst, v| worst.max(-v));
    let settled = |values: &[f32]| {
        values.iter().rposition(|v| v.abs() >= 0.01).map_or(0, |i| i + 1) as f32 * DT
    };
    println!(
        "  push to {speed} m/s, {wheels} wheels, share {}:",
        if normalise { "4/n" } else { "1" }
    );
    println!(
        "    at the ground:              {} | the other way at most {:.4}; below 1 % for good after {:.3} s",
        first(&low),
        back(&low),
        settled(&low)
    );
    println!(
        "    at the centre of mass's height: {} | the other way at most {:.4}; below 1 % for good after {:.3} s",
        first(&high),
        back(&high),
        settled(&high)
    );
}

/// Standing for 10 s with more of the solver's work a tick (README.md's second thing tried): the world's steps
/// inside a tick (the game sets 1, the library's own default is 4) and the two inner counts (the library's 1 and 1).
fn rest_solver(label: &str, units: Vec<Unit>, hitch: Hitch, steps: usize, inner: usize) {
    let mut rig = make(units, hitch, AS_RUN);
    rig.physics.integration_parameters.num_solver_iterations = steps;
    rig.physics.integration_parameters.num_internal_pgs_iterations = inner;
    rig.physics.integration_parameters.num_internal_stabilization_iterations = inner;
    let bodies = rig.built.len();
    let mut peaks = vec![[0.0f32; 3]; bodies];
    for tick in 1..=600 {
        rig.step(Drive::default());
        for index in 0..bodies {
            let p = parts(&rig, index);
            for (slot, from) in [60, 180, 300].into_iter().enumerate() {
                if tick > from {
                    peaks[index][slot] = peaks[index][slot].max(speed(&p));
                }
            }
        }
    }
    let line: Vec<String> = peaks
        .iter()
        .enumerate()
        .map(|(index, peak)| {
            format!(
                "body {index} after 1 s {:.3}, 3 s {:.3}, 5 s {:.3} mm/s",
                peak[0] * 1000.0,
                peak[1] * 1000.0,
                peak[2] * 1000.0
            )
        })
        .collect();
    println!("  rest, {label}, {steps} steps a tick, inner counts {inner}: {}", line.join("; "));
}

pub(super) fn run() {
    println!("\nDIAGNOSTICS (added after the first run; nothing below has a pass mark)");
    for c in [&HEAVY, &LIGHT] {
        println!("\n{}:", c.id);
        let alone = || vec![(c.units)().remove(0)];
        for (steps, inner) in [(1, 4), (1, 16), (4, 1), (4, 4)] {
            rest_solver("the pair", (c.units)(), c.hitch, steps, inner);
        }
        rest_solver("the towing vehicle alone", alone(), c.hitch, 4, 1);
        rest("the towing vehicle alone", alone(), c.hitch, AS_RUN, 0.0, true);
        for setting in SETTINGS {
            rest("the pair", (c.units)(), c.hitch, setting, 0.0, !setting.whole && !setting.warm);
        }
        rest("the towing vehicle alone", alone(), c.hitch, AS_RUN, 1.0, false);
        rest("the pair", (c.units)(), c.hitch, AS_RUN, 1.0, false);
        stop("the towing vehicle alone", alone(), c.hitch, c.fast, AS_RUN, true);
        for setting in SETTINGS {
            stop("the pair", (c.units)(), c.hitch, c.fast, setting, !setting.whole && !setting.warm);
        }
        circle("the towing vehicle alone", alone(), c.hitch, AS_RUN);
        for setting in SETTINGS {
            circle("the pair", (c.units)(), c.hitch, setting);
        }
    }
    println!("\nbodies on four to twelve wheels, pushed sideways (the speed is given over the push):");
    let layouts: [(&[f32], &[f32]); 5] = [
        (&[-3.2], &[2.0]),
        (&[-3.2], &[1.4, 2.75]),
        (&[-3.6, -1.9], &[1.6, 2.95]),
        (&[-3.6, -1.9], &[1.0, 2.3, 3.6]),
        (&[-3.6, -1.9], &[0.6, 1.9, 3.2, 4.5]),
    ];
    for speed in [0.5, 0.1] {
        for (front, rear) in layouts {
            push(front, rear, false, speed);
            if front.len() + rear.len() > 2 {
                push(front, rear, true, speed);
            }
        }
    }
}
