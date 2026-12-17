use crate::Stage;
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wall,
    Floor,
    Ceiling,
    Gate,
    ServiceDoor,
    BridgeDoor,
    Span,
    Barrier,
    CabinDoor,
    Rail,
    Resonator,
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

pub const HALL_EXIT: f32 = -66.;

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
    block(Wall, [0.6, 3., -19.2], [4.6, 6., 0.4]),
    block(ServiceDoor, [-3.6, 2., -19.2], [3.8, 4., 0.4]),
    block(Crate, [-1.5, 0.8, -9.], [2., 1.6, 2.]),
    block(Crate, [1.5, 1.1, -14.], [2., 2.2, 2.]),
    block(Panel(Stage::Powered), [0., 1., -18.8], [1., 2., 0.4]),
    // Alternating banks in the turbine hall.
    block(Floor, [0., -0.1, -42.], [16., 0.2, 46.]),
    block(Wall, [-6.75, 3., -19.2], [2.5, 6., 0.4]),
    block(Wall, [5.45, 3., -19.2], [5.1, 6., 0.4]),
    block(Wall, [-8.2, 3., -42.], [0.4, 6., 46.]),
    block(Wall, [8.2, 3., -42.], [0.4, 6., 46.]),
    block(Ceiling, [0., 6.1, -42.], [16., 0.2, 46.]),
    block(Pump, [-2., 1.5, -27.], [12., 3., 4.]),
    block(Pump, [2., 1.5, -41.], [12., 3., 4.]),
    block(Pump, [-2., 1.5, -55.], [12., 3., 4.]),
    // Cover between the quiet lanes and the guarded supplies.
    block(Crate, [0., 1.1, -34.], [7., 2.2, 1.8]),
    block(Crate, [0., 1.1, -48.], [7., 2.2, 1.8]),
    block(Wall, [-5., 3., -65.], [6., 6., 0.4]),
    block(Wall, [5., 3., -65.], [6., 6., 0.4]),
    block(BridgeDoor, [0., 2., -65.], [4., 4., 0.4]),
    // The rear span falls away. A torn lip blocks the drop.
    block(Span, [0., -0.15, -67.], [8., 0.3, 4.]),
    block(Barrier, [0., 0.48, -69.], [8., 0.96, 0.3]),
    block(Floor, [0., -0.15, -94.], [8., 0.3, 50.]),
    block(Rail, [-4.1, 0.45, -92.], [0.2, 0.9, 54.]),
    block(Rail, [4.1, 0.45, -92.], [0.2, 0.9, 54.]),
    block(Ceiling, [-2.5, 3.4, -92.], [3., 0.2, 30.]),
    block(Ceiling, [0., 3.4, -113.], [8., 0.2, 12.]),
    block(CabinDoor, [0., 1.75, -119.], [8., 3.5, 0.3]),
    block(Wall, [-5., 1.75, -119.], [2., 3.5, 0.3]),
    block(Wall, [5., 1.75, -119.], [2., 3.5, 0.3]),
    block(Floor, [0., -0.1, -124.5], [12., 0.2, 11.]),
    block(Rail, [-6.1, 0.5, -124.5], [0.2, 1., 11.]),
    block(Rail, [6.1, 0.5, -124.5], [0.2, 1., 11.]),
    block(Rail, [0., 0.5, -130.1], [12., 1., 0.2]),
    block(Panel(Stage::Cabin), [0., 1., -129.6], [1., 2., 0.4]),
    block(Resonator, [-4., 0.65, -128.], [1., 1.3, 0.9]),
    block(Resonator, [4., 0.65, -128.], [1., 1.3, 0.9]),
];

pub fn at_resonator(pos: Vec2) -> bool {
    Vec2::new(pos.x.abs(), pos.y).distance(Vec2::new(4., -128.)) <= 2.
}

impl Kind {
    pub fn present(self, stage: Stage) -> bool {
        match self {
            Gate => stage == Stage::Offline,
            ServiceDoor => matches!(stage, Stage::Offline | Stage::Powered),
            BridgeDoor => stage != Stage::Pumping,
            Span => matches!(
                stage,
                Stage::Offline | Stage::Powered | Stage::Pumping | Stage::Approach
            ),
            Barrier => !Span.present(stage),
            CabinDoor => !matches!(stage, Stage::Cleared | Stage::Cabin),
            _ => true,
        }
    }
}

pub fn solids(stage: Stage) -> impl Iterator<Item = &'static Block> {
    BLOCKS.iter().filter(move |b| b.kind.present(stage))
}

use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Cache {
    Workshop,
    Alley,
    Turbines,
    Intake,
    Bridge,
}

pub const CACHES: [Cache; 5] = [
    Cache::Workshop,
    Cache::Alley,
    Cache::Turbines,
    Cache::Intake,
    Cache::Bridge,
];

impl Cache {
    pub fn position(self) -> Vec2 {
        match self {
            Self::Workshop => Vec2::new(4.25, -2.1),
            Self::Bridge => Vec2::new(3.2, -99.),
            Self::Turbines => Vec2::new(0., -37.9),
            Self::Intake => Vec2::new(0., -51.9),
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
