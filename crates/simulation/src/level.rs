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
    MarketDoor,
    Shutter,
    Grille,
    FloodDoor,
    StationDoor,
    LockDoor,
    QuayDoor,
    CabinDoor,
    Stall,
    Shelter(u8),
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
    block(Wall, [-5.2, 2., -2.], [0.4, 4., 6.]),
    block(LockDoor, [-5.2, 2., 3.], [0.4, 4., 4.]),
    block(Wall, [5.2, 2., 1.5], [0.4, 4., 7.]),
    block(StationDoor, [5.2, 2., -3.5], [0.4, 4., 3.]),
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
    block(MarketDoor, [0., 1.75, -119.], [8., 3.5, 0.3]),
    // From the bridge head, the market lies north and the return quay runs south.
    block(Floor, [5., -0.1, -124.5], [26., 0.2, 11.]),
    block(Wall, [-6., 2., -119.], [4., 4., 0.4]),
    block(Wall, [7., 2., -119.], [6., 4., 0.4]),
    block(Grille, [14., 2., -119.], [8., 4., 0.4]),
    block(Wall, [13., 3., -130.], [10., 6., 0.4]),
    block(Floor, [0., -0.1, -154.], [16., 0.2, 48.]),
    block(Wall, [-8.2, 4., -148.5], [0.4, 8., 59.]),
    block(Rail, [8.1, 1., -154.], [0.2, 2., 48.]),
    block(Ceiling, [-6., 3.6, -154.], [4., 0.2, 48.]),
    block(Shutter, [0., 2., -178.], [16., 4., 0.4]),
    // Fish market. Back aisles behind the counters hold two guarded supplies.
    block(Floor, [0., -0.1, -207.], [28., 0.2, 58.]),
    block(Ceiling, [0., 7.1, -207.], [28., 0.2, 58.]),
    block(Wall, [-11., 3.5, -178.], [6., 7., 0.4]),
    block(Wall, [11., 3.5, -178.], [6., 7., 0.4]),
    block(Wall, [-14.2, 3.5, -207.], [0.4, 7., 58.]),
    block(Wall, [14.2, 3.5, -207.], [0.4, 7., 58.]),
    block(Wall, [0., 3.5, -236.2], [28., 7., 0.4]),
    block(Stall, [-5., 1., -189.], [18., 2., 3.]),
    block(Stall, [5., 1., -204.], [18., 2., 3.]),
    block(Stall, [-5., 1., -219.], [18., 2., 3.]),
    block(Crate, [0., 1.3, -196.], [12., 2.6, 2.]),
    block(Crate, [0., 1.3, -211.], [12., 2.6, 2.]),
    block(Panel(Stage::Market), [0., 1., -235.6], [1., 2., 0.4]),
    // Return through the loading docks to the original control room.
    block(Floor, [14., -0.1, -60.5], [8., 0.2, 117.]),
    block(Rail, [18.1, 0.6, -66.], [0.2, 1.2, 128.]),
    block(Rail, [9.9, 0.6, -62.], [0.2, 1.2, 114.]),
    block(Crate, [12., 1.3, -100.], [4., 2.6, 6.]),
    block(Crate, [16., 1.3, -79.], [4., 2.6, 6.]),
    block(Crate, [12., 1.3, -56.], [4., 2.6, 6.]),
    block(Ceiling, [14., 4., -37.], [8., 0.2, 10.]),
    block(FloodDoor, [14., 2., -32.], [8., 4., 0.4]),
    block(Floor, [7.5, -0.1, -3.5], [5., 0.2, 3.]),
    block(Wall, [7.5, 2., -5.], [5., 4., 0.4]),
    block(Wall, [11.5, 2., -2.], [13., 4., 0.4]),
    // The lock console is reached through the west door of the station.
    block(Floor, [-8.5, -0.1, 3.], [7., 0.2, 4.]),
    block(Wall, [-8.5, 2., 1.], [7., 4., 0.4]),
    block(Wall, [-17.5, 2., 5.2], [25., 4., 0.4]),
    block(Floor, [-21., -0.1, -27.5], [18., 0.2, 65.]),
    block(Rail, [-11.9, 0.6, -29.5], [0.2, 1.2, 61.]),
    block(Rail, [-30.1, 0.6, -27.5], [0.2, 1.2, 65.]),
    block(Panel(Stage::Station), [-15., 1., -0.6], [1., 2., 0.4]),
    block(QuayDoor, [-21., 2., -3.], [18., 4., 0.4]),
    block(Shelter(0), [-15., 3.5, -11.], [6., 0.3, 12.]),
    block(Shelter(1), [-27., 3.5, -25.], [6., 0.3, 12.]),
    block(Shelter(2), [-15., 3.5, -39.], [6., 0.3, 12.]),
    block(Ceiling, [-21., 5., -57.], [18., 0.3, 6.]),
    block(CabinDoor, [-21., 2.5, -60.], [18., 5., 0.4]),
    // The rear of the cabin is above the high water line.
    block(Floor, [-21., -0.1, -68.], [18., 0.2, 16.]),
    block(Rail, [-30.1, 0.5, -68.], [0.2, 1., 16.]),
    block(Rail, [-11.9, 0.5, -68.], [0.2, 1., 16.]),
    block(Rail, [-21., 0.5, -76.1], [18., 1., 0.2]),
    block(Ceiling, [-21., 5., -63.], [18., 0.3, 6.]),
    block(Panel(Stage::Cabin), [-21., 1., -75.6], [1., 2., 0.4]),
    block(Resonator, [-25., 0.65, -73.], [1., 1.3, 0.9]),
    block(Resonator, [-17., 0.65, -73.], [1., 1.3, 0.9]),
];

