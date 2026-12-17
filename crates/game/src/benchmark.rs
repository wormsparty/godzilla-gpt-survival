//! Native, unsynchronised render benchmark. No player input, file I/O or pointer grab.
use super::*;
use bevy::window::PresentMode;

const SCENES: [Stage; 4] = [Stage::Crossing, Stage::Flood, Stage::Quay, Stage::Final];

fn load(stage: Stage, controls: &mut Controls) -> Station {
    let session = Session::benchmark(stage);
    let pos = session.position(LOCAL);
    let view =
        session.nef.target(stage) - vec3(pos.x, 1.61 + simulation::level::elevation(pos), pos.y);
    controls.captured = true;
    controls.yaw = (-view.x).atan2(-view.z);
    controls.pitch = view.y.atan2(view.xz().length());
    Station::from_checkpoint(session)
}

pub fn configure(app: &mut App, window: &mut Window) {
    window.resolution = (1920, 1080).into();
    window.present_mode = PresentMode::AutoNoVsync;
    let mut controls = Controls::default();
    app.insert_resource(load(SCENES[0], &mut controls))
        .insert_resource(controls)
        .add_systems(Last, measure);
}

fn measure(
    mut commands: Commands,
    mut frame: Local<u32>,
    mut station: ResMut<Station>,
    mut c: ResMut<Controls>,
    mut exit: MessageWriter<AppExit>,
) {
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
    let i = *frame / 190;
    if i > 0 {
        exit.write(AppExit::Success);
        return;
    }
    if frame.is_multiple_of(190) {
        *c = Controls::default();
        *station = Station::default();
        c.captured = true;
        match i {
            0 => c.captured = false,
            1 => c.page = crate::controls::Page::Options(2),
            2 => {}
            3 => c.input.aiming = true,
            4 => {
                station.session.stage = Stage::Powered;
                c.input.direction = Vec2::NEG_Y;
                c.input.running = true;
            }
            5..=8 => {
                *station = load(SCENES[(i - 5) as usize], &mut c);
                if i == 5 || i == 8 {
                    station.session.nef.elapsed += 64 * 4;
                }
            }
            9 => {
                c.settings.hatching = false;
                c.input.aiming = true;
                *station = load(Stage::Crossing, &mut c);
            }
            _ => {
                exit.write(AppExit::Success);
            }
        }
    }
    if *frame % 100 == 70 {
        commands.spawn(Screenshot::primary_window()).observe(
            move |shot: On<ScreenshotCaptured>| {
                let img = shot.image.clone().try_into_dynamic().unwrap().to_rgb8();
                let mut ppm = format!("P6\n{} {}\n255\n", img.width(), img.height()).into_bytes();
                ppm.extend(img.as_raw());
                std::fs::write(format!("/tmp/ecluses/look{i}.ppm"), ppm).unwrap();
            },
        );
    }
    *frame += 1;
}
