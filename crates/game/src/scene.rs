pub mod canal;
mod district;
use crate::{Controls, Station};
use bevy::prelude::*;
use simulation::{
    Hunter, LOCAL, Stage,
    level::{BLOCKS, CACHES, Cache, Kind, Supply},
};

#[derive(Component)]
pub struct Technician;

#[derive(Component)]
pub struct Limb {
    swing: f32,
    weapon: bool,
}

#[derive(Component)]
pub enum Signal {
    Gate,
    Architecture(Kind),
    Cache(Cache),
    Ready(Stage),
    Active(Stage),
}

struct Kit<'w, 's> {
    commands: Commands<'w, 's>,
    cube: Handle<Mesh>,
    round: Handle<Mesh>,
    pipe: Handle<Mesh>,
}

type Paint = Handle<StandardMaterial>;

impl Kit<'_, '_> {
    fn part(&mut self, mesh: &Handle<Mesh>, paint: &Paint, pos: Vec3, size: Vec3) -> Entity {
        self.commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Transform::from_translation(pos).with_scale(size),
            ))
            .id()
    }

    fn slab(&mut self, paint: &Paint, pos: Vec3, size: Vec3) -> Entity {
        self.part(&self.cube.clone(), paint, pos, size)
    }

    fn light(&mut self, pos: Vec3, color: Color, intensity: f32) {
        self.commands.spawn((
            PointLight {
                color,
                intensity,
                range: 8.,
                radius: 0.22,
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }
}

fn paint(materials: &mut Assets<StandardMaterial>, rgb: u32) -> Paint {
    materials.add(Color::srgb_u8(
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
    ))
}

fn glow(materials: &mut Assets<StandardMaterial>, r: f32, g: f32, b: f32) -> Paint {
    materials.add(StandardMaterial {
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    })
}

pub fn build(
    commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut kit = Kit {
        commands,
        cube: meshes.add(Cuboid::default()),
        round: meshes.add(Sphere::new(0.5).mesh().uv(12, 8)),
        pipe: meshes.add(Cylinder::new(0.5, 1.)),
    };
    let wall = paint(&mut materials, 0x60767b);
    let floor = paint(&mut materials, 0x384a51);
    let iron = paint(&mut materials, 0x1d303b);
    let green = paint(&mut materials, 0x317775);
    let yellow = paint(&mut materials, 0xf3aa2c);
    let light = glow(&mut materials, 4., 3.6, 2.6);
    let amber = glow(&mut materials, 5., 1.55, 0.05);
    let mint = glow(&mut materials, 0.08, 3., 1.6);
    let pipe = kit.pipe.clone();
    for block in BLOCKS {
        let p = block.center;
        let s = block.size;
        match block.kind {
            Kind::Ceiling | Kind::Floor => {
                kit.slab(&floor, p, s);
            }
            Kind::Wall => {
                kit.slab(&wall, p, s);
            }
            Kind::Pump | Kind::Crate => {
                kit.slab(&green, p, s);
                for sign in [-1., 1.] {
                    kit.slab(
                        &iron,
                        p + Vec3::Y * sign * (s.y * 0.5 - 0.11),
                        vec3(s.x + 0.04, 0.15, s.z + 0.04),
                    );
                    kit.slab(
                        &iron,
                        p + Vec3::X * sign * (s.x * 0.5 - 0.2),
                        vec3(0.12, s.y, s.z + 0.05),
                    );
                }
                kit.slab(
                    &yellow,
                    p + Vec3::Y * 0.22,
                    vec3(s.x + 0.02, 0.085, s.z + 0.02),
                );
            }
            Kind::Pipe => {
                kit.part(&pipe, &green, p, s);
                for y in [-0.96, -0.15, 0.92] {
                    kit.part(&pipe, &iron, p + Vec3::Y * y, vec3(0.59, 0.1, 0.59));
                }
            }
            Kind::Beam => {
                kit.slab(&iron, p, s);
                kit.slab(&light, p - Vec3::Y * 0.18, vec3(2.6, 0.05, 0.17));
                kit.light(p - Vec3::Y * 0.39, Color::srgb_u8(255, 242, 213), 95000.);
            }
            Kind::Stall => district::stall(&mut kit, &mut materials, p, s),
            Kind::Shelter(index) => district::shelter(&mut kit, &mut materials, p, s, index),
            Kind::ServiceDoor
            | Kind::BridgeDoor
            | Kind::CabinDoor
            | Kind::Barrier
            | Kind::Span
            | Kind::MarketDoor
            | Kind::Shutter
            | Kind::Grille
            | Kind::FloodDoor
            | Kind::StationDoor
            | Kind::LockDoor
            | Kind::QuayDoor => {
                let id = kit.slab(&iron, p, s);
                kit.commands
                    .entity(id)
                    .insert(Signal::Architecture(block.kind));
                if block.kind != Kind::Span {
                    for sign in [-1., 1.] {
                        let strip = kit.slab(
                            &yellow,
                            p + Vec3::Y * sign * s.y * 0.34,
                            vec3(s.x, 0.14, s.z + 0.02),
                        );
                        kit.commands
                            .entity(strip)
                            .insert(Signal::Architecture(block.kind));
                    }
                }
            }
            Kind::Rail => {
                kit.slab(&iron, p, s);
                kit.slab(&yellow, p + Vec3::Y * s.y * 0.48, vec3(s.x, 0.05, s.z));
            }
            Kind::Resonator => {
                kit.slab(&green, p, s);
                for i in 0..4 {
                    kit.part(
                        &pipe,
                        &mint,
                        p + Vec3::Y * (0.21 * i as f32 - 0.1),
                        vec3(1.37, 0.06, 1.37),
                    );
                }
                kit.light(p + Vec3::Y * 1.25, Color::srgb_u8(77, 255, 198), 41000.);
            }
            Kind::Gate => {
                let gate = kit.slab(&iron, p, s);
                kit.commands.entity(gate).insert(Signal::Gate);
                for i in 0..10 {
                    let panel = kit.slab(
                        &green,
                        vec3(0., 0.15 + i as f32 * 0.3, -4.88),
                        vec3(3., 0.278, 0.05),
                    );
                    kit.commands.entity(panel).insert(Signal::Gate);
                }
            }
            Kind::Panel(stage) => {
                kit.slab(&yellow, p, s);
                kit.slab(&iron, p + vec3(0., 0.28, 0.21), vec3(0.84, 1.12, 0.04));
                for (mat, signal) in [
                    (&amber, Signal::Ready(stage)),
                    (&mint, Signal::Active(stage)),
                ] {
                    let strip = kit.slab(mat, p + vec3(0., 0.58, 0.24), vec3(0.66, 0.18, 0.03));
                    kit.commands.entity(strip).insert(signal);
                }
                for i in -2..=2 {
                    kit.slab(
                        &wall,
                        p + vec3(i as f32 * 0.13, 0.12, 0.24),
                        vec3(0.085, 0.25, 0.055),
                    );
                }
                kit.light(
                    p + vec3(0., 1.3, 0.9),
                    Color::srgb_u8(255, 195, 103),
                    32000.,
                );
            }
        }
    }

    // Lane markings, service ribs, overhead coolant pipes and fluorescent tubes.
    for sign in [-1., 1.] {
        kit.slab(&yellow, vec3(sign * 1.26, 0.005, 0.), vec3(0.06, 0.01, 9.6));
        kit.slab(&iron, vec3(sign * 1.56, 1.5, -4.76), vec3(0.12, 3., 0.08));
        kit.slab(&iron, vec3(sign * 2.2, 0.006, -12.), vec3(0.3, 0.012, 14.));
        for i in 0..5 {
            let z = 4. - i as f32 * 2.;
            kit.slab(&iron, vec3(4.95 * sign, 2., z), vec3(0.1, 4., 0.15));
        }
        for i in 0..7 {
            let z = -6. - i as f32 * 2.;
            if sign < 0. && !(1..=4).contains(&i) {
                continue;
            }
            kit.slab(&iron, vec3(sign * 2.46, 4., z - 0.9), vec3(0.08, 8., 0.11));
            for y in [3.8, 6.2] {
                kit.slab(&iron, vec3(sign * 2.49, y, z), vec3(0.04, 1.52, 1.42));
                for offset in [-0.29, 0.29] {
                    let glass = if i % 3 == 0 && sign > 0. {
                        &light
                    } else {
                        &green
                    };
                    kit.slab(
                        glass,
                        vec3(sign * 2.46, y, z + offset),
                        vec3(0.03, 1.31, 0.5),
                    );
                }
            }
        }
    }
    // Contrasting lintel and safety stripes frame the exit.
    let lintel = vec3(3.25, 0.28, 0.1);
    let lintel_y = 3. + lintel.y / 2.;
    kit.slab(&iron, vec3(0., lintel_y, -4.75), lintel);
    for i in -7..=7 {
        kit.slab(
            &yellow,
            vec3(i as f32 * 0.21, lintel_y, -4.69),
            vec3(0.105, 0.19, 0.022),
        );
    }
    for side in [-1., 1.] {
        kit.slab(&green, vec3(3.3 * side, 0.7, -4.79), vec3(3.4, 1.4, 0.03));
        kit.slab(&iron, vec3(3.3 * side, 1.46, -4.78), vec3(3.4, 0.08, 0.06));
        kit.slab(&iron, vec3(4.95 * side, 0.22, 0.), vec3(0.1, 0.44, 10.));
        kit.slab(&iron, vec3(4.94 * side, 1.46, 0.), vec3(0.12, 0.08, 10.));
        kit.slab(&iron, vec3(3.8 * side, 2.58, -4.76), vec3(1.45, 0.78, 0.08));
        for i in -2..=2 {
            kit.slab(
                &wall,
                vec3(3.8 * side, 2.58 + 0.13 * i as f32, -4.69),
                vec3(1.32, 0.056, 0.06),
            );
        }
    }
    for i in -9..=2 {
        kit.slab(
            &iron,
            vec3(0., 0.001, i as f32 * 2.),
            vec3(10., 0.002, 0.018),
        );
    }
    kit.light(vec3(-1.6, 2.4, 4.4), Color::srgb_u8(175, 215, 255), 42000.);
    for z in [-7., -12., -17.] {
        kit.slab(&iron, vec3(0., 4.85, z), vec3(5., 0.23, 0.22));
        kit.light(vec3(0., 4., z), Color::srgb_u8(169, 211, 255), 89000.);
    }
    kit.commands
        .insert_resource(ClearColor(Color::srgb_u8(143, 177, 192)));
    kit.commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb_u8(187, 220, 243),
        brightness: 405.,
        ..default()
    });
    // The green line bends into the covered bypass, away from the patrol.
    for z in [-6.5, -16.8] {
        kit.slab(&mint, vec3(-2.34, 0.012, z), vec3(3.4, 0.018, 0.065));
        kit.slab(&mint, vec3(-4., 2.965, z), vec3(1.7, 0.05, 0.12));
        kit.light(vec3(-4., 2.65, z), Color::srgb_u8(138, 255, 216), 42000.);
    }
    kit.slab(&mint, vec3(-4., 0.012, -11.65), vec3(0.065, 0.018, 10.35));
    for i in 0..6 {
        let z = -6.65 - 2. * i as f32;
        kit.slab(&iron, vec3(-5.43, 1.5, z), vec3(0.14, 3., 0.16));
        kit.slab(&iron, vec3(-4.1, 2.9, z), vec3(2.8, 0.18, 0.16));
    }
    kit.slab(&light, vec3(-4., 2.93, -11.5), vec3(0.14, 0.1, 1.5));
    kit.light(vec3(-4., 2.6, -11.5), Color::srgb_u8(175, 215, 255), 39000.);
    for cache in CACHES {
        let pos = cache.position();
        let p = vec3(pos.x, 0.34, pos.y);
        // In the hall, both approaches run across the building.
        let mut case_transform = Transform::from_translation(p);
        if matches!(
            cache,
            Cache::Turbines | Cache::Intake | Cache::Fishery | Cache::Stores
        ) {
            case_transform.rotate_y(std::f32::consts::FRAC_PI_2);
        }
        let root = kit
            .commands
            .spawn((Signal::Cache(cache), case_transform, Visibility::default()))
            .id();
        let case = kit.slab(&iron, Vec3::ZERO, vec3(0.67, 0.62, 0.58));
        let lid = kit.slab(&yellow, Vec3::Y * 0.3, vec3(0.71, 0.09, 0.62));
        kit.commands.entity(root).add_children(&[case, lid]);
        for side in [-1., 1.] {
            let offset = Vec3::Z * side * 0.3;
            if matches!(cache.supply(), Supply::Rounds(_)) {
                for i in -1..=1 {
                    let mark = kit.slab(
                        &amber,
                        offset + Vec3::X * 0.14 * i as f32,
                        vec3(0.07, 0.25, 0.03),
                    );
                    kit.commands.entity(mark).insert(ChildOf(root));
                }
            } else {
                for size in [vec3(0.1, 0.32, 0.03), vec3(0.32, 0.1, 0.03)] {
                    let mark = kit.slab(&mint, offset, size);
                    kit.commands.entity(mark).insert(ChildOf(root));
                }
            }
        }
    }
    canal::build(&mut kit, &mut materials);
    district::build(&mut kit, &mut materials, &mut meshes);
    for id in Hunter::ALL {
        prowler(&mut kit, &mut materials, id);
    }
    technician(&mut kit, &mut materials);
}

