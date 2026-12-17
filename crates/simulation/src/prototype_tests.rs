use super::*;

fn enter_hall(search: bool) -> Session {
    let mut s = start(search);
    for (x, z) in [
        (0., -3.5),
        (0., -6.5),
        (-4., -6.5),
        (-4., -16.8),
        (0., -17.5),
    ] {
        go(&mut s, x, z);
    }
    interact(&mut s);
    go(&mut s, -3.5, -17.5);
    go(&mut s, -3.5, -22.);
    go(&mut s, 6., -22.);
    go(&mut s, 6., -31.);
    s
}

fn approach() -> Session {
    let mut s = enter_hall(false);
    for (x, z) in [(-6., -31.), (-6., -45.), (6., -45.), (6., -60.), (0., -62.)] {
        go(&mut s, x, z);
        assert!(
            s.hall
                .iter()
                .all(|enemy| enemy.behaviour == Behaviour::Patrol)
        );
    }
    assert_eq!(s.stage, Stage::Pumping);
    go(&mut s, 0., -71.9);
    assert_eq!(s.stage, Stage::Approach);
    assert_eq!(Session::load(&s.save().unwrap()), Some(s.clone()));
    s
}

fn cross(s: &mut Session, risk: bool) {
    go(s, 0., -73.);
    assert_eq!(s.stage, Stage::Crossing);
    go(s, -2.5, -80.);
    if risk {
        for _ in s.nef.elapsed..12 * HZ {
            s.advance(&[]);
        }
        assert!(!s.nef.can_aim(s.stage, s.position(LOCAL)));
        go(s, 2., -81.);
        for _ in 0..4 {
            assert!(shoot_membrane(s));
            for _ in 0..SHOT_TICKS {
                s.advance(&[]);
            }
        }
        assert!(!s.nef.open(s.stage));
        go(s, -2.5, -81.);
    }
    for z in [-95., -110., -116.] {
        go(s, -2.5, z);
    }
    let mut calm = 0;
    for _ in s.nef.elapsed..nef::END {
        calm += u32::from(s.advance(&[]).contains(&Event::Calm));
    }
    assert_eq!(calm, 1);
    assert_eq!(s.stage, Stage::Cleared);
    assert!(s.nef.warning(s.stage).is_none());
    assert_eq!(s.nef.intensity(s.stage), 0.);
    assert_eq!(
        s.nef.wound(nef::Encounter::Bridge),
        Some(if risk { 40 } else { 0 })
    );
    go(s, 0., -121.);
    assert_eq!(s.stage, Stage::Cabin);
    assert_eq!(stocks(s), (100, if risk { 0 } else { 4 }, 2, 1));
}

#[test]
fn escape_and_exposed_window_change_the_fight_and_survive_reload() {
    for risk in [false, true] {
        let mut s = approach();
        cross(&mut s, risk);
        let checkpoint = s.save().unwrap();
        // Walk right back through the trigger and up against the missing span.
        for z in [-106., -91., -76., -70.] {
            go(&mut s, 0., z);
        }
        for _ in 0..HZ {
            step(
                &mut s,
                Input {
                    direction: Vec2::Y,
                    ..Input::default()
                },
            );
        }
        assert!(s.position(LOCAL).y < -69.);
        assert_eq!(s.stage, Stage::Cabin);
        s = Session::load(&checkpoint).unwrap();
        go(&mut s, 0., -128.);
        interact(&mut s);
        assert_eq!(s.stage, Stage::Final);
        assert_eq!(s.nef.hp, if risk { 960 } else { 1000 });
        for _ in 0..40 * HZ {
            s.advance(&[]);
        }
        assert_eq!(s.player(LOCAL).hp, 0);
        let restored = Session::load(&checkpoint).unwrap();
        assert_eq!(restored.nef.hp, 0);
        assert_eq!(restored.player(LOCAL).hp, 100);
        assert_eq!(restored.stage, Stage::Cabin);
    }
}

