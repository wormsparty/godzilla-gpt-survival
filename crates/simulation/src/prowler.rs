use super::{Event, HZ, Player, PlayerId, RADIUS, Shot, Stage, slide};
use crate::level::{chest, clear, intersection};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const PATROL: [Vec2; 2] = [Vec2::new(0., -10.65), Vec2::new(0., -13.1)];
const WINDUP: u32 = 36;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Behaviour {
    Patrol,
    Investigate,
    Chase,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prowler {
    pub pos: Vec2,
    pub facing: Vec2,
    pub behaviour: Behaviour,
    pub hp: u8,
    pub windup: u32,
    pub recovery: u32,
    goal: Vec2,
    returning: bool,
    memory: u32,
    call_in: u32,
}

impl Default for Prowler {
    fn default() -> Self {
        Self {
            pos: PATROL[1],
            facing: Vec2::Y,
            behaviour: Behaviour::Patrol,
            hp: 5,
            goal: PATROL[0],
            returning: false,
            memory: 0,
            windup: 0,
            recovery: 0,
            call_in: 0,
        }
    }
}

impl Prowler {
    pub(super) fn valid(&self) -> bool {
        self.pos.is_finite()
            && self.facing.is_finite()
            && self.goal.is_finite()
            && self.hp <= 5
            && self.windup <= WINDUP
    }

    pub(super) fn shoot(&mut self, shot: Shot, pos: Vec2, stage: Stage) -> bool {
        if self.hp == 0 || stage != Stage::Powered {
            return false;
        }
        let Some(dir) = shot.direction.try_normalize() else {
            return false;
        };
        let Some(t) = intersection(
            shot.origin,
            dir,
            chest(self.pos) - Vec3::Y * 0.2,
            Vec3::new(0.4, 0.94, 0.4),
        ) else {
            return false;
        };
        let hit = shot.origin + dir * t;
        // Both the reticle and the raised weapon must have a clear shot.
        if !clear(stage, shot.origin, hit, 0.)
            || !clear(stage, chest(pos) + Vec3::Y * 0.24, hit, 0.)
        {
            return false;
        }
        self.hp -= 1;
        if self.hp == 0 {
            self.windup = 0;
        }
        true
    }

    pub(super) fn step(
        &mut self,
        players: &mut BTreeMap<PlayerId, Player>,
        noise: Option<Vec2>,
        events: &mut Vec<Event>,
    ) {
        if self.hp == 0 {
            return;
        }
        if self.windup > 0 {
            self.windup -= 1;
            if self.windup == 0 {
                self.recovery = HZ;
                for (&id, p) in players.iter_mut() {
                    let delta = p.pos - self.pos;
                    if p.hp > 0
                        && delta.length() < 1.6
                        && delta.dot(self.facing) >= 0.
                        && visible(self.pos, p.pos)
                    {
                        p.hp = p.hp.saturating_sub(35);
                        events.push(Event::Hurt(id));
                    }
                }
            }
            return;
        }
        self.recovery = self.recovery.saturating_sub(1);
        self.call_in = self.call_in.saturating_sub(1);
        let range = if self.behaviour == Behaviour::Patrol {
            3.6
        } else {
            7.
        };
        let target = players
            .values()
            .filter(|p| p.hp > 0 && self.pos.distance(p.pos) <= range && visible(self.pos, p.pos))
            .min_by(|a, b| {
                self.pos
                    .distance_squared(a.pos)
                    .total_cmp(&self.pos.distance_squared(b.pos))
            });
        let previous = self.behaviour;
        if let Some(p) = target {
            self.behaviour = Behaviour::Chase;
            self.goal = p.pos;
            self.memory = 3 * HZ;
        } else if let Some(point) = noise {
            self.behaviour = Behaviour::Investigate;
            self.goal = point;
            self.memory = 4 * HZ;
        } else if self.memory > 0 {
            self.memory -= 1;
            self.behaviour = Behaviour::Investigate;
        } else {
            self.behaviour = Behaviour::Patrol;
            if self.pos.distance(PATROL[self.returning as usize]) < 0.08 {
                self.returning = !self.returning;
            }
            self.goal = PATROL[self.returning as usize];
        }
        if self.call_in == 0 || self.behaviour != previous {
            events.push(Event::Growl);
            self.call_in = 3 * HZ;
        }
        let distance = self.pos.distance(self.goal);
        if distance > 0.01 {
            self.facing = (waypoint(self.pos, self.goal) - self.pos).normalize_or_zero();
        }
        if target.is_some() && distance < 1.15 && self.recovery == 0 {
            self.windup = WINDUP;
            events.push(Event::Swipe);
            return;
        }
        if self.recovery > HZ / 2 || distance < 0.05 || (target.is_some() && distance < 0.85) {
            return;
        }
        let speed = match self.behaviour {
            Behaviour::Patrol => 0.9,
            Behaviour::Investigate => 1.9,
            Behaviour::Chase => 3.2,
        };
        slide(
            &mut self.pos,
            self.facing * (speed / HZ as f32),
            Stage::Powered,
        );
    }
}

fn visible(a: Vec2, b: Vec2) -> bool {
    clear(Stage::Powered, chest(a), chest(b), 0.)
}

// Visibility graph around the two crates, passage entrances and doorway.
// Search backwards from the goal only when the direct route is obstructed.
fn waypoint(from: Vec2, goal: Vec2) -> Vec2 {
    let open = |a, b| clear(Stage::Powered, chest(a), chest(b), RADIUS - 0.001);
    if open(from, goal) {
        return goal;
    }
    let nodes = [
        goal,
        Vec2::new(-3.4, -6.6),
        Vec2::new(-3.4, -16.5),
        Vec2::new(0., -16.5),
        Vec2::new(0., -12.4),
        Vec2::new(0., -7.2),
        Vec2::new(0., -4.),
        Vec2::new(-1.5, -2.5),
        Vec2::new(2.4, -1.),
        Vec2::new(2.4, 2.7),
        Vec2::new(-1., 2.),
        Vec2::new(-4.5, 2.),
        Vec2::new(-4.5, -2.5),
    ];
    let mut costs = [f32::INFINITY; 13];
    let mut done = [false; 13];
    costs[0] = 0.;
    let mut best = f32::INFINITY;
    let mut next = goal;
    while let Some(i) = (0..nodes.len())
        .filter(|&i| !done[i] && costs[i] < best)
        .min_by(|&i, &j| costs[i].total_cmp(&costs[j]))
    {
        done[i] = true;
        let cost = costs[i] + from.distance(nodes[i]);
        if cost < best && open(from, nodes[i]) {
            best = cost;
            next = nodes[i];
        }
        for j in 0..nodes.len() {
            let trial = costs[i] + nodes[i].distance(nodes[j]);
            if !done[j] && trial < costs[j] && open(nodes[i], nodes[j]) {
                costs[j] = trial;
            }
        }
    }
    next
}
