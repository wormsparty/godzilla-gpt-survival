//! Fixed-step rules for the pumping station. Positions lie in the XZ plane.
pub mod level;

use glam::{Vec2, Vec3};
use level::{Kind, solids};
use std::collections::BTreeMap;

pub const HZ: u32 = 64;
pub const RADIUS: f32 = 0.34;
pub const LOCAL: PlayerId = PlayerId(0);
pub const SPAWN: Vec2 = Vec2::new(0., 2.5);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlayerId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Offline,
    Powered,
    Pumping,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub direction: Vec2,
    pub running: bool,
    pub aiming: bool,
    pub interact: bool,
}

pub struct Command {
    pub player: PlayerId,
    pub tick: u64,
    pub input: Input,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Activation {
    pub player: PlayerId,
    pub panel: Stage,
}

pub struct Session {
    positions: BTreeMap<PlayerId, Vec2>,
    pub tick: u64,
    pub stage: Stage,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            positions: BTreeMap::from([(LOCAL, SPAWN)]),
            tick: 0,
            stage: Stage::Offline,
        }
    }
}

impl Session {
    pub fn position(&self, player: PlayerId) -> Vec2 {
        self.positions[&player]
    }

    pub fn in_reach(&self, player: PlayerId) -> bool {
        let Some(&pos) = self.positions.get(&player) else {
            return false;
        };
        solids(self.stage).any(|b| {
            let front = b.center + Vec3::Z * b.size.z * 0.5;
            b.kind == Kind::Panel(self.stage)
                && pos.y >= front.z
                && pos.distance(Vec2::new(front.x, front.z)) <= 1.65
        })
    }

    /// Accept at most one command per player. Player ID breaks ties after all moves.
    pub fn advance(&mut self, commands: &[Command]) -> Option<Activation> {
        let command = |id| {
            commands
                .iter()
                .find(|c| c.tick == self.tick && c.player == id)
        };
        for (&id, pos) in &mut self.positions {
            let Some(cmd) = command(id) else {
                continue;
            };
            let input = cmd.input;
            let speed = if input.aiming {
                1.35
            } else if input.running {
                5.
            } else {
                2.8
            };
            let delta = input.direction.clamp_length_max(1.) * (speed / HZ as f32);
            slide(pos, delta, self.stage);
        }
        let winner = self
            .positions
            .keys()
            .copied()
            .find(|&id| command(id).is_some_and(|c| c.input.interact) && self.in_reach(id));
        self.tick += 1;
        let player = winner?;
        let panel = self.stage;
        self.stage = match panel {
            Stage::Offline => Stage::Powered,
            Stage::Powered => Stage::Pumping,
            Stage::Pumping => return None,
        };
        Some(Activation { player, panel })
    }
}

// Each fixed step is shorter than a radius, even when sprinting.
// Resolve each axis separately so hitting a wall preserves tangential motion.
fn slide(pos: &mut Vec2, delta: Vec2, stage: Stage) {
    for axis in 0..2 {
        if delta[axis] == 0. {
            continue;
        }
        let mut next = pos[axis] + delta[axis];
        for b in solids(stage) {
            let half = b.size * 0.5;
            if b.center.y - half.y >= 1.85 || b.center.y + half.y <= 0. {
                continue;
            }
            let center = Vec2::new(b.center.x, b.center.z);
            let ext = Vec2::new(half.x, half.z) + RADIUS;
            let other = 1 - axis;
            if (pos[other] - center[other]).abs() >= ext[other] - 1e-5 {
                continue;
            }
            if delta[axis] > 0. && pos[axis] <= center[axis] {
                next = next.min(center[axis] - ext[axis]);
            } else if delta[axis] < 0. && pos[axis] >= center[axis] {
                next = next.max(center[axis] + ext[axis]);
            }
        }
        pos[axis] = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(s: &mut Session, dir: Vec2, ticks: u32) {
        for _ in 0..ticks {
            s.advance(&[Command {
                player: LOCAL,
                tick: s.tick,
                input: Input {
                    direction: dir,
                    running: true,
                    ..Input::default()
                },
            }]);
        }
    }

    fn use_panel(player: PlayerId, tick: u64) -> Command {
        Command {
            player,
            tick,
            input: Input {
                interact: true,
                ..Input::default()
            },
        }
    }

    #[test]
    fn entire_route_and_return() {
        let mut s = Session::default();
        assert_eq!(s.advance(&[use_panel(LOCAL, 0)]), None);
        walk(&mut s, Vec2::NEG_Y, 120);
        assert!((s.position(LOCAL).y + 4.56).abs() < 0.001);
        walk(&mut s, Vec2::Y, 12);
        walk(&mut s, Vec2::X, 31);
        s.advance(&[use_panel(LOCAL, s.tick)]).unwrap();
        assert_eq!(s.stage, Stage::Powered);
        assert_eq!(s.advance(&[use_panel(LOCAL, s.tick)]), None);
        walk(&mut s, Vec2::NEG_X, 31);
        walk(&mut s, Vec2::NEG_Y, 200);
        assert!(s.position(LOCAL).y < -18.);
        s.advance(&[use_panel(LOCAL, s.tick)]).unwrap();
        assert_eq!(s.stage, Stage::Pumping);
        assert_eq!(s.advance(&[use_panel(LOCAL, s.tick)]), None);
        walk(&mut s, Vec2::Y, 290);
        assert!(s.position(LOCAL).y > 4.);
    }

    #[test]
    fn simultaneous_activation_has_one_winner_and_stale_input_is_ignored() {
        let mut s = Session::default();
        let other = PlayerId(1);
        for id in [LOCAL, other] {
            s.positions.insert(id, Vec2::new(2.4, -3.5));
        }
        assert_eq!(s.advance(&[use_panel(other, 1), use_panel(LOCAL, 9)]), None);
        assert_eq!(
            s.advance(&[use_panel(other, 1), use_panel(LOCAL, 1)]),
            Some(Activation {
                player: LOCAL,
                panel: Stage::Offline
            })
        );
        s.positions.insert(other, Vec2::new(0., -18.));
        assert_eq!(s.advance(&[use_panel(other, 1)]), None);
        assert_eq!(s.stage, Stage::Powered);
    }

    #[test]
    fn sprinting_diagonally_slides_along_the_pump() {
        let mut s = Session::default();
        walk(&mut s, Vec2::new(-1., -1.), 72);
        let pos = s.position(LOCAL);
        assert!((pos.x + 1.66).abs() < 0.001);
        assert!(pos.y < -1.);
    }
}
