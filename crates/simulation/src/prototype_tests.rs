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
    assert_eq!(s.stage, Stage::Market);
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
        assert_eq!(s.stage, Stage::Market);
        s = Session::load(&checkpoint).unwrap();
        district(&mut s);
        let checkpoint = s.save().unwrap();
        close_doors(&mut s);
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
    district(&mut s);
    let p = s.players.get_mut(&LOCAL).unwrap();
    p.loaded = 0;
    p.reserve = 0;
    p.kits = 0;
    close_doors(&mut s);
    let mut side = -25.;
    let start = s.tick;
    while s.stage != Stage::Won {
        assert!(s.tick - start < u64::from(360 * HZ));
        if let Some((danger, _)) = s.nef.warning(s.stage) {
            match danger {
                nef::Danger::Wave => go(&mut s, side, -65.),
                nef::Danger::West => {
                    side = -17.;
                    go(&mut s, side, -71.6);
                }
                nef::Danger::East => {
                    side = -25.;
                    go(&mut s, side, -71.6);
                }
                _ => unreachable!(),
            }
            for _ in 0..3 * HZ {
                if s.nef.warning(s.stage).is_none() {
                    break;
                }
                s.advance(&[]);
            }
            go(&mut s, side, -71.6);
            for _ in 0..s.nef.cooldown {
                s.advance(&[]);
            }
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
    district(&mut s);
    close_doors(&mut s);
    wait_for(&mut s, 2);
    go(&mut s, -24., -71.);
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
    let legacy = format!("{}))", before_nef.replacen("(4,", "(1,", 1));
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
        .replacen("(4,", "(2,", 1);
    for old in ["Pumping", "Balancing", "Draining", "Approach"] {
        let data = format!("{},circuit:None))", before_hall.replace("Pumping", old));
        let migrated = Session::load(&data).unwrap();
        assert_eq!(migrated.stage, Stage::Pumping);
        assert!(!Kind::BridgeDoor.present(migrated.stage));
        assert_eq!(stocks(&migrated), stocks(&s));
    }
}
fn route(s: &mut Session, points: &[(f32, f32)]) {
    for &(x, z) in points {
        go(s, x, z);
    }
}

const MARKET_PATH: &[(f32, f32)] = &[
    (-6., -126.),
    (-6., -140.),
    (-6., -155.),
    (-6., -170.),
    (-6., -183.),
    (0., -183.),
    (9., -183.),
    (9., -193.),
    (0., -193.),
    (-9., -193.),
    (-9., -208.),
    (0., -208.),
    (9., -208.),
    (9., -223.),
    (0., -228.),
    (0., -234.),
];

fn market(s: &mut Session) {
    assert_eq!(s.stage, Stage::Market);
    assert!(Kind::Grille.present(s.stage));
    route(s, MARKET_PATH);
    interact(s);
    assert_eq!(s.stage, Stage::Unlocked);
    assert!(!Kind::Grille.present(s.stage));
    assert_eq!(s.interaction(LOCAL), None);
    for &(x, z) in MARKET_PATH.iter().rev().take_while(|(_, z)| *z < -178.) {
        go(s, x, z);
    }
    assert!(s.market.iter().all(|p| p.behaviour == Behaviour::Patrol));
    go(s, -6., -176.5);
    assert_eq!(s.stage, Stage::CanalReady);
    assert!(Kind::Shutter.present(s.stage));
}

fn wait_for(s: &mut Session, seconds: u32) {
    for _ in s.nef.elapsed..seconds * HZ {
        s.advance(&[]);
    }
}

fn volley(s: &mut Session) {
    if s.player(LOCAL).loaded < 4 {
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
    for _ in 0..4 {
        assert!(shoot_membrane(s));
        for _ in 0..SHOT_TICKS {
            s.advance(&[]);
        }
    }
    assert!(!s.nef.open(s.stage));
}

fn canal(s: &mut Session, risk: bool) {
    go(s, -6., -173.);
    assert_eq!(s.stage, Stage::Flood);
    go(s, -6., -159.);
    if risk {
        wait_for(s, 10);
        go(s, 5., -155.);
        volley(s);
        // Recover cover before the second wave.
        for _ in 0..3 * HZ {
            if s.position(LOCAL).x < -5. {
                break;
            }
            step(
                s,
                Input {
                    direction: Vec2::NEG_X,
                    running: true,
                    ..Input::default()
                },
            );
        }
    }
    route(
        s,
        &[
            (-6., -145.),
            (-6., -131.),
            (-6., -125.),
            (5., -125.),
            (16., -125.),
        ],
    );
    if risk {
        wait_for(s, 42);
    }
    // Stay on the east side during the first strike, then cross to the west.
    go(s, 16., -111.);
    wait_for(s, 34);
    route(s, &[(16., -96.), (12., -90.), (12., -76.)]);
    wait_for(s, 48);
    assert_eq!(s.stage, Stage::Return);
    assert_eq!(
        s.nef.wound(nef::Encounter::Canal),
        Some(if risk { 40 } else { 0 })
    );
    assert_eq!(s.nef.warning(s.stage), None);
    assert_eq!(s.nef.intensity(s.stage), 0.);
    route(s, &[(12., -67.), (16., -64.), (16., -58.)]);
    if risk {
        interact(s);
    }
    route(
        s,
        &[
            (16., -44.),
            (16., -29.),
            (16., -14.),
            (16., -3.5),
            (3., -3.5),
        ],
    );
    assert_eq!(s.stage, Stage::Station);
    assert_eq!(s.player(LOCAL).hp, 100);
}

fn lock(s: &mut Session) {
    route(s, &[(0., -3.5), (0., 3.), (-13., 3.), (-15., 0.7)]);
    assert_eq!(s.stage, Stage::Station);
    interact(s);
    assert_eq!(s.stage, Stage::Quay);
    assert_eq!(s.interaction(LOCAL), None);
}

fn dock(s: &mut Session, risk: bool) {
    lock(s);
    route(s, &[(-21., 1.), (-21., -14.), (-21., -29.), (-21., -41.)]);
    if risk {
        go(s, -27., -41.);
        wait_for(s, 20);
        volley(s);
        go(s, -27., -48.);
        interact(s);
    }
    go(s, -21., -56.);
    wait_for(s, 48);
    assert_eq!(s.stage, Stage::DockClear);
    assert_eq!(
        s.nef.wound(nef::Encounter::Dock),
        Some(if risk { 40 } else { 0 })
    );
    assert_eq!(s.nef.warning(s.stage), None);
    assert_eq!(s.nef.intensity(s.stage), 0.);
    go(s, -21., -62.);
    assert_eq!(s.stage, Stage::Cabin);
    assert_eq!(s.player(LOCAL).hp, 100);
}

fn district(s: &mut Session) {
    market(s);
    canal(s, false);
    dock(s, false);
}

fn close_doors(s: &mut Session) {
    go(s, -21., -74.);
    interact(s);
    assert_eq!(s.stage, Stage::Final);
    assert!(Kind::CabinDoor.present(s.stage));
}

#[test]
fn full_route_can_earn_all_three_scars() {
    let mut s = enter_hall(true);
    route(
        &mut s,
        &[
            (-6., -31.),
            (-6., -45.),
            (6., -45.),
            (6., -60.),
            (0., -62.),
            (0., -73.),
            (-2., -81.),
        ],
    );
    wait_for(&mut s, 12);
    go(&mut s, 2., -81.);
    volley(&mut s);
    route(&mut s, &[(-2., -81.), (-2., -96.)]);
    wait_for(&mut s, 20);
    go(&mut s, 3., -99.);
    interact(&mut s);
    route(&mut s, &[(-2., -99.), (-2., -114.)]);
    wait_for(&mut s, 48);
    go(&mut s, 0., -121.);
    assert_eq!(stocks(&s), (100, 0, 7, 1));
    market(&mut s);
    canal(&mut s, true);
    assert_eq!(stocks(&s), (100, 0, 5, 1));
    dock(&mut s, true);
    assert_eq!(stocks(&s), (100, 0, 3, 1));
    let mut s = Session::load(&s.save().unwrap()).unwrap();
    close_doors(&mut s);
    assert_eq!(s.nef.hp, 880);
}

#[test]
fn legacy_test_cabin_resumes_at_market_and_cannot_skip_the_district() {
    let mut s = approach();
    cross(&mut s, true);
    let save = s.save().unwrap().replace("stage:Market", "stage:Cabin");
    assert!(Session::load(&save).is_none());
    let migrated = Session::load(&save.replacen("(4,", "(3,", 1)).unwrap();
    assert_eq!(migrated.stage, Stage::Market);
    assert_eq!(migrated.nef.wound(nef::Encounter::Bridge), Some(40));
    assert_eq!(stocks(&migrated), stocks(&s));
}

#[test]
fn flood_and_quay_deaths_restore_progress_scenery_and_inventory() {
    let mut s = approach();
    cross(&mut s, true);
    market(&mut s);
    for at_lock in [false, true] {
        let saved = s.save().unwrap();
        let mut attempt = Session::load(&saved).unwrap();
        if at_lock {
            lock(&mut attempt);
        } else {
            go(&mut attempt, 0., -173.);
        }
        let mut warned = None;
        for _ in 0..nef::END {
            for e in attempt.advance(&[]) {
                match e {
                    Event::Warning(d) => warned = Some((d, attempt.tick)),
                    Event::Impact(d) => {
                        assert_eq!(warned.take(), Some((d, attempt.tick - u64::from(3 * HZ))))
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(attempt.player(LOCAL).hp, 0);
        assert_eq!(attempt.nef.shelter_fallen(attempt.stage, 2), at_lock);
        assert_eq!(Session::load(&saved), Some(s.clone()));
        assert!(!s.nef.shelter_fallen(s.stage, 0));
        if !at_lock {
            canal(&mut s, false);
        }
    }
    dock(&mut s, false);
    // Revisit the lock and the canal trigger after all three encounters.
    route(
        &mut s,
        &[
            (-21., -48.),
            (-21., -33.),
            (-21., -18.),
            (-21., -3.),
            (-21., 1.),
            (-15., 1.),
        ],
    );
    assert_eq!(s.interaction(LOCAL), None);
    route(
        &mut s,
        &[
            (-15., 3.),
            (0., 3.),
            (0., -3.5),
            (16., -3.5),
            (16., -18.),
            (16., -32.),
            (16., -48.),
            (16., -64.),
            (12., -68.),
            (12., -83.),
            (12., -91.),
            (16., -95.),
            (16., -110.),
            (16., -125.),
            (0., -125.),
            (0., -140.),
            (0., -155.),
            (0., -171.),
            (0., -176.),
        ],
    );
    assert_eq!(s.stage, Stage::Cabin);
    assert_eq!(s.nef.wound(nef::Encounter::Canal), Some(0));
    assert_eq!(s.nef.wound(nef::Encounter::Bridge), Some(40));
}

#[test]
fn market_loot_and_fallen_patrol_survive_a_reload() {
    let mut s = approach();
    cross(&mut s, false);
    route(&mut s, &MARKET_PATH[..8]);
    go(&mut s, 9., -200.);
    stop_hunter(&mut s, Hunter::Fishery);
    go(&mut s, 2., -200.);
    interact(&mut s);
    assert_eq!(s.interaction(LOCAL), None);
    let saved = Session::load(&s.save().unwrap()).unwrap();
    assert_eq!(saved.hunter(Hunter::Fishery).hp, 0);
    assert!(saved.searched.contains(&Cache::Fishery));
    assert_eq!(saved.player(LOCAL).loaded + saved.player(LOCAL).reserve, 4);
    assert_eq!(saved, s);
}

#[test]
fn panel_order_and_missing_contributions_block_shortcuts() {
    let mut s = approach();
    cross(&mut s, false);
    for pos in [
        Vec2::new(-21., -74.),
        Vec2::new(-15., 0.7),
        Vec2::new(-6., -173.),
    ] {
        s.players.get_mut(&LOCAL).unwrap().pos = pos;
        let events = step(
            &mut s,
            Input {
                interact: true,
                ..Input::default()
            },
        );
        assert!(!events.contains(&Event::Omen));
        assert_eq!(s.stage, Stage::Market);
        assert_eq!(s.nef.initial, 0);
    }
    let saved = s.save().unwrap();
    assert!(Session::load(&saved.replace("stage:Market", "stage:Station")).is_none());
    assert!(Session::load(&saved.replace("Bridge:0", "Bridge:0,Dock:20")).is_none());
    assert!(Session::load(&saved.replace("Bridge:0", "Bridge:41")).is_none());
}

#[test]
fn missed_dodge_closes_the_membrane_and_next_wave_is_survivable() {
    let mut s = approach();
    cross(&mut s, false);
    district(&mut s);
    close_doors(&mut s);
    wait_for(&mut s, 6);
    assert_eq!(s.player(LOCAL).hp, 65);
    assert!(!s.nef.open(s.stage));
    assert!(!shoot_membrane(&mut s));
    assert_eq!(s.nef.hp, 1000);
    go(&mut s, -21., -64.);
    wait_for(&mut s, 16);
    assert!(matches!(
        s.nef.warning(s.stage),
        Some((nef::Danger::Wave, _))
    ));
    wait_for(&mut s, 19);
    assert_eq!(s.player(LOCAL).hp, 65);
    assert!(s.nef.open(s.stage));
    assert!(shoot_membrane(&mut s));
    assert_eq!(s.nef.hp, 965);
}
