use crate::Stage;
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wall,
    Floor,
    Ceiling,
    Gate,
    Pump,
    Pipe,
    Beam,
    Crate,
    Panel(Stage),
}

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub kind: Kind,
    pub center: Vec3,
    pub size: Vec3,
}

const fn block(kind: Kind, center: [f32; 3], size: [f32; 3]) -> Block {
    Block {
        kind,
        center: Vec3::from_array(center),
        size: Vec3::from_array(size),
    }
}

use Kind::*;

// Metres, Y up. The south face of each panel looks towards the spawn point.
pub const BLOCKS: &[Block] = &[
    block(Floor, [0., -0.1, -7.], [10., 0.2, 24.]),
    block(Ceiling, [0., 4.1, 0.], [10., 0.2, 10.]),
    block(Wall, [0., 2., 5.2], [10.8, 4., 0.4]),
    block(Wall, [-5.2, 2., 0.], [0.4, 4., 10.]),
    block(Wall, [5.2, 2., 0.], [0.4, 4., 10.]),
    block(Wall, [-3.6, 2., -5.], [4.2, 4., 0.4]),
    block(Wall, [3.45, 2., -5.], [3.9, 4., 0.4]),
    block(Wall, [0., 3.5, -5.], [3., 1., 0.4]),
    block(Gate, [0., 1.5, -5.], [3., 3., 0.2]),
    block(Panel(Stage::Offline), [2.4, 1., -4.6], [1., 2., 0.4]),
    block(Pump, [-3., 0.9, -0.3], [2., 1.8, 3.]),
    block(Pipe, [-3.38, 2.9, -0.3], [0.5, 2.2, 0.5]),
    block(Pipe, [-2.62, 2.9, -0.3], [0.5, 2.2, 0.5]),
    block(Beam, [0., 3.83, -3.], [10., 0.34, 0.3]),
    block(Beam, [0., 3.83, 2.5], [10., 0.34, 0.3]),
    block(Crate, [4., 0.7, 1.3], [2., 1.4, 1.6]),
    // Covered service passage, with entrances at both ends of the alley.
    block(Floor, [-5.25, -0.1, -12.1], [0.5, 0.2, 13.8]),
    block(Ceiling, [-4., 3.1, -12.1], [3., 0.2, 13.8]),
    block(Wall, [-5.7, 3., -12.1], [0.4, 6., 14.2]),
    block(Wall, [-2.7, 5., -11.55], [0.4, 10., 7.5]),
    block(Wall, [2.7, 4., -12.1], [0.4, 8., 13.8]),
    block(Wall, [-1.4, 3., -19.2], [8.6, 6., 0.4]),
    block(Crate, [-1.5, 0.8, -9.], [2., 1.6, 2.]),
    block(Crate, [1.5, 1.1, -14.], [2., 2.2, 2.]),
    block(Panel(Stage::Powered), [0., 1., -18.8], [1., 2., 0.4]),
];

pub fn solids(stage: Stage) -> impl Iterator<Item = &'static Block> {
    BLOCKS
        .iter()
        .filter(move |b| b.kind != Gate || stage == Stage::Offline)
}

use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Cache {
    Workshop,
    Alley,
}

pub const CACHES: [Cache; 2] = [Cache::Workshop, Cache::Alley];

impl Cache {
    pub fn position(self) -> Vec2 {
        match self {
            Self::Workshop => Vec2::new(4.25, -2.1),
            Self::Alley => Vec2::new(1.9, -11.45),
        }
    }
}

// Ray parameters at entry and exit, including rays parallel to a face.
pub(crate) fn intersection(origin: Vec3, dir: Vec3, center: Vec3, ext: Vec3) -> Option<f32> {
    let offset = center - origin;
    let mut near = 0.0_f32;
    let mut far = f32::INFINITY;
    for i in 0..3 {
        if dir[i].abs() < 1e-6 {
            if offset[i].abs() > ext[i] {
                return None;
            }
        } else {
            let a = (offset[i] - ext[i]) / dir[i];
            let b = (offset[i] + ext[i]) / dir[i];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
    }
    (near <= far).then_some(near)
}

pub(crate) fn clear(stage: Stage, from: Vec3, to: Vec3, padding: f32) -> bool {
    solids(stage).all(|b| {
        intersection(from, to - from, b.center, b.size * 0.5 + padding).is_none_or(|t| t > 1.)
    })
}

pub(crate) fn chest(pos: Vec2) -> Vec3 {
    Vec3::new(pos.x, 1.15, pos.y)
}
