mod camera;
mod controls;
mod hud;
mod scene;

use bevy::prelude::*;
use controls::Controls;
use simulation::{Command, HZ, LOCAL, SPAWN, Session};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Les Écluses | Station de pompage".into(),
                resolution: (1152, 648).into(),
                canvas: Some("#game".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Time::<Fixed>::from_hz(HZ.into()))
        .init_resource::<Station>()
        .init_resource::<Controls>()
        .add_systems(Startup, (scene::build, camera::spawn, hud::spawn))
        .add_systems(
            RunFixedMainLoop,
            controls::sample.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        )
        .add_systems(FixedUpdate, simulate)
        .add_systems(
            Update,
            (camera::follow, scene::animate, scene::power, hud::update),
        )
        .run();
}

#[derive(Resource)]
struct Station {
    session: Session,
    previous: Vec2,
    distance: f32,
}

impl Default for Station {
    fn default() -> Self {
        Self {
            session: Session::default(),
            previous: SPAWN,
            distance: 0.,
        }
    }
}

fn simulate(mut station: ResMut<Station>, mut controls: ResMut<Controls>) {
    if controls.restart {
        *station = Station::default();
        controls.reset_view();
        return;
    }
    station.previous = station.session.position(LOCAL);
    let tick = station.session.tick;
    station.session.advance(&[Command {
        player: LOCAL,
        tick,
        input: controls.take_input(),
    }]);
    station.distance += station.previous.distance(station.session.position(LOCAL));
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
            app.world_mut().resource_mut::<Controls>().input.direction = Vec2::NEG_Y;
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
            assert!((s.position(LOCAL).y - (SPAWN.y - 2.8)).abs() < 1e-4);
        }
    }

    #[test]
    fn interaction_only_reaches_one_fixed_step() {
        let mut c = Controls::default();
        c.input.interact = true;
        assert!(c.take_input().interact);
        assert!(!c.take_input().interact);
    }
}
