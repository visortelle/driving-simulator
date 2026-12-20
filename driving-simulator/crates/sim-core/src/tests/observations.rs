//! Admission and restoration use the same preset and vehicle. Tamper with the
//! saved configuration before encoding, so every refusal has a valid checksum.
use super::*;
use Look::*;
use VehicleClass::*;

fn van() -> SimConfig {
    let mut setup = sedan();
    setup.vehicle.class = Van;
    setup.vehicle.cab.as_mut().unwrap().mirror.remove(1);
    setup.rules.name = "probe".into();
    setup
}

#[track_caller]
fn refused(setup: SimConfig, source: &str, group: usize, why: &str) {
    let reason = Sim::new(setup.clone(), 1)
        .err()
        .expect("accepted impossible looks");
    for part in [
        setup.rules.id(),
        "driven class van".into(),
        source.into(),
        format!("group {group} {why}"),
    ] {
        assert!(reason.contains(&part), "{reason}");
    }
    let mut edited = Sim::new(sedan(), 2).unwrap();
    edited.state.config = setup;
    let bytes = edited.snapshot();
    let expected = SnapshotError::Corrupt(reason);
    assert_eq!(Sim::from_snapshot(&bytes).err(), Some(expected.clone()));
    let mut running = Sim::new(sedan(), 3).unwrap();
    running.step(Input::default());
    let saved = running.snapshot();
    let mut twin = Sim::from_snapshot(&saved).unwrap();
    assert_eq!(running.restore(&bytes), Err(expected));
    assert_eq!(running.snapshot(), saved);
    running.step(Input::default());
    twin.step(Input::default());
    assert_eq!(running.snapshot(), twin.snapshot());
}

#[test]
fn an_impossible_observation_group_is_refused_at_setup_and_restore() {
    let missing = "has no available look";
    let mut explicit = van();
    explicit.rules.observation.van.as_mut().unwrap().reversing[0] = vec![CentreMirror];
    refused(explicit, "observation.van.reversing", 1, missing);
    let mut unused = van();
    let truck = unused.rules.observation.truck.as_mut().unwrap();
    truck.turning_left = vec![vec![CentreMirror]];
    Sim::new(unused.clone(), 1).unwrap();
    let truck = unused.rules.observation.truck.as_mut().unwrap();
    truck.turning_left.push(vec![]);
    refused(unused, "observation.truck.turning_left", 2, "is empty");
    let mut setup = van();
    setup.rules.observation.van = None;
    refused(setup.clone(), "observation.reversing", 1, missing);
    let mut mixed = setup;
    mixed.rules.observation.reversing[0].push(RightMirror);
    Sim::new(mixed.clone(), 1).unwrap();
    for (groups, index, reason) in [
        (vec![vec![]], 1, "is empty"),
        (vec![vec![LeftShoulder], vec![]], 2, "is empty"),
        (vec![vec![LeftShoulder], vec![Ahead]], 2, missing),
    ] {
        let mut bad = mixed.clone();
        bad.rules.observation.reversing = groups;
        refused(bad, "observation.reversing", index, reason);
    }
    let mut absent = mixed.clone();
    absent.vehicle.cab.as_mut().unwrap().mirror.remove(0);
    refused(absent, "observation.turning_left", 1, missing);
    let mut plain = mixed.clone();
    plain.vehicle.cab = None;
    plain.vehicle.draw.clear();
    plain.vehicle.lamps = None;
    refused(plain, "observation.moving_off", 1, missing);
    mixed.rules.observation.changing_lane_right = vec![vec![CentreMirror]];
    refused(mixed, "observation.changing_lane_right", 1, missing);
}

