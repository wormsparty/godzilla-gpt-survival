use super::{Kit, Surface, Technician, portrait};
use crate::{Controls, Station};
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use simulation::{HZ, LOCAL};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Component)]
pub enum Joint {
    Torso,
    Lock(f32),
    Upper(f32),
    Forearm(f32),
    Thigh(f32),
    Shin(f32),
}

// Fitted elliptical sections from hem to collar (height, half-width, depth, offset).
fn profile(rows: &[[f32; 4]]) -> Mesh {
    const N: u32 = 20;
    let mut points = Vec::new();
    let mut uv = Vec::new();
    let mut indices = Vec::new();
    for (row, &[y, rx, rz, z]) in rows.iter().enumerate() {
        for i in 0..N {
            let u = i as f32 / N as f32;
            let (sin, cos) = (u * TAU).sin_cos();
            points.push([sin * rx, y, z - cos * rz]);
            // Wrap the mapping on the inside face, away from the shoulder camera.
            uv.push([sin * 0.4 + 0.5, row as f32 / rows.len() as f32]);
            if row > 0 {
                let a = (row as u32 - 1) * N + i;
                let b = (row as u32 - 1) * N + (i + 1) % N;
                indices.extend([a, a + N, b, b, a + N, b + N]);
            }
        }
    }
    let end = (rows.len() as u32 - 1) * N;
    for i in 1..N - 1 {
        indices.extend([0, i, i + 1, end, end + i + 1, end + i]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

fn joint(kit: &mut Kit, parent: Entity, at: Vec3, kind: Joint) -> Entity {
    kit.commands
        .spawn((
            kind,
            Transform::from_translation(at),
            Visibility::default(),
            ChildOf(parent),
        ))
        .id()
}

pub(super) fn build(kit: &mut Kit, materials: &mut Assets<Surface>, meshes: &mut Assets<Mesh>) {
    let coat = portrait(materials, 0xd45926);
    let lining = portrait(materials, 0x862f1c);
    let rubber = portrait(materials, 0x121e2b);
    let denim = portrait(materials, 0x274159);
    let tape = portrait(materials, 0xffe7ac);
    let hair = portrait(materials, 0x281b25);
    let copper = portrait(materials, 0x502a2a);
    let skin = portrait(materials, 0xd38e6d);
    let lamp = super::glow(materials, 0.24, 1.9, 1.33);
    let root = kit
        .commands
        .spawn((Technician, Transform::default(), Visibility::default()))
        .id();
    let torso = joint(kit, root, Vec3::Y * 0.93, Joint::Torso);
    let round = kit.round.clone();
    let cube = kit.cube.clone();
    let pipe = kit.pipe.clone();
    let jacket = meshes.add(profile(&[
        [-0.067, 0.224, 0.161, 0.],
        [0.08, 0.18, 0.14, 0.],
        [0.2, 0.188, 0.13, 0.],
        [0.31, 0.22, 0.167, -0.009],
        [0.42, 0.245, 0.145, 0.],
        [0.49, 0.122, 0.112, 0.],
    ]));
    let face = meshes.add(profile(&[
        [0.536, 0.042, 0.056, -0.088],
        [0.59, 0.094, 0.104, -0.046],
        [0.665, 0.124, 0.139, -0.028],
        [0.745, 0.119, 0.132, -0.025],
        [0.81, 0.081, 0.09, 0.],
    ]));
    let fringe = meshes.add(profile(&[
        [-0.212, 0.002, 0.003, -0.01],
        [-0.132, 0.015, 0.017, -0.012],
        [-0.065, 0.021, 0.021, 0.],
        [0., 0.024, 0.028, 0.032],
    ]));
    let lock = meshes.add(profile(&[
        [-0.52, 0.003, 0.003, 0.074],
        [-0.4, 0.026, 0.028, 0.114],
        [-0.24, 0.036, 0.046, 0.103],
        [-0.115, 0.041, 0.045, 0.068],
        [0., 0.028, 0.027, 0.],
    ]));
    for (mesh, mat, pos, scale) in [
        (&jacket, &coat, Vec3::ZERO, Vec3::ONE),
        (&face, &skin, Vec3::ZERO, Vec3::ONE),
        (
            &cube,
            &lining,
            vec3(0., 0.244, -0.142),
            vec3(0.025, 0.372, 0.08),
        ),
        (
            &cube,
            &rubber,
            vec3(0., 0.399, -0.17),
            vec3(0.039, 0.053, 0.031),
        ),
        (
            &cube,
            &rubber,
            vec3(0.12, 0.338, -0.16),
            vec3(0.092, 0.127, 0.049),
        ),
        (
            &cube,
            &lamp,
            vec3(0.12, 0.379, -0.186),
            vec3(0.062, 0.013, 0.006),
        ),
        (
            &cube,
            &denim,
            vec3(0.12, 0.304, -0.186),
            vec3(0.06, 0.031, 0.006),
        ),
        (
            &round,
            &skin,
            vec3(0., 0.645, -0.159),
            vec3(0.022, 0.079, 0.031),
        ),
        (&pipe, &skin, vec3(0., 0.52, 0.), vec3(0.147, 0.18, 0.15)),
        (&pipe, &rubber, vec3(0., 0.02, 0.), vec3(0.425, 0.076, 0.33)),
        (
            &cube,
            &rubber,
            vec3(-0.185, -0.01, 0.07),
            vec3(0.123, 0.16, 0.13),
        ),
        (&pipe, &tape, vec3(0., 0.15, 0.), vec3(0.382, 0.038, 0.288)),
        (&pipe, &lining, vec3(0., 0.48, 0.), vec3(0.317, 0.114, 0.28)),
        (&pipe, &tape, vec3(0., 0.526, 0.), vec3(0.322, 0.015, 0.286)),
        (
            &round,
            &skin,
            vec3(0., 0.625, -0.161),
            vec3(0.034, 0.023, 0.036),
        ),
        (
            &round,
            &lining,
            vec3(0., 0.591, -0.148),
            vec3(0.059, 0.012, 0.012),
        ),
        (
            &round,
            &hair,
            vec3(0., 0.766, 0.001),
            vec3(0.291, 0.238, 0.303),
        ),
        (
            &round,
            &hair,
            vec3(0., 0.694, 0.073),
            vec3(0.265, 0.277, 0.212),
        ),
        (&pipe, &tape, vec3(0., 0.6, 0.14), vec3(0.157, 0.028, 0.121)),
    ] {
        let id = kit.part(mesh, mat, pos, scale);
        kit.commands.entity(id).insert(ChildOf(torso));
    }
    for i in -3..=3 {
        let f = i as f32 / 3.;
        let strand = joint(
            kit,
            torso,
            vec3(f * 0.055, 0.61, 0.142 - f.abs() * 0.013),
            Joint::Lock(f),
        );
        let id = kit.part(
            &lock,
            if i % 3 == 1 { &copper } else { &hair },
            Vec3::ZERO,
            vec3(1., 1. - f.abs() * 0.18, 1.),
        );
        kit.commands.entity(id).insert(ChildOf(strand));
    }
    for side in [-1., 1.] {
        let arm = joint(
            kit,
            torso,
            vec3(side * 0.225, 0.405, 0.),
            Joint::Upper(side),
        );
        let elbow = joint(kit, arm, Vec3::NEG_Y * 0.293, Joint::Forearm(side));
        let hip = joint(kit, root, vec3(side * 0.105, 0.91, 0.), Joint::Thigh(side));
        let knee = joint(kit, hip, Vec3::NEG_Y * 0.413, Joint::Shin(side));
        // Tangent to the cheek so the lids and brows follow the head in profile.
        for (mat, y, depth, size, tilt) in [
            (&tape, 0.667, -0.156, vec3(0.047, 0.014, 0.012), 0.),
            (&rubber, 0.668, -0.161, vec3(0.016, 0.019, 0.006), 0.),
            (&hair, 0.674, -0.157, vec3(0.054, 0.006, 0.012), 0.07),
            (&hair, 0.692, -0.154, vec3(0.059, 0.009, 0.013), 0.16),
        ] {
            let at = vec3(side * 0.043, y, depth);
            let id = kit.part(&round, mat, at, size);
            kit.commands.entity(id).insert((
                ChildOf(torso),
                Transform::from_translation(at)
                    .with_scale(size)
                    .with_rotation(
                        Quat::from_rotation_y(-side * 0.41) * Quat::from_rotation_z(side * tilt),
                    ),
            ));
        }
        for (parent, mesh, mat, pos, scale, roll) in [
            (
                torso,
                &fringe,
                &copper,
                vec3(side * 0.104, 0.769, -0.111),
                Vec3::ONE,
                side * 0.045,
            ),
            (
                torso,
                &round,
                &hair,
                vec3(side * 0.07, 0.774, -0.112),
                vec3(0.079, 0.2, 0.096),
                side * 0.91,
            ),
            (
                torso,
                &cube,
                &rubber,
                vec3(side * 0.139, 0.315, -0.108),
                vec3(0.042, 0.286, 0.084),
                -side * 0.19,
            ),
            (
                torso,
                &cube,
                &tape,
                vec3(side * 0.14, 0.266, -0.151),
                vec3(0.059, 0.039, 0.027),
                -side * 0.19,
            ),
            (
                torso,
                &round,
                &copper,
                vec3(side * 0.117, 0.68, -0.035),
                vec3(0.054, 0.225, 0.139),
                -side * 0.1,
            ),
            (
                torso,
                &cube,
                &rubber,
                vec3(side * 0.122, 0.313, 0.112),
                vec3(0.049, 0.285, 0.077),
                -side * 0.15,
            ),
            (
                torso,
                &cube,
                &tape,
                vec3(side * 0.085, 0.291, 0.158),
                vec3(0.185, 0.037, 0.018),
                side * 0.35,
            ),
            (
                arm,
                &round,
                &coat,
                vec3(0., -0.121, 0.),
                vec3(0.175, 0.412, 0.185),
                0.,
            ),
            (
                arm,
                &pipe,
                &lining,
                vec3(0., -0.169, 0.),
                vec3(0.178, 0.08, 0.192),
                0.,
            ),
            (
                arm,
                &pipe,
                &tape,
                vec3(0., -0.169, 0.),
                vec3(0.18, 0.044, 0.194),
                0.,
            ),
            (
                elbow,
                &round,
                &coat,
                vec3(0., -0.09, 0.),
                vec3(0.147, 0.35, 0.16),
                0.,
            ),
            (
                elbow,
                &pipe,
                &rubber,
                vec3(0., -0.223, 0.),
                vec3(0.133, 0.052, 0.135),
                0.,
            ),
            (
                elbow,
                &round,
                &rubber,
                vec3(0., -0.3, -0.01),
                vec3(0.104, 0.171, 0.126),
                0.,
            ),
            (
                hip,
                &round,
                &denim,
                vec3(0., -0.174, 0.),
                vec3(0.219, 0.598, 0.264),
                0.,
            ),
            (
                knee,
                &round,
                &denim,
                vec3(0., -0.119, 0.018),
                vec3(0.171, 0.411, 0.2),
                0.,
            ),
            (
                knee,
                &round,
                &rubber,
                vec3(0., -0.001, -0.089),
                vec3(0.147, 0.16, 0.077),
                0.,
            ),
            (
                knee,
                &pipe,
                &rubber,
                vec3(0., -0.313, 0.),
                vec3(0.165, 0.25, 0.181),
                0.,
            ),
            (
                knee,
                &pipe,
                &tape,
                vec3(0., -0.214, 0.),
                vec3(0.168, 0.033, 0.194),
                0.,
            ),
            (
                knee,
                &round,
                &rubber,
                vec3(0., -0.421, -0.052),
                vec3(0.18, 0.152, 0.309),
                0.,
            ),
        ] {
            let id = kit.part(mesh, mat, pos, scale);
            kit.commands.entity(id).insert((
                ChildOf(parent),
                Transform::from_translation(pos)
                    .with_scale(scale)
                    .with_rotation(Quat::from_rotation_z(roll)),
            ));
        }
        if side > 0. {
            for (mat, p, s) in [
                (&rubber, vec3(0., -0.362, -0.082), vec3(0.089, 0.29, 0.105)),
                (&denim, vec3(0., -0.314, 0.), vec3(0.078, 0.084, 0.191)),
                (&tape, vec3(0., -0.35, -0.142), vec3(0.033, 0.18, 0.016)),
                (&lining, vec3(0., -0.472, -0.083), vec3(0.092, 0.033, 0.109)),
            ] {
                let id = kit.slab(mat, p, s);
                kit.commands.entity(id).insert(ChildOf(elbow));
            }
        }
    }
}

pub fn animate(
    controls: Res<Controls>,
    station: Res<Station>,
    time: Res<Time>,
    mut limbs: Query<(&mut Transform, &Joint)>,
) {
    if !controls.playing() {
        return;
    }
    let p = station.session.player(LOCAL);
    let speed = station.previous.distance(p.pos) * HZ as f32;
    let run = (speed / 5.).min(1.);
    let phase = station.distance * 3.42;
    let stride = run.sqrt() * 0.65;
    let breath = (station.session.tick as f32 * 0.037).sin();
    let aiming = controls.input.aiming || p.recoil > 0;
    let reload = (p.reloading as f32 * std::f32::consts::PI / HZ as f32).sin();
    let recoil = p.recoil as f32 / simulation::SHOT_TICKS as f32;
    let x = Quat::from_rotation_x;
    let z = Quat::from_rotation_z;
    for (mut tf, joint) in &mut limbs {
        let target = match *joint {
            Joint::Torso => {
                tf.translation.y = 0.93 + 0.005 * breath - 0.043 * run * phase.cos().abs();
                x(-0.12 * run + 0.043 * recoil - 0.26 * station.hurt_ticks as f32 / HZ as f32)
                    * Quat::from_rotation_y(0.08 * stride * phase.sin())
            }
            Joint::Lock(f) => {
                z(f * 0.176 + 0.024 * breath + 0.19 * stride * (phase - f * 0.63).sin())
                    * x(-0.03 - run * (0.19 + 0.13 * (2. * phase + f).sin()))
            }
            Joint::Upper(s) if p.reloading > 0 => z(-s * 0.34) * x(0.48 + 0.26 * reload),
            Joint::Forearm(_) if p.reloading > 0 => x(0.92 + 0.56 * reload),
            Joint::Upper(s) if aiming && s > 0. => {
                x(FRAC_PI_2 + controls.pitch - 0.18 + 0.12 * run)
            }
            Joint::Forearm(s) if aiming && s > 0. => x(0.18 + recoil * 0.23),
            Joint::Upper(s) => z(s * 0.1) * x(-0.18 - s * phase.sin() * stride),
            Joint::Forearm(_) => x(0.36 + run * 0.51),
            Joint::Thigh(s) => x(s * phase.sin() * stride + 0.13 * run),
            Joint::Shin(s) => x(-0.07 - (s * phase.cos()).max(0.) * stride * 1.35),
        };
        tf.rotation = tf
            .rotation
            .slerp(target, 1. - (-time.delta_secs() * 23.).exp());
    }
}