fn technician(kit: &mut Kit, materials: &mut Assets<StandardMaterial>) {
    let jacket = paint(materials, 0xd56c29);
    let boots = paint(materials, 0x15202b);
    let trousers = paint(materials, 0x234055);
    let stripe = paint(materials, 0xffe7ac);
    let hair = paint(materials, 0x321e20);
    let skin = paint(materials, 0xb7775c);
    let root = kit
        .commands
        .spawn((Technician, Transform::default(), Visibility::default()))
        .id();
    let round = kit.round.clone();
    let cube = kit.cube.clone();
    let pipe = kit.pipe.clone();
    for (mesh, mat, pos, scale) in [
        (&round, &jacket, vec3(0., 1.16, 0.), vec3(0.46, 0.65, 0.32)),
        (&pipe, &jacket, vec3(0., 1.06, 0.), vec3(0.37, 0.35, 0.31)),
        (&pipe, &boots, vec3(0., 0.94, 0.), vec3(0.4, 0.09, 0.33)),
        (
            &cube,
            &boots,
            vec3(-0.17, 0.9, 0.08),
            vec3(0.13, 0.18, 0.12),
        ),
        (&pipe, &stripe, vec3(0., 1.08, 0.), vec3(0.38, 0.045, 0.33)),
        (&pipe, &trousers, vec3(0., 1.43, 0.), vec3(0.36, 0.11, 0.31)),
        (&round, &skin, vec3(0., 1.6, -0.04), vec3(0.265, 0.36, 0.28)),
        (&round, &hair, vec3(0., 1.66, 0.016), vec3(0.31, 0.34, 0.32)),
        (&round, &hair, vec3(0., 1.5, 0.1), vec3(0.27, 0.36, 0.185)),
        (&round, &hair, vec3(0., 1.32, 0.2), vec3(0.135, 0.49, 0.14)),
        (
            &pipe,
            &stripe,
            vec3(0., 1.49, 0.165),
            vec3(0.15, 0.032, 0.14),
        ),
    ] {
        let part = kit.part(mesh, mat, pos, scale);
        kit.commands.entity(part).insert(ChildOf(root));
    }
    for sign in [-1., 1.] {
        let shoulder = kit.part(
            &round,
            &jacket,
            vec3(sign * 0.19, 1.33, 0.),
            vec3(0.24, 0.21, 0.22),
        );
        kit.commands.entity(shoulder).insert(ChildOf(root));
        let strap = kit.slab(
            &trousers,
            vec3(sign * 0.127, 1.29, 0.112),
            vec3(0.05, 0.29, 0.072),
        );
        kit.commands.entity(strap).insert(ChildOf(root));
        for arm in [true, false] {
            let (x, y, length, width, mat, swing) = if arm {
                (0.236, 1.36, 0.56, 0.15, &jacket, -sign)
            } else {
                (0.11, 0.91, 0.81, 0.19, &trousers, sign)
            };
            let joint = kit
                .commands
                .spawn((
                    Limb {
                        swing,
                        weapon: arm && sign > 0.,
                    },
                    Transform::from_xyz(sign * x, y, 0.),
                    Visibility::default(),
                    ChildOf(root),
                ))
                .id();
            let limb = kit.part(
                &pipe,
                mat,
                vec3(0., -length / 2., 0.),
                vec3(width, length, width),
            );
            let end = kit.slab(
                &boots,
                vec3(0., -length, -0.04),
                vec3(width, 0.2, if arm { 0.15 } else { 0.3 }),
            );
            let band = kit.part(
                &pipe,
                &stripe,
                vec3(0., -length * 0.64, 0.),
                vec3(width + 0.01, 0.048, width + 0.01),
            );
            kit.commands.entity(joint).add_children(&[limb, end, band]);
            if arm && sign > 0. {
                let barrel = kit.slab(&boots, vec3(0., -0.67, -0.13), vec3(0.11, 0.34, 0.12));
                let rail = kit.slab(&stripe, vec3(0., -0.69, -0.195), vec3(0.045, 0.2, 0.02));
                kit.commands.entity(joint).add_children(&[barrel, rail]);
            }
        }
    }
}