#[test]
fn warnings_precede_impacts_and_mid_bridge_death_restores_intact_span() {
    let mut s = approach();
    let save = s.save().unwrap();
    go(&mut s, 0., -73.);
    let mut warned = None;
    for _ in 0..nef::END {
        for event in s.advance(&[]) {
            match event {
                Event::Warning(d) => warned = Some((d, s.tick)),
                Event::Impact(d) => {
                    assert_eq!(warned.take(), Some((d, s.tick - u64::from(3 * HZ))))
                }
                _ => {}
            }
        }
    }
    assert_eq!(s.player(LOCAL).hp, 0);
    let restored = Session::load(&save).unwrap();
    assert!(Kind::Span.present(restored.stage));
    assert_eq!(restored.nef, nef::Nef::default());
}

#[test]
fn no_early_trigger() {
    let mut s = Session::default();
    s.players.get_mut(&LOCAL).unwrap().pos = Vec2::new(0., -73.);
    for stage in [Stage::Offline, Stage::Powered, Stage::Pumping] {
        s.stage = stage;
        s.advance(&[]);
        assert_eq!(s.stage, stage);
    }
}

#[test]
fn resonance_alone_can_win() {
    let mut s = approach();
    cross(&mut s, false);
    let p = s.players.get_mut(&LOCAL).unwrap();
    p.loaded = 0;
    p.reserve = 0;
    p.kits = 0;
    go(&mut s, 0., -128.);
    interact(&mut s);
    let mut side = -4.;
    let start = s.tick;
    while s.stage != Stage::Won {
        assert!(s.tick - start < u64::from(180 * HZ));
        if let Some((danger, _)) = s.nef.warning(s.stage) {
            match danger {
                nef::Danger::Wave => go(&mut s, side, -121.),
                nef::Danger::West => {
                    side = 4.;
                    go(&mut s, side, -126.6);
                }
                nef::Danger::East => {
                    side = -4.;
                    go(&mut s, side, -126.6);
                }
                _ => unreachable!(),
            }
            for _ in 0..3 * HZ {
                if s.nef.warning(s.stage).is_none() {
                    break;
                }
                s.advance(&[]);
            }
            go(&mut s, side, -126.6);
            interact(&mut s);
            assert_eq!(s.interaction(LOCAL), None);
        } else {
            s.advance(&[]);
        }
    }
    println!(
        "Elapsed steps: {} total, {} in the dock",
        s.tick,
        s.tick - start
    );
    assert_eq!(s.stage, Stage::Won);
    for _ in 0..4 * HZ {
        assert!(s.advance(&[]).is_empty());
    }
    assert_eq!(s.nef.intensity(s.stage), 0.);
    assert_eq!(s.nef.hp, 0);
    assert_eq!(stocks(&s), (100, 0, 0, 0));
}

fn shoot_membrane(s: &mut Session) -> bool {
    let origin = chest(s.position(LOCAL)) + Vec3::new(0.2, 0.46, 1.);
    let direction = s.nef.target(s.stage) - origin;
    let fired = step(
        s,
        Input {
            shot: Some(Shot { origin, direction }),
            ..Input::default()
        },
    );
    assert!(fired.iter().any(|e| matches!(e, Event::Fired(LOCAL, _))));
    fired.contains(&Event::Fired(LOCAL, true))
}

#[test]
fn only_valid_hits_count_and_bridge_loot_is_persistent() {
    let mut s = approach();
    go(&mut s, 2., -81.);
    assert!(!shoot_membrane(&mut s)); // Closed.
    go(&mut s, -2., -81.);
    for _ in s.nef.elapsed..12 * HZ {
        s.advance(&[]);
    }
    assert!(!shoot_membrane(&mut s)); // Sheltered.
    go(&mut s, 2., -81.);
    assert!(shoot_membrane(&mut s));
    go(&mut s, -2., -85.);
    go(&mut s, -2., -98.);
    for _ in s.nef.elapsed..20 * HZ {
        s.advance(&[]);
    }
    go(&mut s, 3., -99.);
    interact(&mut s);
    go(&mut s, -2., -99.);
    go(&mut s, -2., -112.);
    for _ in s.nef.elapsed..nef::END {
        s.advance(&[]);
    }
    go(&mut s, 0., -121.);
    assert_eq!(stocks(&s), (100, 1, 4, 1));
    let mut s = Session::load(&s.save().unwrap()).unwrap();
    assert!(s.searched.contains(&Cache::Bridge));
    go(&mut s, 0., -128.);
    interact(&mut s);
    go(&mut s, -3., -126.);
    for _ in s.nef.elapsed..6 * HZ {
        s.advance(&[]);
    }
    assert_eq!(s.nef.initial, 990);
    assert!(shoot_membrane(&mut s));
    assert_eq!(s.nef.hp, 955);
}

