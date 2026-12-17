//! The same green route runs through the stalls in both directions.
use super::{Kit, Paint, canal::Motion, glow, paint};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};
use simulation::level::elevation;

fn trail(kit: &mut Kit, color: &Paint, path: &[(f32, f32)]) {
    for pair in path.windows(2) {
        let a = vec3(pair[0].0, 0.016, pair[0].1);
        let b = vec3(pair[1].0, 0.016, pair[1].1);
        kit.slab(
            color,
            a.midpoint(b),
            (a - b).abs() + vec3(0.085, 0.018, 0.085),
        );
    }
}

pub(super) fn stall(kit: &mut Kit, materials: &mut Assets<StandardMaterial>, p: Vec3, size: Vec3) {
    let wood = paint(materials, 0x684944);
    let canvas = paint(materials, if p.x < 0. { 0xac4636 } else { 0x1c726e });
    let linen = paint(materials, 0xf4cc90);
    let ice = paint(materials, 0xadc5c0);
    kit.slab(&wood, p, size);
    kit.slab(&ice, p + Vec3::Y, vec3(18.1, 0.12, 3.1));
    for i in 0..18 {
        let q = p + Vec3::X * (i as f32 - 8.5);
        let mat = if i % 2 == 0 { &canvas } else { &linen };
        kit.slab(mat, q + Vec3::Y * 2.65, vec3(1., 0.18, 4.));
        for side in [-1., 1.] {
            kit.slab(mat, q + vec3(0., 2.4, side * 1.96), vec3(1., 0.48, 0.09));
        }
        if i % 3 == 0 {
            kit.slab(&wood, q + Vec3::Y * 1.8, vec3(0.09, 1.8, 0.09));
        } else {
            kit.slab(&canvas, q + Vec3::Y * 1.2, vec3(0.89, 0.3, 1.9));
            for j in -1..=1 {
                kit.part(
                    &kit.round.clone(),
                    &ice,
                    q + vec3(j as f32 * 0.23, 1.38, 0.),
                    vec3(0.2, 0.15, 1.2),
                );
            }
        }
    }
}

pub(super) fn shelter(
    kit: &mut Kit,
    materials: &mut Assets<StandardMaterial>,
    p: Vec3,
    size: Vec3,
    index: u8,
) {
    let roof = paint(materials, 0x42626a);
    let steel = paint(materials, 0xd69a44);
    let root = kit
        .commands
        .spawn((
            Transform::from_translation(p),
            Visibility::default(),
            Motion::Shelter(index, p),
        ))
        .id();
    let slab = kit.slab(&roof, Vec3::ZERO, size);
    kit.commands.entity(slab).insert(ChildOf(root));
    for z in [-5.8, 0., 5.8] {
        let rib = kit.slab(&steel, vec3(0., -0.16, z), vec3(6., 0.22, 0.2));
        let post = kit.slab(
            &steel,
            vec3(if index == 1 { -2.95 } else { 2.95 }, -1.75, z),
            vec3(0.15, 3.5, 0.15),
        );
        kit.commands.entity(root).add_children(&[rib, post]);
    }
}