pub fn at_resonator(pos: Vec2) -> bool {
    Vec2::new((pos.x + 21.).abs(), pos.y).distance(Vec2::new(4., -73.)) <= 2.
}

// Two sloping approaches to the raised east gallery.
pub fn elevation(pos: Vec2) -> f32 {
    let ramp = (pos.y + 178.).min(-130. - pos.y) * 0.2;
    ramp.min((pos.x - 2.) * 0.55).clamp(0., 1.1)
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
            MarketDoor => stage < Stage::Cleared,
            Shutter => stage >= Stage::CanalReady,
            Grille => stage < Stage::Unlocked,
            FloodDoor | StationDoor => stage < Stage::Return,
            LockDoor => stage < Stage::Station || stage == Stage::Quay,
            QuayDoor => stage < Stage::Quay,
            Shelter(_) => stage <= Stage::Quay,
            CabinDoor => !matches!(stage, Stage::DockClear | Stage::Cabin),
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
    Fishery,
    Stores,
    Wharf,
    Gantry,
}

pub const CACHES: [Cache; 9] = [
    Cache::Workshop,
    Cache::Alley,
    Cache::Turbines,
    Cache::Intake,
    Cache::Bridge,
    Cache::Fishery,
    Cache::Stores,
    Cache::Wharf,
    Cache::Gantry,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    Kit,
    Rounds(u8),
}

impl Cache {
    pub fn supply(self) -> Supply {
        match self {
            Self::Alley | Self::Intake | Self::Stores => Supply::Kit,
            Self::Workshop | Self::Turbines | Self::Fishery => Supply::Rounds(3),
            Self::Bridge | Self::Wharf | Self::Gantry => Supply::Rounds(2),
        }
    }

    pub fn position(self) -> Vec2 {
        match self {
            Self::Fishery => Vec2::new(2., -200.),
            Self::Stores => Vec2::new(-2., -215.),
            Self::Wharf => Vec2::new(16.8, -58.),
            Self::Gantry => Vec2::new(-28., -48.),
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
    Vec3::new(pos.x, 1.15 + elevation(pos), pos.y)
}
