use super::{Event, HZ, Player, PlayerId, RADIUS, Shot, Stage, slide};
use crate::level::{chest, clear, intersection};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hunter {
    Alley,
    Turbines,
    Intake,
    Fishery,
    Stores,
}

impl Hunter {
    pub const ALL: [Self; 5] = [
        Self::Alley,
        Self::Turbines,
        Self::Intake,
        Self::Fishery,
        Self::Stores,
    ];

    fn patrol(self) -> [Vec2; 2] {
        match self {
            Self::Fishery => [Vec2::new(-2., -200.), Vec2::new(2., -200.)],
            Self::Stores => [Vec2::new(2., -215.), Vec2::new(-2., -215.)],
            Self::Alley => [Vec2::new(0., -10.65), Vec2::new(0., -13.1)],
            Self::Turbines => [Vec2::new(-2., -36.7), Vec2::new(2., -36.7)],
            Self::Intake => [Vec2::new(2., -50.7), Vec2::new(-2., -50.7)],
        }
    }

    pub(super) fn get_mut<'a>(
        self,
        alley: &'a mut Prowler,
        hall: &'a mut [Prowler; 2],
        market: &'a mut [Prowler; 2],
    ) -> &'a mut Prowler {
        match self {
            Self::Alley => alley,
            Self::Turbines => &mut hall[0],
            Self::Intake => &mut hall[1],
            Self::Fishery => &mut market[0],
            Self::Stores => &mut market[1],
        }
    }
}

pub(super) fn shoot(
    stage: Stage,
    alley: &mut Prowler,
    hall: &mut [Prowler; 2],
    market: &mut [Prowler; 2],
    shot: Shot,
    pos: Vec2,
    events: &mut Vec<Event>,
) -> bool {
    let Some(dir) = shot.direction.try_normalize() else {
        return false;
    };
    let nearest = stage
        .hunters()
        .iter()
        .filter_map(|&id| {
            let enemy = id.get_mut(alley, hall, market);
            if enemy.hp == 0 {
                return None;
            }
            let t = intersection(
                shot.origin,
                dir,
                chest(enemy.pos) - Vec3::Y * 0.2,
                Vec3::new(0.4, 0.94, 0.4),
            )?;
            Some((id, t))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((id, t)) = nearest else {
        return false;
    };
    let hit = shot.origin + dir * t;
    if !clear(stage, shot.origin, hit, 0.) || !clear(stage, chest(pos) + Vec3::Y * 0.24, hit, 0.) {
        return false;
    }
    let enemy = id.get_mut(alley, hall, market);
    enemy.hp -= 1;
    if enemy.hp == 0 {
        enemy.windup = 0;
        events.push(Event::Neutralized(id));
    }
    true
}

pub const WINDUP: u32 = 36;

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
        Self::new(Hunter::Alley)
    }
}

impl Prowler {
    pub(super) fn new(id: Hunter) -> Self {
        let patrol = id.patrol();
        Self {
            pos: patrol[1],
            facing: (patrol[0] - patrol[1]).normalize(),
            behaviour: Behaviour::Patrol,
            hp: 5,
            goal: patrol[0],
            returning: false,
            memory: 0,
            windup: 0,
            recovery: 0,
            call_in: 0,
        }
    }
    pub(super) fn valid(&self) -> bool {
        self.pos.is_finite()
            && self.facing.is_finite()
            && self.goal.is_finite()
            && self.hp <= 5
            && self.windup <= WINDUP
    }

    pub(super) fn step(
        &mut self,
        id: Hunter,
        stage: Stage,
        players: &mut BTreeMap<PlayerId, Player>,
        noise: Option<Vec2>,
        events: &mut Vec<Event>,
    ) {
        if self.hp == 0 {
            return;
        }
        let visible = |a, b| clear(stage, chest(a), chest(b), 0.);
        let patrol = id.patrol();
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
            if self.pos.distance(patrol[self.returning as usize]) < 0.08 {
                self.returning = !self.returning;
            }
            self.goal = patrol[self.returning as usize];
        }
        if self.call_in == 0 || self.behaviour != previous {
            events.push(Event::Growl(id));
            self.call_in = 3 * HZ;
        }
        let distance = self.pos.distance(self.goal);
        if distance > 0.01 {
            self.facing = (waypoint(stage, self.pos, self.goal) - self.pos).normalize_or_zero();
        }
        if target.is_some() && distance < 1.15 && self.recovery == 0 {
            self.windup = WINDUP;
            events.push(Event::Swipe(id));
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
        slide(&mut self.pos, self.facing * (speed / HZ as f32), stage);
    }
}

// Follow the open side of each turbine and both ends of each stack of crates.
fn waypoint(stage: Stage, from: Vec2, goal: Vec2) -> Vec2 {
    let open = |a, b| clear(stage, chest(a), chest(b), RADIUS - 0.001);
    if open(from, goal) {
        return goal;
    }
    if matches!(stage, Stage::Market | Stage::Unlocked) {
        return search(
            from,
            [
                goal,
                Vec2::new(0., -181.),
                Vec2::new(9., -184.),
                Vec2::new(9., -193.),
                Vec2::new(-9., -193.),
                Vec2::new(9., -200.),
                Vec2::new(-9., -200.),
                Vec2::new(-9., -208.),
                Vec2::new(9., -208.),
                Vec2::new(-9., -215.),
                Vec2::new(9., -215.),
                Vec2::new(9., -225.),
            ],
            open,
        );
    }
    if stage == Stage::Pumping {
        return search(
            from,
            [
                goal,
                Vec2::new(-3.6, -17.5),
                Vec2::new(-3.6, -22.),
                Vec2::new(6., -23.),
                Vec2::new(6., -31.),
                Vec2::new(-6., -31.),
                Vec2::new(6., -37.),
                Vec2::new(-6., -37.),
                Vec2::new(6., -45.),
                Vec2::new(-6., -45.),
                Vec2::new(6., -51.),
                Vec2::new(-6., -51.),
                Vec2::new(6., -60.),
                Vec2::new(0., -61.),
            ],
            open,
        );
    }
    search(
        from,
        [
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
        ],
        open,
    )
}

fn search<const N: usize>(from: Vec2, nodes: [Vec2; N], open: impl Fn(Vec2, Vec2) -> bool) -> Vec2 {
    let goal = nodes[0];
    let mut costs = [f32::INFINITY; N];
    let mut done = [false; N];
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
