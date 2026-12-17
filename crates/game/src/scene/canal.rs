use super::{Kit, glow, paint};
use crate::Station;
use crate::ink::Surface;
use bevy::prelude::*;
use simulation::{
    HZ, Stage,
    level::Cache,
    nef::{self, Danger, Encounter},
};

#[derive(Component)]
pub enum Motion {
    Body,
    Sac,
    Gill(f32, f32),
    Scar(Encounter),
    Shelter(u8, Vec3),
    Leg { side: f32, front: f32, upper: bool },
    Stripe(u8, bool),
    Ripple(u8),
    Reflection(f32),
    Wreck,
    Surge,
    Pressure(u32, Stage),
}

pub(super) fn build(kit: &mut Kit, materials: &mut Assets<Surface>) {
    let iron = paint(materials, 0x172b35);
    let wall = paint(materials, 0x425961);
    let hull = paint(materials, 0x286462);
    let yellow = paint(materials, 0xe6aa40);
    let jade = glow(materials, 0.07, 3., 1.7);
    let light = glow(materials, 4., 3.5, 2.6);
    let amber = glow(materials, 6., 1.7, 0.07);
    let pipe = kit.pipe.clone();
    for (i, z) in [-27., -41., -55.].into_iter().enumerate() {
        let side = if i == 1 { -1. } else { 1. };
        for j in 0..5 {
            let p = vec3(side * (2.5 - j as f32 * 2.3), 4.5, z);
            kit.part(&pipe, &hull, p, vec3(1.45, 3., 1.45));
            for y in [-1.25, 0.5] {
                kit.part(&pipe, &iron, p + Vec3::Y * y, vec3(1.61, 0.21, 1.61));
            }
        }
        for x in [-5., 0., 5.] {
            let p = vec3(x, 4.65, z + 4.);
            kit.slab(&light, p, vec3(3., 0.08, 0.15));
            kit.light(p - Vec3::Y * 0.3, Color::srgb_u8(187, 225, 247), 140000.);
        }
    }
    // The line follows the screened side of the stacks. Warm lamps mark loot.
    for (a, b) in [
        ((-3.6, -19.), (-3.6, -22.)),
        ((-3.6, -22.), (6., -22.)),
        ((6., -22.), (6., -31.)),
        ((6., -31.), (-6., -31.)),
        ((-6., -31.), (-6., -45.)),
        ((-6., -45.), (6., -45.)),
        ((6., -45.), (6., -60.)),
        ((6., -60.), (0., -60.)),
        ((0., -60.), (0., -65.)),
    ] {
        let start = vec3(a.0, 0.012, a.1);
        let end = vec3(b.0, 0.012, b.1);
        kit.slab(
            &jade,
            start.midpoint(end),
            (start - end).abs() + vec3(0.07, 0.02, 0.07),
        );
    }
    for cache in [Cache::Turbines, Cache::Intake] {
        let pos = cache.position();
        let lamp = vec3(pos.x, 2.7, pos.y);
        for side in [-1., 1.] {
            kit.slab(
                &iron,
                lamp + vec3(0.68 * side, 1.65, 0.),
                vec3(0.045, 3.3, 0.045),
            );
        }
        kit.slab(&iron, lamp + Vec3::Y * 0.11, vec3(1.75, 0.16, 0.42));
        kit.slab(
            if cache == Cache::Intake {
                &jade
            } else {
                &amber
            },
            lamp,
            vec3(1.6, 0.08, 0.26),
        );
        kit.light(lamp - Vec3::Y * 0.2, Color::srgb_u8(255, 184, 106), 61000.);
    }
    kit.slab(&jade, vec3(-3.6, 3.94, -18.94), vec3(3.8, 0.1, 0.1));
    kit.slab(&jade, vec3(0., 4., -64.7), vec3(4., 0.15, 0.17));
    // Navigation marks stop exactly at the edges of the exposed firing lane.
    kit.slab(&jade, vec3(-2.55, 0.016, -94.), vec3(0.1, 0.02, 49.));
    for x in [1., 3.88] {
        kit.slab(&amber, vec3(x, 0.012, -85.), vec3(0.07, 0.018, 14.));
    }
    for z in [-78., -92.] {
        kit.slab(&yellow, vec3(2.45, 0.012, z), vec3(3., 0.018, 0.12));
    }
    for i in 0..10 {
        let z = -70. - 5. * i as f32;
        kit.slab(&iron, vec3(0., 0.004, z), vec3(8., 0.008, 0.08));
        kit.slab(&iron, vec3(-3.93, 1.68, z), vec3(0.14, 3.36, 0.16));
        kit.slab(&light, vec3(-3.8, 1.9, z), vec3(0.06, 0.95, 0.11));
        kit.light(vec3(-2.7, 2.4, z), Color::srgb_u8(156, 226, 229), 38000.);
    }
    kit.slab(&jade, vec3(0., 3.52, -118.72), vec3(7.9, 0.12, 0.14));
    let sea = paint(materials, 0x1c4851);
    kit.slab(&sea, vec3(0., -3.2, -109.), vec3(110., 0.2, 106.));
    for i in 0..24 {
        let id = kit.slab(&hull, Vec3::ZERO, vec3(31., 0.11, 0.28));
        kit.commands.entity(id).insert(Motion::Ripple(i));
    }
    for side in [-1., 1.] {
        for i in 0..11 {
            let h = 6. + ((i * 13) % 9) as f32;
            let p = vec3(
                if side < 0. { -43. } else { 32. },
                h / 2. - 3.,
                -40. - 11. * i as f32,
            );
            kit.slab(&wall, p, vec3(8., h, 7.9));
            for j in 0..3 {
                let q = p + vec3(-side * 4., h / 2. - 2. - 2. * j as f32, 0.);
                kit.slab(
                    if (i + j) % 5 == 0 { &light } else { &iron },
                    q,
                    vec3(0.05, 0.67, 5.2),
                );
            }
        }
    }
    let glass = materials.add(Surface {
        base: StandardMaterial {
            base_color: Color::srgba(0.36, 0.68, 0.76, 0.28),
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        ..default()
    });
    kit.slab(&glass, vec3(-3.94, 2., -89.), vec3(0.06, 2.3, 38.));
    // A compressed silhouette slides across the panes before the reveal.
    for offset in [-1., 0., 1.] {
        let shape = if offset == 0. {
            vec3(0.08, 1.1, 4.6)
        } else {
            vec3(0.08, 1.9, 0.43)
        };
        let shadow = kit.part(&kit.round.clone(), &iron, Vec3::ZERO, shape);
        kit.commands
            .entity(shadow)
            .insert(Motion::Reflection(offset));
    }
    kit.commands.spawn((
        DirectionalLight {
            color: Color::srgb_u8(255, 214, 155),
            illuminance: 0.,
            ..default()
        },
        Transform::from_xyz(17., 12., -7.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let wreck = kit.slab(&wall, Vec3::ZERO, vec3(7.9, 0.27, 4.));
    kit.commands.entity(wreck).insert(Motion::Wreck);
    let surge = kit.slab(&hull, Vec3::ZERO, vec3(12., 2., 1.));
    kit.commands.entity(surge).insert(Motion::Surge);
    // Broken foam along the crest follows either orientation of the wave.
    for i in 0..32 {
        let u = (i as f32 + 0.5) / 32. - 0.5;
        let p = vec3(u, 0.45 + 0.04 * (u * 40.).sin(), 0.);
        let foam = kit.part(&kit.round.clone(), &light, p, vec3(0.052, 0.156, 1.04));
        kit.commands.entity(foam).insert(ChildOf(surge));
    }
    for (stage, center) in [
        (Stage::Crossing, vec3(0., 1.8, -118.8)),
        (Stage::Flood, vec3(14., 1.8, -32.24)),
        (Stage::Quay, vec3(-21., 1.8, -59.76)),
    ] {
        for i in 0..8 {
            let id = kit.slab(
                &amber,
                center + Vec3::X * (-1.75 + i as f32 * 0.5),
                vec3(0.37, 0.15, 0.04),
            );
            kit.commands.entity(id).insert(Motion::Pressure(i, stage));
        }
    }
    for i in 0..36 {
        for upper in [false, true] {
            let id = kit.slab(
                if i % 2 == 0 { &light } else { &iron },
                Vec3::ZERO,
                Vec3::ONE,
            );
            kit.commands.entity(id).insert(Motion::Stripe(i, upper));
        }
    }
    giant(kit, materials);
}

fn giant(kit: &mut Kit, materials: &mut Assets<Surface>) {
    let shell = super::portrait(materials, 0x171423);
    let skin = super::portrait(materials, 0x452a37);
    let spine = super::portrait(materials, 0xbb7757);
    let eye = glow(materials, 7., 2.1, 0.34);
    let fire = glow(materials, 4., 0.32, 0.025);
    let vein = glow(materials, 8., 4., 1.1);
    let root = kit
        .commands
        .spawn((Motion::Body, Transform::default(), Visibility::default()))
        .id();
    let round = kit.round.clone();
    let mut bone = |mat: &_, p, s, tilt| {
        let id = kit.part(&round, mat, p, s);
        kit.commands.entity(id).insert((
            ChildOf(root),
            Transform::from_translation(p)
                .with_scale(s)
                .with_rotation(Quat::from_rotation_z(tilt)),
        ));
        id
    };
    // Arched carapace above a hanging throat sac, crown and paired gills.
    bone(&skin, vec3(0., 4.6, -1.5), vec3(8., 6.2, 14.), 0.);
    bone(&shell, vec3(0., 6., -2.), vec3(9., 5.5, 15.), 0.);
    bone(&shell, vec3(0., 4.7, 5.4), vec3(6.9, 3.7, 5.5), 0.);
    bone(&skin, vec3(0., 3.55, 6.2), vec3(5., 1.15, 4.6), 0.);
    for side in [-1., 1.] {
        bone(
            &eye,
            vec3(side * 1.95, 4.8, 7.44),
            vec3(1.24, 0.32, 0.45),
            side * 0.25,
        );
        bone(
            &shell,
            vec3(side * 3.4, 6., 4.9),
            vec3(1.5, 5., 1.6),
            -side * 0.82,
        );
        for i in 0..5 {
            let distance = side * (2.47 - i as f32 * 0.35);
            bone(
                &eye,
                vec3(distance, 4.1 - i as f32 * 0.09, 7.68 + i as f32 * 0.16),
                vec3(0.115, 0.5, 0.21),
                -side * 0.33,
            );
        }
        for i in 0..8 {
            let z = 3.4 - 1.47 * i as f32;
            let h = 1. - (i as f32 - 3.).abs() * 0.11;
            bone(
                &spine,
                vec3(side * 3.34, 4.3, z),
                vec3(0.65, 6. * h, 0.55),
                -side * 0.37,
            );
            bone(
                &shell,
                vec3(side * 2.56, 7.68, z),
                vec3(1., 4.2 * h, 1.1),
                -side * 0.54,
            );
        }
        for i in 0..6 {
            let p = vec3(
                side * (2.1 + 0.18 * i as f32),
                4.3 + 0.28 * i as f32,
                6.32 - i as f32 * 0.32,
            );
            bone(
                &spine,
                p,
                vec3(0.43, 2.3, 0.52),
                -side * (0.61 + 0.1 * i as f32),
            );
        }
        for i in 0..5 {
            let p = vec3(
                side * (0.37 + i as f32 * 0.39),
                3.36,
                8.19 - 0.14 * i as f32,
            );
            bone(
                &spine,
                p,
                vec3(0.28, 0.74 + 0.38 * (i % 2) as f32, 0.31),
                side * 0.17,
            );
        }
    }
    let scars = [Encounter::Bridge, Encounter::Canal, Encounter::Dock].map(|id| {
        let x = match id {
            Encounter::Bridge => -1.4,
            Encounter::Canal => 0.,
            Encounter::Dock => 1.4,
        };
        (
            id,
            bone(
                &fire,
                vec3(x, 3.52, 8.48 - x.abs() * 0.28),
                vec3(0.31, 1.24, 0.34),
                -0.42,
            ),
        )
    });
    for (id, scar) in scars {
        kit.commands.entity(scar).insert(Motion::Scar(id));
    }
    for side in [-1., 1.] {
        for i in 0..5 {
            let rib = kit.part(&round, &skin, Vec3::ZERO, vec3(0.61, 4.52, 0.78));
            let ridge = kit.part(
                &round,
                &spine,
                vec3(side * 0.32, 0., 0.23),
                vec3(0.39, 0.81, 0.54),
            );
            kit.commands
                .entity(rib)
                .insert((ChildOf(root), Motion::Gill(side, i as f32)))
                .add_child(ridge);
        }
    }
    let sac = kit.part(&round, &fire, Vec3::ZERO, Vec3::ONE);
    kit.commands
        .entity(sac)
        .insert((ChildOf(root), Motion::Sac));
    for i in -3..=3 {
        let a = i as f32 * 0.39;
        let p = vec3(0.48 * a.sin(), 0., 0.48 * a.cos());
        let part = kit.part(&round, &vein, p, vec3(0.024, 0.44 - 0.15 * a.abs(), 0.06));
        kit.commands.entity(part).insert(ChildOf(sac));
    }
    for side in [-1., 1.] {
        for front in [-1., 1.] {
            for upper in [false, true] {
                let leg = kit.part(
                    &round,
                    if upper { &skin } else { &shell },
                    Vec3::ZERO,
                    Vec3::ONE,
                );
                // The knee plates and tendons share the moving segment's local axes.
                for sign in [-1., 1.] {
                    let ridge = kit.part(
                        &round,
                        &spine,
                        vec3(0.35 * sign, 0., 0.28),
                        vec3(0.096, 0.51, 0.14),
                    );
                    kit.commands.entity(ridge).insert(ChildOf(leg));
                }
                if upper {
                    let plate =
                        kit.part(&round, &shell, vec3(0., 0.34, 0.), vec3(1.17, 0.48, 1.12));
                    kit.commands.entity(plate).insert(ChildOf(leg));
                }
                kit.commands
                    .entity(leg)
                    .insert(Motion::Leg { side, front, upper });
            }
        }
    }
}

pub fn animate(
    station: Res<Station>,
    mut parts: Query<(&Motion, &mut Transform, &mut Visibility)>,
) {
    let s = &station.session;
    let stage = s.stage;
    let n = &s.nef;
    let t = n.elapsed as f32 / HZ as f32;
    let warning = n.warning(stage);
    let visible = n.intensity(stage) > 0.;
    let contact = station.impact.filter(|_| station.shake > 0);
    let recoil = station.shake as f32 / (HZ / 3) as f32;
    let fall = if stage == Stage::Won {
        t.min(4.).powi(2)
    } else {
        0.
    };
    let center = n.target(stage) - Vec3::Y * fall;
    let yaw = Quat::from_rotation_y(match stage {
        Stage::Crossing => -0.36 - 0.74 * ((t - 3.) / 9.).clamp(0., 1.),
        Stage::Flood => -2.1 + 0.96 * ((t - 3.) / 8.).clamp(0., 1.),
        Stage::Quay => 1.5 - 1.5 * ((t - 33.) / 9.).clamp(0., 1.),
        _ => 0.,
    });
    for (part, mut tf, mut vis) in &mut parts {
        let show = match *part {
            Motion::Body => {
                tf.translation = center;
                tf.rotation = yaw * Quat::from_rotation_z((t * 1.5).sin() * 0.08 + fall * 0.09);
                visible
            }
            Motion::Scar(id) => {
                matches!(stage, Stage::Final | Stage::Won) && n.wound(id).unwrap_or(0) > 0
            }
            Motion::Shelter(index, anchor) => {
                let side = if index == 1 { -1. } else { 1. };
                let drop = if !n.shelter_fallen(stage, index) {
                    0.
                } else if contact == Some(Danger::Awning(index)) {
                    1. - recoil
                } else {
                    1.
                };
                tf.translation = anchor + vec3(side * 3.45 * drop, -3.8 * drop, 0.);
                tf.rotation = Quat::from_rotation_z(-side * 1.45 * drop);
                true
            }
            Motion::Gill(side, i) => {
                let vibrate = if warning.is_some() { 0.115 } else { 0.021 };
                let spread = if n.open(stage) { 0.54 } else { -0.18 };
                let a = spread + 0.07 * i + vibrate * (t * 30. + i).sin();
                tf.translation = vec3(
                    side * (1.48 + 0.16 * i + 1.82 * a.sin()),
                    3.1 - 1.82 * a.cos(),
                    1.24 - i * 0.62,
                );
                tf.rotation = Quat::from_rotation_z(side * a);
                visible
            }
            Motion::Sac => {
                tf.scale = Vec3::splat(2. * nef::RADIUS * (1. + (t * 18.).sin() * 0.035));
                n.open(stage)
            }
            Motion::Leg { side, front, upper } => {
                let hip = center + yaw * vec3(side * 2.9, 5., front * 4.);
                let step = (t * 1.7 + side * front * 1.57).sin();
                let knee = hip + yaw * vec3(side * 4., 1.4 + step, front * 2.);
                let mut foot = hip + yaw * vec3(side * 5., 0., front * (5. + step));
                foot.y = -3. + step.max(0.) * 2.;
                if front > 0.
                    && side < 0.
                    && let Some((d, left)) = warning.or(contact.map(|d| (d, 0)))
                    && !matches!(d, Danger::Wave | Danger::Flood | Danger::Wash)
                {
                    let (min, max) = d.bounds();
                    let p = (min + max) * 0.5;
                    let u = left as f32 / (3. * HZ as f32);
                    foot = foot.lerp(
                        vec3(p.x, 12. * u.min(1.).sqrt(), p.y),
                        if left == 0 {
                            recoil
                        } else {
                            (3. * (1. - u)).min(1.)
                        },
                    );
                }
                let (a, b, r) = if upper {
                    (hip, knee, 2.5)
                } else {
                    (knee, foot, 1.8)
                };
                tf.translation = (a + b) * 0.5;
                tf.scale = vec3(r, a.distance(b) + 1.3, r);
                tf.rotation = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or_zero());
                visible
            }
            Motion::Stripe(i, upper) => {
                if let Some((d, left)) = warning {
                    let (min, max) = d.bounds();
                    let mut size = max - min;
                    let z = min.y + size.y * (i as f32 + 0.5) / 36.;
                    let y = if upper {
                        simulation::level::elevation(vec2(6., z))
                    } else {
                        0.
                    };
                    if upper {
                        size.x = 4.;
                    }
                    tf.translation =
                        vec3(if upper { 6. } else { min.x + size.x * 0.5 }, y + 0.06, z);
                    tf.scale = vec3(
                        size.x,
                        0.01,
                        size.y / 36. * (0.31 + 0.47 * (1. - left as f32 / (3. * HZ as f32))),
                    );
                    !upper || d == Danger::Flood
                } else {
                    false
                }
            }
            Motion::Reflection(offset) => {
                tf.translation = vec3(
                    -3.86,
                    2.55 - offset.abs() * 0.67,
                    -74. - 8. * t + offset * 1.42,
                );
                tf.rotation = Quat::from_rotation_x(offset * 0.37 + (t * 5.).sin() * 0.25);
                stage == Stage::Crossing && n.elapsed < nef::REVEAL
            }
            Motion::Wreck => {
                let u = if stage == Stage::Crossing {
                    (t - 7.).clamp(0., 1.)
                } else {
                    1.
                };
                tf.translation = vec3(0., -0.16 - 2.2 * u, -67.);
                tf.rotation = Quat::from_rotation_x(u * 1.15);
                (stage == Stage::Crossing && n.elapsed >= nef::BREAK) || stage >= Stage::Cleared
            }
            Motion::Ripple(i) => {
                let time = s.tick as f32 / HZ as f32;
                tf.translation = vec3(
                    0.,
                    -3. + (i as f32 + time * 3.).sin()
                        * if stage.encounter().is_some() {
                            0.65
                        } else {
                            0.085
                        },
                    -66. - i as f32 * 3.5 + (time * 0.8).sin(),
                );
                true
            }
            Motion::Pressure(i, sequence) => {
                stage == sequence && n.elapsed < (8 - i) * nef::END / 8
            }
            Motion::Surge => {
                if let Some((d @ (Danger::Wave | Danger::Flood | Danger::Wash), left)) = warning {
                    let (min, max) = d.bounds();
                    let u = left as f32 / (3. * HZ as f32);
                    if d == Danger::Flood {
                        tf.translation = vec3(min.x + (max.x - min.x) * u, 0.46, -154.);
                        tf.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
                        tf.scale = vec3(48., 2.6, 0.75);
                    } else {
                        tf.translation = vec3(-21., 0.05, max.y + (min.y - max.y) * u);
                        tf.rotation = Quat::IDENTITY;
                        tf.scale = vec3(18., 1.95, 0.86);
                    }
                    true
                } else {
                    false
                }
            }
        };
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn palette(
    station: Res<Station>,
    mut sky: ResMut<ClearColor>,
    mut light: ResMut<GlobalAmbientLight>,
    mut fog: Single<&mut DistanceFog>,
    mut sun: Single<&mut DirectionalLight>,
) {
    let s = &station.session;
    let amount = s.nef.intensity(s.stage);
    let mix = |cold: u32, hot: u32| {
        let channel = |shift: u32| {
            let a = ((cold >> shift) & 255) as f32;
            let b = ((hot >> shift) & 255) as f32;
            (a + (b - a) * amount) as u8
        };
        Color::srgb_u8(channel(16), channel(8), channel(0))
    };
    sun.illuminance = amount * 4800.;
    sky.0 = mix(0x8fb1c0, 0xffab49);
    light.color = mix(0xbbdcf3, 0xff9a61);
    light.brightness = 405. + amount * 190.;
    fog.color = mix(0x527082, 0x932a12);
    fog.falloff = FogFalloff::Linear {
        start: 7. + amount * 5.,
        end: 33. + amount * 23.,
    };
}
