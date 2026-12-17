#[cfg(not(target_arch = "wasm32"))]
mod benchmark;
mod camera;
mod controls;
mod hud;
mod ink;
mod scene;
mod sound;
mod storage;
mod touch;
mod trial;

use bevy::prelude::*;
use controls::Controls;
use simulation::{Command, Event, HZ, Hunter, Interaction, LOCAL, Session, Stage, level::Supply};

fn main() {
    let mut app = App::new();
    let mut window = Window {
        title: "Les Écluses | Station de pompage".into(),
        resolution: (1152, 648).into(),
        canvas: Some("#game".into()),
        fit_canvas_to_parent: true,
        ..default()
    };
    // Winit multiplies the initial logical size by the device pixel ratio
    // before the first resize event. Use the already fitted canvas on phones.
    #[cfg(target_arch = "wasm32")]
    if let Some(canvas) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("game"))
    {
        window.resolution = (
            canvas.client_width().max(1) as u32,
            canvas.client_height().max(1) as u32,
        )
            .into();
    }
    #[cfg(not(target_arch = "wasm32"))]
    let measure = std::env::args_os().any(|arg| arg == "--benchmark");
    #[cfg(target_arch = "wasm32")]
    let measure = false;
    if measure {
        #[cfg(not(target_arch = "wasm32"))]
        benchmark::configure(&mut app, &mut window);
    } else {
        #[cfg(not(target_arch = "wasm32"))]
        let trial = std::env::args_os().any(|arg| arg == "--essai");
        #[cfg(target_arch = "wasm32")]
        let trial = false;
        let session = if trial {
            app.init_resource::<trial::Trial>();
            Session::default()
        } else {
            storage::load().unwrap_or_default()
        };
        let mut controls = Controls::default();
        controls.settings = storage::settings();
        controls.reset_view(session.stage);
        app.insert_resource(Station::from_checkpoint(session))
            .insert_resource(controls)
            .add_systems(
                RunFixedMainLoop,
                controls::sample.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            );
    }
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Last, touch::sync);
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        ..default()
    }))
    .insert_resource(Time::<Fixed>::from_hz(HZ.into()))
    .add_plugins((ink::plugin, sound::Effects))
    .add_systems(Startup, (scene::build, camera::spawn, hud::spawn))
    .add_systems(FixedUpdate, simulate)
    .add_systems(
        Update,
        (
            camera::follow,
            scene::animate,
            scene::power,
            scene::prowl,
            hud::update,
            hud::menu,
            hud::gauge,
            scene::canal::animate,
            scene::canal::palette,
        ),
    )
    .run();
}

#[derive(Resource)]
struct Station {
    session: Session,
    checkpoint: Session,
    previous: Vec2,
    previous_prowlers: [Vec2; Hunter::ALL.len()],
    distance: f32,
    notice: &'static str,
    notice_ticks: u32,
    stats_ticks: u32,
    hurt_ticks: u32,
    hit_ticks: u32,
    shake: u32,
    impact: Option<simulation::nef::Danger>,
    sounds: Vec<Event>,
}

impl Default for Station {
    fn default() -> Self {
        Self::from_checkpoint(Session::default())
    }
}

impl Station {
    fn from_checkpoint(session: Session) -> Self {
        Self {
            previous: session.position(LOCAL),
            previous_prowlers: Hunter::ALL.map(|id| session.hunter(id).pos),
            checkpoint: session.clone(),
            session,
            distance: 0.,
            notice: "",
            notice_ticks: 0,
            stats_ticks: 4 * HZ,
            hurt_ticks: 0,
            hit_ticks: 0,
            shake: 0,
            impact: None,
            sounds: Vec::new(),
        }
    }

    fn notify(&mut self, message: &'static str) {
        self.notice = message;
        self.notice_ticks = 2 * HZ;
    }

    fn react(&mut self, event: Event, persist: bool) {
        self.sounds.push(event);
        if matches!(
            event,
            Event::Used(..)
                | Event::Hurt(_)
                | Event::Healed(_)
                | Event::Fired(..)
                | Event::Empty(_)
                | Event::Reloaded(_)
        ) {
            self.stats_ticks = 3 * HZ;
        }
        match event {
            Event::Used(_, Interaction::Panel(Stage::Offline | Stage::Powered))
            | Event::Checkpoint => {
                self.checkpoint = self.session.clone();
                self.notify(if persist && storage::store(&self.checkpoint) {
                    "Point de contrôle enregistré"
                } else {
                    "Point de contrôle en mémoire uniquement"
                });
            }
            Event::Used(_, Interaction::Search(cache)) => self.notify(match cache.supply() {
                Supply::Rounds(3) => "+ 3 cartouches",
                Supply::Rounds(2) => "+ 2 cartouches",
                Supply::Rounds(_) => "Munitions récupérées",
                Supply::Kit => "+ 1 kit de soins",
            }),
            Event::Impact(danger) => {
                self.shake = HZ / 3;
                self.impact = Some(danger);
            }
            Event::Calm => self.notify("La voie est libre"),
            Event::Used(_, Interaction::Resonance) => self.notify("Résonance   /   -40 PV"),
            Event::Healed(_) => self.notify("Soin appliqué"),
            Event::Hurt(_) => {
                self.hurt_ticks = HZ / 2;
                self.notify("Blessure   /   -35 PV");
            }
            Event::Fired(_, true) => {
                self.hit_ticks = HZ / 6;
                if self.session.stage.encounter().is_some() {
                    self.notify("Membrane blessée");
                }
            }
            Event::Neutralized(_) => self.notify("Rôdeur neutralisé"),
            Event::Empty(_) => self.notify("Chargeur vide"),
            _ => {}
        }
    }
}

