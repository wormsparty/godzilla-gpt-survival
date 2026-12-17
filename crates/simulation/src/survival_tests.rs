use super::*;

fn step(s: &mut Session, input: Input) -> Vec<Event> {
    s.advance(&[Command {
        player: LOCAL,
        tick: s.tick,
        input,
    }])
}

fn go(s: &mut Session, x: f32, z: f32) {
    let goal = Vec2::new(x, z);
    for _ in 0..HZ * 6 {
        let delta = goal - s.position(LOCAL);
        if delta.length() < 0.03 {
            return;
        }
        step(
            s,
            Input {
                direction: delta.normalize(),
                ..Input::default()
            },
        );
    }
    panic!("Could not reach {goal} from {}", s.position(LOCAL));
}

fn interact(s: &mut Session) {
    assert!(
        step(
            s,
            Input {
                interact: true,
                ..Input::default()
            }
        )
        .iter()
        .any(|e| matches!(e, Event::Used(LOCAL, _)))
    );
}

fn start(search: bool) -> Session {
    let mut s = Session::default();
    go(&mut s, 0., -2.);
    if search {
        go(&mut s, 3.6, -2.);
        interact(&mut s);
    }
    go(&mut s, 2.4, -3.5);
    interact(&mut s);
    assert_eq!(s.stage, Stage::Powered);
    s
}

fn fire(s: &mut Session) -> Vec<Event> {
    let origin = chest(s.position(LOCAL)) + Vec3::new(0.48, 0.46, 1.12);
    let direction = chest(s.prowler.pos) - origin;
    step(
        s,
        Input {
            shot: Some(Shot { origin, direction }),
            aiming: true,
            ..Input::default()
        },
    )
}

fn stocks(s: &Session) -> (u8, u8, u8, u8) {
    let p = s.player(LOCAL);
    (p.hp, p.loaded, p.reserve, p.kits)
}

#[test]
fn covered_passage_never_alerts_the_patrol() {
    let mut s = start(false);
    for (x, z) in [
        (0., -3.5),
        (0., -6.5),
        (-4., -6.5),
        (-4., -16.8),
        (0., -16.8),
        (0., -18.),
    ] {
        go(&mut s, x, z);
        assert_eq!(s.prowler.behaviour, Behaviour::Patrol);
    }
    interact(&mut s);
    assert_eq!(s.stage, Stage::Pumping);
    assert_eq!(s.prowler.hp, 5);
    assert_eq!(stocks(&s), (100, 4, 2, 1));
}

#[test]
fn fight_requires_a_reload_and_opens_the_medical_detour() {
    let mut s = start(true);
    assert_eq!(stocks(&s), (100, 4, 5, 1));
    go(&mut s, 0., -3.5);
    go(&mut s, 0., -6.5);
    for _ in 0..4 {
        assert!(fire(&mut s).contains(&Event::Fired(LOCAL, true)));
        for _ in 0..SHOT_TICKS {
            s.advance(&[]);
        }
    }
    assert!(fire(&mut s).contains(&Event::Empty(LOCAL)));
    step(
        &mut s,
        Input {
            reload: true,
            ..Input::default()
        },
    );
    for _ in 1..RELOAD_TICKS {
        s.advance(&[]);
    }
    assert_eq!(s.player(LOCAL).loaded, 0);
    assert!(s.advance(&[]).contains(&Event::Reloaded(LOCAL)));
    assert!(fire(&mut s).contains(&Event::Fired(LOCAL, true)));
    assert_eq!(s.prowler.hp, 0);
    go(&mut s, 0., -11.4);
    go(&mut s, 1.3, -11.4);
    interact(&mut s);
    go(&mut s, 0., -11.4);
    go(&mut s, 0., -18.);
    interact(&mut s);
    assert_eq!(s.stage, Stage::Pumping);
    assert_eq!(stocks(&s), (65, 3, 1, 2));
}