#[test]
fn legacy_station_checkpoint_loads_and_invalid_encounters_are_rejected() {
    let s = start(true);
    let current = s.save().unwrap();
    let before_nef = current.split_once(",nef:").unwrap().0;
    let legacy = format!("{}))", before_nef.replacen("(3,", "(1,", 1));
    assert_eq!(Session::load(&legacy), Some(s));
    assert!(Session::load(&current.replace("stage:Powered", "stage:Cabin")).is_none());
    assert!(Session::load(&current.replace("pending:0", "pending:41")).is_none());
}

fn stop_hunter(s: &mut Session, id: Hunter) {
    for _ in 0..5 {
        if s.player(LOCAL).loaded == 0 {
            step(
                s,
                Input {
                    reload: true,
                    ..Input::default()
                },
            );
            for _ in 0..RELOAD_TICKS {
                s.advance(&[]);
            }
        }
        let origin = chest(s.position(LOCAL)) + Vec3::Y * 0.46;
        let direction = chest(s.hunter(id).pos) - origin;
        let events = step(
            s,
            Input {
                shot: Some(Shot { origin, direction }),
                ..Input::default()
            },
        );
        assert!(
            events.contains(&Event::Fired(LOCAL, true)),
            "{:?} from {:?} to {:?}",
            events,
            s.position(LOCAL),
            s.hunter(id).pos
        );
        for _ in 0..SHOT_TICKS {
            s.advance(&[]);
        }
    }
    assert_eq!(s.hunter(id).hp, 0);
}

#[test]
fn fighting_for_both_caches_costs_ten_rounds() {
    let mut s = enter_hall(true);
    assert_eq!(stocks(&s), (100, 4, 5, 1));
    go(&mut s, 6., -36.7);
    stop_hunter(&mut s, Hunter::Turbines);
    go(&mut s, 0., -37.5);
    interact(&mut s);
    assert!(s.searched.contains(&Cache::Turbines));
    assert_eq!(s.interaction(LOCAL), None);
    go(&mut s, -6., -37.5);
    go(&mut s, -6., -50.7);
    stop_hunter(&mut s, Hunter::Intake);
    go(&mut s, 0., -51.5);
    interact(&mut s);
    assert!(s.searched.contains(&Cache::Intake));
    go(&mut s, 6., -51.);
    go(&mut s, 6., -60.);
    go(&mut s, 0., -62.);
    go(&mut s, 0., -67.);
    assert_eq!(s.stage, Stage::Approach);
    assert_eq!(Session::load(&s.save().unwrap()), Some(s.clone()));
    assert_eq!(stocks(&s), (30, 2, 0, 2));
}

#[test]
fn sprinting_draws_the_near_guard_around_cover() {
    let mut s = enter_hall(false);
    go(&mut s, 0., -31.);
    let saved = s.save().unwrap();
    step(
        &mut s,
        Input {
            running: true,
            direction: Vec2::X,
            ..Input::default()
        },
    );
    assert_eq!(s.hall[0].behaviour, Behaviour::Investigate);
    assert_eq!(s.hall[1].behaviour, Behaviour::Patrol);
    for _ in 0..10 * HZ {
        s.advance(&[]);
    }
    assert_eq!(s.player(LOCAL).hp, 0);
    let restored = Session::load(&saved).unwrap();
    assert!(
        restored
            .hall
            .iter()
            .all(|enemy| enemy.behaviour == Behaviour::Patrol)
    );
    assert_eq!(stocks(&restored), (100, 4, 2, 1));
}

#[test]
fn older_hall_checkpoints_have_a_clear_exit() {
    let s = enter_hall(false);
    let saved = s.save().unwrap();
    let before_hall = saved
        .split_once(",hall:")
        .unwrap()
        .0
        .replacen("(3,", "(2,", 1);
    for old in ["Pumping", "Balancing", "Draining", "Approach"] {
        let data = format!("{},circuit:None))", before_hall.replace("Pumping", old));
        let migrated = Session::load(&data).unwrap();
        assert_eq!(migrated.stage, Stage::Pumping);
        assert!(!Kind::BridgeDoor.present(migrated.stage));
        assert_eq!(stocks(&migrated), stocks(&s));
    }
}