// Field order is part of the preset contract. Build expectations without using
// the production selector or asking the vehicle whether it has a look.
fn fill(setup: &mut SimConfig, groups: impl Fn(usize, usize) -> Vec<Vec<Look>>) {
    let o = &mut setup.rules.observation;
    for (i, field) in [
        &mut o.moving_off,
        &mut o.reversing,
        &mut o.turning_left,
        &mut o.turning_right,
        &mut o.changing_lane_left,
        &mut o.changing_lane_right,
    ]
    .into_iter()
    .enumerate()
    {
        *field = groups(0, i);
    }
    for (j, table) in [&mut o.van, &mut o.truck, &mut o.tractor_unit]
        .into_iter()
        .enumerate()
    {
        let t = table.as_mut().unwrap();
        for (i, field) in [
            &mut t.moving_off,
            &mut t.reversing,
            &mut t.turning_left,
            &mut t.turning_right,
            &mut t.changing_lane_left,
            &mut t.changing_lane_right,
        ]
        .into_iter()
        .enumerate()
        {
            *field = groups(j + 1, i);
        }
    }
}

#[test]
fn only_an_absent_class_table_falls_back() {
    let mut setup = sedan();
    let expected = |class: usize, field: usize| {
        vec![
            vec![Look::AWAY[class], Look::AWAY[field % 5]],
            vec![Look::AWAY[field / 5]],
        ]
    };
    fill(&mut setup, expected);
    for omitted in 0..=3 {
        let mut config = setup.clone();
        let o = &mut config.rules.observation;
        if omitted != 0 {
            *[&mut o.van, &mut o.truck, &mut o.tractor_unit][omitted - 1] = None;
        }
        for (i, class) in [Car, Van, Truck, TractorUnit].into_iter().enumerate() {
            config.vehicle.class = class;
            let sim = Sim::new(config.clone(), 2222).unwrap();
            let chosen = if omitted == i { 0 } else { i };
            for (j, m) in Manoeuvre::ALL.into_iter().enumerate() {
                assert_eq!(
                    sim.observation_groups(m),
                    expected(chosen, j),
                    "{class:?} {m:?} omitted {omitted}"
                );
            }
        }
    }
}

#[test]
fn class_checks_follow_the_fitted_looks() {
    const SEED: u64 = 2222;
    let mut rng = Rng::new(SEED);
    let sedan = sedan();
    for class in [Car, Van, Truck, TractorUnit] {
        for mask in 0..8 {
            for fallback in [false, true] {
                let mut setup = sedan.clone();
                setup.vehicle.class = class;
                let mirrors = &mut setup.vehicle.cab.as_mut().unwrap().mirror;
                let looks = [LeftMirror, CentreMirror, RightMirror];
                mirrors.retain(|m| {
                    mask & (1 << looks.iter().position(|&look| look == m.look).unwrap()) != 0
                });
                let mut alternatives = vec![
                    Ahead,
                    RightMirror,
                    LeftShoulder,
                    CentreMirror,
                    LeftMirror,
                    RightMirror,
                ];
                for i in 1..alternatives.len() {
                    alternatives.swap(i, rng.below(i as u32 + 1) as usize);
                }
                let allowed = alternatives
                    .iter()
                    .copied()
                    .filter(|look| *look == LeftShoulder || mirrors.iter().any(|m| m.look == *look))
                    .collect::<Vec<_>>();
                let groups = vec![alternatives, vec![RightShoulder, Ahead]];
                fill(&mut setup, |_, _| groups.clone());
                if fallback {
                    let o = &mut setup.rules.observation;
                    o.van = None;
                    o.truck = None;
                    o.tractor_unit = None;
                }
                for reverse in [false, true] {
                    if reverse {
                        setup.vehicle.cab.as_mut().unwrap().mirror.reverse();
                    }
                    let case = format!(
                        "seed {SEED} {class:?} mask {mask} fallback {fallback} reversed {reverse}"
                    );
                    let sim =
                        Sim::new(setup.clone(), SEED).unwrap_or_else(|e| panic!("{case}: {e}"));
                    for m in Manoeuvre::ALL {
                        let got = sim.observation_groups(m);
                        assert_eq!(got.len(), 2, "{case} {m:?}");
                        assert_eq!(got[0], allowed, "{case} {m:?} group 1");
                        assert_eq!(got[1], [RightShoulder], "{case} {m:?} group 2");
                    }
                }
            }
        }
    }
}