// Join the transverse ramp and both ends without overlapping faces.
fn gallery() -> Mesh {
    let mut vertices = Vec::new();
    for quad in [
        [(2., -130.), (2., -178.), (4., -172.5), (4., -135.5)],
        [(4., -135.5), (4., -172.5), (8., -172.5), (8., -135.5)],
        [(2., -130.), (4., -135.5), (8., -135.5), (8., -130.)],
        [(4., -172.5), (2., -178.), (8., -178.), (8., -172.5)],
    ] {
        for i in [0, 2, 1, 0, 3, 2] {
            let (x, z) = quad[i];
            vertices.push([x, elevation(vec2(x, z)) + 0.003, z]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.compute_flat_normals();
    mesh
}

pub(super) fn build(
    kit: &mut Kit,
    materials: &mut Assets<StandardMaterial>,
    meshes: &mut Assets<Mesh>,
) {
    let jade = glow(materials, 0.07, 2.7, 1.45);
    let orange = glow(materials, 4., 1.2, 0.045);
    let ivory = glow(materials, 3.5, 3.1, 2.2);
    let metal = paint(materials, 0x1c313c);
    let zinc = paint(materials, 0x607b86);
    let rust = paint(materials, 0xc86732);
    let sea = paint(materials, 0x1c4851);
    let cool = Color::srgb_u8(164, 220, 243);
    let warm = Color::srgb_u8(255, 201, 138);
    let slope = meshes.add(gallery());
    kit.part(&slope, &zinc, Vec3::ZERO, Vec3::ONE);
    for x in [4., 7.88] {
        kit.slab(&orange, vec3(x, 1.13, -152.5), vec3(0.09, 0.03, 21.));
    }
    for z in [-163., -142.] {
        kit.slab(&orange, vec3(6., 1.13, z), vec3(4., 0.03, 0.08));
    }
    for i in 0..8 {
        let z = -133. - 6. * i as f32;
        kit.slab(&metal, vec3(-7.91, 1.8, z), vec3(0.18, 3.6, 0.24));
        kit.slab(&metal, vec3(-6., 3.36, z), vec3(4., 0.28, 0.24));
        kit.slab(&ivory, vec3(-6., 3.18, z), vec3(2.2, 0.09, 0.17));
        kit.light(vec3(-6., 2.94, z), cool, 42000.);
        let y = elevation(vec2(6., z));
        kit.slab(&metal, vec3(7.9, y + 0.55, z), vec3(0.1, 1.1, 0.18));
    }
    trail(
        kit,
        &jade,
        &[
            (-2.55, -119.),
            (-2.55, -125.),
            (-6., -125.),
            (-6., -183.),
            (9., -183.),
            (9., -193.),
            (-9., -193.),
            (-9., -208.),
            (9., -208.),
            (9., -228.),
            (0., -228.),
            (0., -234.9),
        ],
    );
    for i in 0..8 {
        let z = -181. - 7.5 * i as f32;
        kit.slab(&metal, vec3(0., 6.6, z), vec3(28., 0.56, 0.31));
        for x in [-9., 0., 9.] {
            kit.slab(&metal, vec3(x, 5.65, z), vec3(0.062, 1.9, 0.062));
            kit.slab(&ivory, vec3(x, 4.68, z), vec3(3., 0.1, 0.25));
            kit.light(vec3(x, 4.42, z), if x == 0. { warm } else { cool }, 140000.);
        }
        for x in [-13.92, 13.92] {
            kit.slab(&metal, vec3(x, 3.5, z), vec3(0.17, 7., 0.3));
            kit.slab(&zinc, vec3(x, 4.6, z - 3.), vec3(0.18, 2.7, 5.4));
        }
    }
    for (x, z, mat) in [(2., -200., &orange), (-2., -215., &jade)] {
        kit.slab(mat, vec3(x, 3.25, z), vec3(1.7, 0.12, 0.28));
        kit.slab(&metal, vec3(x, 5.16, z), vec3(0.08, 3.8, 0.08));
        kit.light(vec3(x, 3., z), warm, 48000.);
    }
    // Return quay, loading bays and lock entrance.
    trail(
        kit,
        &jade,
        &[
            (-6., -125.),
            (16., -125.),
            (16., -90.),
            (12., -90.),
            (12., -67.),
            (16., -67.),
            (16., -3.5),
            (5., -3.5),
        ],
    );
    kit.slab(&jade, vec3(14., 4., -119.), vec3(8., 0.18, 0.44));
    kit.slab(&jade, vec3(5., 3.5, -3.5), vec3(0.18, 0.14, 3.));
    kit.slab(&jade, vec3(-5., 3.5, 3.), vec3(0.18, 0.14, 4.));
    kit.slab(&sea, vec3(0., -3.25, -31.), vec3(116., 0.2, 75.));
    kit.slab(&sea, vec3(0., -3.25, -175.), vec3(116., 0.2, 32.));
    for i in 0..12 {
        let z = -115. + 9.8 * i as f32;
        kit.slab(&metal, vec3(18., 2.2, z), vec3(0.16, 4.4, 0.16));
        kit.slab(&ivory, vec3(17.2, 4.3, z), vec3(1.8, 0.12, 0.28));
        kit.light(vec3(17., 4., z), cool, 84000.);
        kit.slab(&metal, vec3(14., 0.004, z), vec3(8., 0.008, 0.15));
        kit.slab(&rust, vec3(10., 0.72, z), vec3(0.16, 1.44, 0.31));
    }
    // Window rows and freight shutters on the far bank give the canal a scale.
    for i in 0..10 {
        let z = -112. + i as f32 * 11.5;
        let height = if i % 3 == 0 { 10. } else { 6. };
        kit.slab(
            &zinc,
            vec3(24., height / 2. - 3., z),
            vec3(6., height, 11.4),
        );
        kit.slab(&metal, vec3(20.95, 0.5, z), vec3(0.14, 3.6, 7.));
        for j in 0..5 {
            kit.slab(
                &zinc,
                vec3(20.86, 0.2 + j as f32 * 0.43, z),
                vec3(0.06, 0.05, 6.8),
            );
        }
        kit.slab(&rust, vec3(20.7, 2.56, z), vec3(0.95, 0.16, 7.6));
        if height > 6. {
            for j in -2..=2 {
                kit.slab(
                    if j == 1 { &ivory } else { &metal },
                    vec3(20.96, 4.5, z + j as f32 * 1.85),
                    vec3(0.11, 1.3, 1.48),
                );
            }
        }
    }
    trail(kit, &jade, &[(-5., 3.), (-21., 3.), (-21., -60.)]);
    for x in [-29.85, -25.] {
        kit.slab(&orange, vec3(x, 0.024, -41.), vec3(0.09, 0.025, 14.));
    }
    for z in [-48., -34.] {
        kit.slab(&orange, vec3(-27.5, 0.024, z), vec3(5., 0.025, 0.09));
    }
    for x in [-29., -13.] {
        for z in [-10., -25., -40., -55.] {
            kit.light(vec3(x, 2.8, z), cool, 45000.);
        }
    }
    for i in 0..8 {
        let z = 1. - 8. * i as f32;
        kit.slab(&metal, vec3(-21., 0.005, z), vec3(18., 0.01, 0.1));
        for x in [-29.96, -12.04] {
            kit.slab(&ivory, vec3(x, 1.2, z), vec3(0.1, 0.15, 1.2));
        }
    }
    // Steel gantries and flood marks frame the last arena.
    for z in [-54., -60., -66., -76.] {
        let height = if z == -76. { 9. } else { 5. };
        for x in [-29.88, -12.12] {
            kit.slab(&rust, vec3(x, height / 2., z), vec3(0.24, height, 0.44));
            kit.slab(&ivory, vec3(x, 3.1, z + 0.24), vec3(0.2, 2.1, 0.08));
            kit.light(vec3(x, 3., z + 0.6), warm, 86000.);
        }
        kit.slab(&rust, vec3(-21., height, z), vec3(18., 0.46, 0.53));
        kit.slab(&jade, vec3(-21., height - 0.29, z), vec3(17., 0.1, 0.32));
    }
    kit.slab(&orange, vec3(-21., 0.02, -66.), vec3(18., 0.018, 0.12));
    kit.slab(&orange, vec3(-21., 0.02, -68.), vec3(0.09, 0.018, 16.));
    for x in [-33., -9.] {
        kit.slab(&metal, vec3(x, -0.9, -83.), vec3(2., 4.2, 42.));
        for i in 0..8 {
            kit.slab(
                &rust,
                vec3(x, 1.6, -69. - 4. * i as f32),
                vec3(2.5, 1., 0.46),
            );
        }
    }
}