fn simulate(
    mut station: ResMut<Station>,
    mut controls: ResMut<Controls>,
    mut trial: Option<ResMut<trial::Trial>>,
) {
    if !controls.playing() {
        // Freeze interpolation too, even when pausing between two moving steps.
        station.previous = station.session.position(LOCAL);
        station.previous_prowlers = Hunter::ALL.map(|id| station.session.hunter(id).pos);
        return;
    }
    if controls.restart {
        *station = Station::default();
        if let Some(trial) = trial.as_deref_mut() {
            *trial = default();
        } else if !storage::store(&station.checkpoint) {
            station.notify("Sauvegarde indisponible");
        }
        controls.reset_view(station.session.stage);
        return;
    }
    let input = controls.take_input();
    let dead = station.session.player(LOCAL).hp == 0;
    if controls.restore || (dead && input.interact) {
        *station = Station::from_checkpoint(station.checkpoint.clone());
        if let Some(trial) = trial.as_deref() {
            trial.report(&station.session, "reprise");
        }
        station.notify("Point de contrôle restauré");
        controls.reset_view(station.session.stage);
        return;
    }
    station.previous = station.session.position(LOCAL);
    station.previous_prowlers = Hunter::ALL.map(|id| station.session.hunter(id).pos);
    if dead {
        return;
    }
    station.stats_ticks = station.stats_ticks.saturating_sub(1);
    station.notice_ticks = station.notice_ticks.saturating_sub(1);
    station.hurt_ticks = station.hurt_ticks.saturating_sub(1);
    station.hit_ticks = station.hit_ticks.saturating_sub(1);
    station.shake = station.shake.saturating_sub(1);
    let stage = station.session.stage;
    let tick = station.session.tick;
    let events = station.session.advance(&[Command {
        player: LOCAL,
        tick,
        input,
    }]);
    station.distance += station.previous.distance(station.session.position(LOCAL));
    if let Some(trial) = trial.as_deref_mut() {
        trial.step(stage, &station.session, &events);
    }
    for event in events {
        station.react(event, trial.is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    #[test]
    fn fixed_movement_is_independent_of_render_rate() {
        for fps in [30, 60, 144] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(Time::<Fixed>::from_hz(HZ.into()))
                .init_resource::<Station>()
                .init_resource::<Controls>()
                .add_systems(FixedUpdate, simulate);
            let mut controls = app.world_mut().resource_mut::<Controls>();
            controls.captured = true;
            controls.input.direction = Vec2::NEG_Y;
            app.update();
            // Split exactly one second across the frames, retaining fractional nanoseconds.
            let at = |n: u64| n * 1_000_000_000 / fps;
            for frame in 0..fps {
                let delta = Duration::from_nanos(at(frame + 1) - at(frame));
                app.insert_resource(TimeUpdateStrategy::ManualDuration(delta))
                    .update();
            }
            let s = &app.world().resource::<Station>().session;
            assert_eq!(s.tick, u64::from(HZ));
            assert!((s.position(LOCAL).y - (simulation::SPAWN.y - 2.8)).abs() < 1e-4);
        }
    }

    #[test]
    fn one_shot_actions_only_reach_one_fixed_step() {
        let mut c = Controls::default();
        c.input.interact = true;
        c.input.reload = true;
        c.input.heal = true;
        c.input.shot = Some(simulation::Shot {
            origin: Vec3::ZERO,
            direction: Vec3::NEG_Z,
        });
        let first = c.take_input();
        assert!(first.interact && first.reload && first.heal && first.shot.is_some());
        let next = c.take_input();
        assert!(!next.interact && !next.reload && !next.heal && next.shot.is_none());
    }

    #[test]
    fn death_waits_for_interaction_then_restores_the_whole_checkpoint() {
        let mut checkpoint = Session::default();
        for (direction, ticks, interact) in [
            (Vec2::NEG_Y, 59, false),
            (Vec2::X, 46, false),
            (Vec2::ZERO, 1, true),
            (Vec2::NEG_X, 46, false),
            (Vec2::NEG_Y, 18, false),
            (Vec2::X, 31, false),
            (Vec2::ZERO, 1, true),
        ] {
            for _ in 0..ticks {
                checkpoint.advance(&[Command {
                    player: LOCAL,
                    tick: checkpoint.tick,
                    input: simulation::Input {
                        running: true,
                        direction,
                        interact,
                        ..default()
                    },
                }]);
            }
        }
        assert_eq!(checkpoint.stage, Stage::Powered);
        assert_eq!(checkpoint.player(LOCAL).reserve, 5);
        let mut app = App::new();
        app.insert_resource(Station::from_checkpoint(checkpoint.clone()))
            .init_resource::<Controls>()
            .add_systems(FixedUpdate, simulate);
        let world = app.world_mut();
        world.resource_mut::<Controls>().captured = true;
        for (direction, ticks) in [(Vec2::NEG_X, 31), (Vec2::NEG_Y, 100), (Vec2::ZERO, 6 * HZ)] {
            let mut controls = world.resource_mut::<Controls>();
            controls.input.running = true;
            controls.input.direction = direction;
            for _ in 0..ticks {
                world.run_schedule(FixedUpdate);
            }
        }
        assert_eq!(world.resource::<Station>().session.player(LOCAL).hp, 0);
        world.resource_mut::<Controls>().input.interact = true;
        world.run_schedule(FixedUpdate);
        let station = world.resource::<Station>();
        assert_eq!(station.session, checkpoint);
        assert_eq!(station.previous, checkpoint.position(LOCAL));
        assert_eq!(
            station.previous_prowlers,
            Hunter::ALL.map(|id| checkpoint.hunter(id).pos)
        );
        assert!(station.sounds.is_empty());
    }
}