#[test]
fn death_and_repeated_restore_do_not_duplicate_loot_or_spending() {
    let saved = start(true);
    let data = saved.save().unwrap();
    assert!(Session::load("invalid").is_none());
    assert!(Session::load(&ron::to_string(&(42u32, &saved)).unwrap()).is_none());
    for _ in 0..2 {
        let mut s = Session::load(&data).unwrap();
        assert_eq!(s, saved);
        go(&mut s, 0., -3.5);
        go(&mut s, 0., -11.4);
        go(&mut s, 1.3, -11.4);
        interact(&mut s);
        fire(&mut s);
        for _ in 0..2 * HZ {
            if s.player(LOCAL).hp < MAX_HP {
                break;
            }
            s.advance(&[]);
        }
        assert_eq!(s.player(LOCAL).hp, 65);
        for _ in 0..2 {
            step(
                &mut s,
                Input {
                    heal: true,
                    ..Input::default()
                },
            );
        }
        assert_eq!(stocks(&s), (100, 3, 5, 1));
        for _ in 0..6 * HZ {
            s.advance(&[]);
        }
        assert_eq!(s.player(LOCAL).hp, 0);
        let restored = Session::load(&data).unwrap();
        assert_eq!(restored, saved);
        assert_eq!(stocks(&restored), (100, 4, 5, 1));
        assert_eq!(restored.searched, BTreeSet::from([Cache::Workshop]));
    }
}

#[test]
fn only_one_player_receives_a_contested_cache() {
    let mut s = Session::default();
    let other = PlayerId(1);
    let take = |player| Command {
        player,
        tick: 0,
        input: Input {
            interact: true,
            ..Input::default()
        },
    };
    for id in [LOCAL, other] {
        s.players.entry(id).or_default().pos = Cache::Workshop.position();
    }
    assert_eq!(
        s.advance(&[take(other), take(LOCAL), take(LOCAL)]),
        [Event::Used(LOCAL, Interaction::Search(Cache::Workshop))]
    );
    assert_eq!(s.player(LOCAL).reserve, 5);
    assert_eq!(s.player(other).reserve, 2);
    assert_eq!(s.interaction(other), None);
}

#[test]
fn wall_blocks_sight_and_bullets_but_noise_prompts_a_search() {
    let mut s = start(false);
    s.players.get_mut(&LOCAL).unwrap().pos = Vec2::new(-3.4, -13.);
    s.advance(&[]);
    assert_eq!(s.prowler.behaviour, Behaviour::Patrol);
    assert!(fire(&mut s).contains(&Event::Fired(LOCAL, false)));
    assert_eq!(s.prowler.hp, 5);
    assert_eq!(s.prowler.behaviour, Behaviour::Investigate);
    s.players.get_mut(&LOCAL).unwrap().pos = SPAWN;
    for _ in 0..5 * HZ {
        s.advance(&[]);
    }
    assert_eq!(s.prowler.behaviour, Behaviour::Patrol);
    assert!(s.prowler.pos.x < -3.);
}

#[test]
fn leaving_the_attack_arc_before_impact_prevents_damage() {
    let mut s = start(false);
    s.players.get_mut(&LOCAL).unwrap().pos = s.prowler.pos + Vec2::Y;
    assert!(s.advance(&[]).contains(&Event::Swipe(Hunter::Alley)));
    assert_eq!(s.prowler.behaviour, Behaviour::Chase);
    for _ in 0..s.prowler.windup {
        step(
            &mut s,
            Input {
                direction: Vec2::Y,
                ..Input::default()
            },
        );
    }
    assert_eq!(s.player(LOCAL).hp, MAX_HP);
    assert!(s.prowler.recovery > 0);
    s.players.get_mut(&LOCAL).unwrap().pos = SPAWN;
    for _ in 0..4 * HZ {
        s.advance(&[]);
    }
    assert_eq!(s.prowler.behaviour, Behaviour::Patrol);
}

#[path = "prototype_tests.rs"]
mod prototype_tests;