pub fn animate(
    controls: Res<Controls>,
    station: Res<Station>,
    time: Res<Time>,
    mut limbs: Query<(&mut Transform, &Limb)>,
) {
    let moving = station.previous != station.session.position(LOCAL);
    for (mut joint, limb) in &mut limbs {
        let p = station.session.player(LOCAL);
        let swing = if limb.weapon && p.reloading > 0 {
            0.64
        } else if limb.weapon && (controls.input.aiming || p.recoil > 0) {
            std::f32::consts::FRAC_PI_2 + controls.pitch + p.recoil as f32 * 0.012
        } else if moving {
            (station.distance * 4.6).sin() * limb.swing * 0.48
        } else {
            0.
        };
        joint.rotation = joint.rotation.slerp(
            Quat::from_rotation_x(swing),
            (time.delta_secs() * 24.).min(1.),
        );
    }
}

pub fn power(station: Res<Station>, mut signals: Query<(&Signal, &mut Visibility)>) {
    for (signal, mut visibility) in &mut signals {
        let show = match signal {
            Signal::Cache(cache) => !station.session.searched.contains(cache),
            Signal::Gate => station.session.stage == Stage::Offline,
            Signal::Architecture(kind) => {
                if *kind == Kind::Span && station.session.stage == Stage::Crossing {
                    station.session.nef.elapsed < simulation::nef::BREAK
                } else {
                    kind.present(station.session.stage)
                }
            }
            Signal::Ready(stage) => *stage == station.session.stage,
            Signal::Active(stage) => match stage {
                Stage::Offline => station.session.stage != Stage::Offline,
                Stage::Powered => !Kind::ServiceDoor.present(station.session.stage),
                Stage::Market => station.session.stage >= Stage::Unlocked,
                Stage::Station => station.session.stage >= Stage::Quay,
                Stage::Cabin => matches!(station.session.stage, Stage::Final | Stage::Won),
                _ => false,
            },
        };
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[derive(Component)]
pub struct HunterId(Hunter);

#[derive(Component)]
pub enum HunterPart {
    Body,
    Arm(f32),
    Leg(f32),
}

fn prowler(kit: &mut Kit, materials: &mut Assets<StandardMaterial>, id: Hunter) {
    let hide = paint(materials, 0x472632);
    let shell = paint(materials, 0x1b1926);
    let bone = paint(materials, 0xd5af87);
    let ember = glow(materials, 6., 0.12, 0.02);
    let root = kit
        .commands
        .spawn((
            HunterPart::Body,
            HunterId(id),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    let round = kit.round.clone();
    for (mat, pos, size) in [
        (&hide, vec3(0., 0.8, 0.), vec3(0.41, 0.68, 0.36)),
        (&shell, vec3(0., 1.26, 0.), vec3(0.76, 0.83, 0.52)),
        (&hide, vec3(0., 1.49, -0.23), vec3(0.44, 0.59, 0.38)),
        (&bone, vec3(0., 1.54, -0.32), vec3(0.35, 0.46, 0.28)),
        (&shell, vec3(0., 1.69, 0.06), vec3(0.37, 0.39, 0.31)),
    ] {
        let part = kit.part(&round, mat, pos, size);
        kit.commands.entity(part).insert(ChildOf(root));
    }
    for sign in [-1., 1.] {
        let eye = kit.slab(
            &ember,
            vec3(sign * 0.09, 1.56, -0.447),
            vec3(0.12, 0.05, 0.04),
        );
        kit.commands.entity(eye).insert(ChildOf(root));
        for i in 0..3 {
            let rib = kit.slab(
                &hide,
                vec3(sign * 0.18, 1.26 - i as f32 * 0.106, -0.16),
                vec3(0.27, 0.05, 0.12),
            );
            kit.commands.entity(rib).insert(ChildOf(root));
        }
        for arm in [true, false] {
            let (kind, x, height, len) = if arm {
                (HunterPart::Arm(sign), 0.385, 1.39, 0.99)
            } else {
                (HunterPart::Leg(sign), 0.15, 0.75, 0.66)
            };
            let joint = kit
                .commands
                .spawn((
                    kind,
                    HunterId(id),
                    Transform::from_xyz(sign * x, height, 0.),
                    Visibility::default(),
                    ChildOf(root),
                ))
                .id();
            let limb = kit.part(
                &round,
                &hide,
                vec3(0., -len * 0.42, 0.),
                vec3(0.24, len, 0.26),
            );
            let tip = kit.slab(&shell, vec3(0., -len, -0.07), vec3(0.21, 0.19, 0.31));
            kit.commands.entity(joint).add_children(&[limb, tip]);
            if arm {
                for finger in -1..=1 {
                    let claw = kit.slab(
                        &bone,
                        vec3(finger as f32 * 0.075, -1.13, -0.18),
                        vec3(0.046, 0.28, 0.055),
                    );
                    kit.commands.entity(claw).insert(ChildOf(joint));
                }
            }
        }
    }
}

pub fn prowl(
    station: Res<Station>,
    time: Res<Time<Fixed>>,
    mut parts: Query<(&HunterId, &HunterPart, &mut Transform, &mut Visibility)>,
) {
    for (id, part, mut transform, mut visibility) in &mut parts {
        let enemy = station.session.hunter(id.0);
        let previous = station.previous_prowlers[id.0 as usize];
        let pos = previous.lerp(enemy.pos, time.overstep_fraction());
        let stride = if enemy.pos == previous {
            0.
        } else {
            (station.session.tick as f32 * 0.145).sin() * 0.45
        };
        match part {
            HunterPart::Body => {
                transform.translation = vec3(pos.x, stride.abs() * 0.065, pos.y);
                transform.rotation =
                    Quat::from_rotation_y((-enemy.facing.x).atan2(-enemy.facing.y));
                *visibility = if enemy.hp == 0 || !station.session.stage.hunters().contains(&id.0) {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            HunterPart::Arm(sign) => {
                let angle = if enemy.windup > 0 {
                    2.5
                } else if enemy.recovery > 48 {
                    1.25
                } else {
                    0.18 - sign * stride
                };
                transform.rotation = Quat::from_rotation_x(angle);
            }
            HunterPart::Leg(sign) => transform.rotation = Quat::from_rotation_x(sign * stride),
        }
    }
}
