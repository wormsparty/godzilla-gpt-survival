use crate::{Controls, Station, scene::Technician};
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    shape::{Aabb3d, RayCast3d},
};
use simulation::{
    LOCAL, Stage,
    level::{elevation, solids},
};

pub fn spawn(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        SpatialListener::new(0.5),
        Msaa::Off,
        Tonemapping::ReinhardLuminance,
        DistanceFog {
            color: Color::srgb_u8(82, 112, 130),
            falloff: FogFalloff::Linear {
                start: 7.,
                end: 33.,
            },
            ..default()
        },
    ));
}

// Sweep the whole shoulder offset, including its sideways component. Padding
// leaves room for the near plane and the shallow trim on the walls.
fn camera_offset(pivot: Vec3, rotation: Quat, aiming: bool, stage: Stage) -> Vec3 {
    let boom = if aiming {
        Vec3::new(0.48, 0., 1.12)
    } else {
        Vec3::new(0.63, 0., 2.25)
    };
    let direction = Dir3::new(rotation * boom).unwrap();
    let ray = RayCast3d::new(pivot, direction, boom.length());
    let length = solids(stage)
        .filter_map(|b| ray.aabb_intersection_at(&Aabb3d::new(b.center, b.size * 0.5 + 0.16)))
        .fold(ray.max, f32::min);
    direction * length
}

pub fn view(session: &simulation::Session, yaw: f32, pitch: f32, aiming: bool) -> (Vec3, Quat) {
    let pos = session.position(LOCAL);
    let pivot = Vec3::new(pos.x, 1.61 + elevation(pos), pos.y);
    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
    (
        pivot + camera_offset(pivot, rotation, aiming, session.stage),
        rotation,
    )
}

type BodyFilter = (With<Technician>, Without<Camera3d>);

pub fn follow(
    station: Res<Station>,
    controls: Res<Controls>,
    time: Res<Time<Fixed>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut body: Single<(&mut Transform, &mut Visibility), BodyFilter>,
) {
    let current = station.session.position(LOCAL);
    let pos = station.previous.lerp(current, time.overstep_fraction());
    let feet = Vec3::new(pos.x, elevation(pos), pos.y);
    let pivot = feet + Vec3::Y * 1.61;
    let yaw = Quat::from_rotation_y(controls.yaw);
    let rotation = yaw * Quat::from_rotation_x(controls.pitch);
    let aiming = controls.input.aiming;
    // The initial room is known to be clear between the spawn and this portrait.
    // Return to the shoulder before any movement or shot is accepted.
    let portrait =
        !controls.started && !controls.playing() && station.session.stage == Stage::Offline;
    let offset = camera_offset(pivot, rotation, aiming, station.session.stage);
    let heat = station.session.nef.intensity(station.session.stage);
    let shake = if aiming {
        0.
    } else {
        station.shake as f32 * 0.000065 * controls.settings.shake as f32
    };
    let roll = shake * (station.shake as f32 * 1.83).sin();
    *camera.0 = Transform::from_translation(pivot + offset)
        .with_rotation(rotation * Quat::from_rotation_z(roll));
    if portrait {
        *camera.0 = Transform::from_translation(feet + vec3(0.48, 1.58, -1.31))
            .looking_at(feet + vec3(0.415, 1.42, 0.145), Vec3::Y);
    }
    if let Projection::Perspective(p) = &mut *camera.1 {
        p.fov = if portrait {
            0.78
        } else if aiming {
            0.73
        } else {
            1.03 + heat * 0.17
        };
        p.near = 0.035;
    }
    *body.0 = Transform::from_translation(feet).with_rotation(yaw);
    // Keep the entire silhouette out of the central sight line in tight corners.
    *body.1 = if offset.dot(rotation * Vec3::X) < 0.37 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aiming_in_a_closed_corner_keeps_the_camera_and_sight_line_clear() {
        let pivot = Vec3::new(4.66, 1.61, 4.66);
        for angle in 0..360 {
            for pitch in [-1.1, 0., 0.95] {
                let rot = Quat::from_rotation_y((angle as f32).to_radians())
                    * Quat::from_rotation_x(pitch);
                let offset = camera_offset(pivot, rot, true, Stage::Offline);
                let camera = pivot + offset;
                assert!(camera.x <= 4.841 && camera.z <= 4.841);
                assert!(offset.length() > 0.17);
                if angle == 0 && pitch == 0. {
                    assert!(offset.x < 0.37);
                }
            }
        }
        assert!(camera_offset(Vec3::Y * 1.61, Quat::IDENTITY, true, Stage::Offline).x > 0.37);
    }
}
