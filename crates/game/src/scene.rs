use crate::ink::Surface;
pub mod canal;
mod district;
mod technician;
use crate::Station;
use bevy::prelude::*;
use simulation::{
    Hunter, Stage,
    level::{BLOCKS, CACHES, Cache, Kind, Supply},
};
pub use technician::animate;

#[derive(Component)]
pub struct Technician;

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

type Paint = Handle<Surface>;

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

fn paint(materials: &mut Assets<Surface>, rgb: u32) -> Paint {
    pigment(materials, rgb, false)
}

fn portrait(materials: &mut Assets<Surface>, rgb: u32) -> Paint {
    pigment(materials, rgb, true)
}

fn pigment(materials: &mut Assets<Surface>, rgb: u32, character: bool) -> Paint {
    let color = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
    materials.add(Surface {
        base: color.into(),
        extension: crate::ink::Ink::paint(character),
    })
}

fn glow(materials: &mut Assets<Surface>, r: f32, g: f32, b: f32) -> Paint {
    materials.add(Surface {
        base: StandardMaterial {
            emissive: LinearRgba::rgb(r, g, b),
            ..default()
        },
        ..default()
    })
}

pub fn build(
    commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Surface>>,
) {
    let mut kit = Kit {
        commands,
        cube: meshes.add(Cuboid::default()),
        round: meshes.add(Sphere::new(0.5).mesh().uv(24, 16)),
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
    kit.light(vec3(1.55, 2.3, 1.35), Color::srgb_u8(255, 214, 171), 43000.);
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
    technician::build(&mut kit, &mut materials, &mut meshes);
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
    Claw,
    Leg(f32),
}

fn prowler(kit: &mut Kit, materials: &mut Assets<Surface>, id: Hunter) {
    let hide = portrait(materials, 0x472632);
    let shell = portrait(materials, 0x1b1926);
    let bone = portrait(materials, 0xd5af87);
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
        for i in 0..5 {
            let p = vec3(sign * 0.275, 1.15 + 0.108 * i as f32, 0.137);
            let plate = kit.part(&round, &shell, p, Vec3::ONE);
            kit.commands.entity(plate).insert((
                ChildOf(root),
                Transform::from_translation(p)
                    .with_scale(vec3(0.23, 0.17, 0.59))
                    .with_rotation(Quat::from_rotation_x(-0.23 - i as f32 * 0.12)),
            ));
        }
        for i in -1..=1 {
            let fang = kit.part(
                &round,
                &bone,
                vec3(sign * (0.068 + 0.038 * i as f32), 1.342, -0.38),
                vec3(0.043, 0.21, 0.058),
            );
            kit.commands.entity(fang).insert(ChildOf(root));
        }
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
            if arm {
                let shoulder = kit.part(&round, &shell, Vec3::ZERO, vec3(0.341, 0.396, 0.316));
                kit.commands.entity(shoulder).insert(ChildOf(joint));
            }
            let limb = kit.part(
                &round,
                &hide,
                vec3(0., -len * 0.42, 0.),
                vec3(0.24, len, 0.26),
            );
            kit.commands.entity(limb).insert(ChildOf(joint));
            let wrist = kit
                .commands
                .spawn((
                    Transform::from_xyz(0., -len, 0.),
                    Visibility::default(),
                    ChildOf(joint),
                ))
                .id();
            if arm {
                kit.commands
                    .entity(wrist)
                    .insert((HunterPart::Claw, HunterId(id)));
            }
            let tip = kit.part(&round, &shell, vec3(0., 0., -0.07), vec3(0.25, 0.23, 0.34));
            kit.commands.entity(tip).insert(ChildOf(wrist));
            if arm {
                for finger in -1..=1 {
                    let claw = kit.part(
                        &round,
                        &bone,
                        vec3(finger as f32 * 0.075, -0.144, -0.18),
                        vec3(0.046, 0.28, 0.055),
                    );
                    kit.commands.entity(claw).insert(ChildOf(wrist));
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
                    0.18 + 2.35 * (1. - enemy.windup as f32 / simulation::WINDUP as f32).sqrt()
                } else if enemy.recovery > 40 {
                    0.18 + 1.2 * (enemy.recovery - 40) as f32 / 24.
                } else {
                    0.18 - sign * stride
                };
                transform.rotation = Quat::from_rotation_x(angle);
            }
            HunterPart::Claw => {
                transform.rotation =
                    Quat::from_rotation_x(if enemy.windup > 0 { -0.65 } else { 0.2 });
            }
            HunterPart::Leg(sign) => transform.rotation = Quat::from_rotation_x(sign * stride),
        }
    }
}
