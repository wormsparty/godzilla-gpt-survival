//! The bridge runs once, from a crossing, on its own fixed-step clock.
//! The dock has a separate attack clock, armed only by its console.
use super::{
    Event, HZ, Player, PlayerId, Session, Shot, Stage,
    level::{chest, clear},
};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_LIFE: u16 = 1000;
pub const LIMIT: u16 = 40;
pub const REVEAL: u32 = 3 * HZ;
pub const BREAK: u32 = 7 * HZ;
pub const RETREAT: u32 = 42 * HZ;
pub const END: u32 = 48 * HZ;
pub const TRIGGER: f32 = -72.;
pub const RADIUS: f32 = 1.85;
const WARNING: u32 = 3 * HZ;
const STRIKES: [(u32, Danger); 4] = [
    (BREAK, Danger::Rear),
    (19 * HZ, Danger::Deck),
    (28 * HZ, Danger::Deck),
    (39 * HZ, Danger::Deck),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Encounter {
    Bridge,
    Canal,
    Dock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Danger {
    Rear,
    Deck,
    West,
    East,
    Wave,
}

impl Danger {
    // Shared with the animated warning paint on the ground.
    pub fn bounds(self) -> (Vec2, Vec2) {
        match self {
            Self::Rear => (Vec2::new(-4., -77.), Vec2::new(4., -69.)),
            Self::Deck => (Vec2::new(-1., -107.), Vec2::new(4., -69.)),
            Self::West => (Vec2::new(-6., -130.), Vec2::new(0., -119.)),
            Self::East => (Vec2::new(0., -130.), Vec2::new(6., -119.)),
            Self::Wave => (Vec2::new(-6., -130.), Vec2::new(6., -123.)),
        }
    }

    pub fn contains(self, pos: Vec2) -> bool {
        let (min, max) = self.bounds();
        pos.cmpge(min).all() && pos.cmple(max).all()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nef {
    // An entry, even zero, records a completed encounter.
    wounds: BTreeMap<Encounter, u16>,
    pending: u16,
    pub elapsed: u32,
    pub initial: u16,
    pub hp: u16,
    pub cooldown: u32,
    attack: u32,
    wave: bool,
    strike: Option<Danger>,
}

impl Nef {
    pub fn wound(&self, encounter: Encounter) -> Option<u16> {
        self.wounds.get(&encounter).copied()
    }

    fn enter_final(&mut self) {
        if self.initial == 0 {
            self.initial = MAX_LIFE - self.wounds.values().sum::<u16>();
            self.hp = self.initial;
            self.elapsed = 0;
        }
    }

    pub(crate) fn valid(&self, stage: Stage) -> bool {
        let finished = self.wound(Encounter::Bridge).is_some();
        self.wounds.values().all(|&v| v <= LIMIT)
            && self.pending <= LIMIT
            && (stage == Stage::Crossing || self.pending == 0)
            && finished
                == matches!(
                    stage,
                    Stage::Cleared | Stage::Cabin | Stage::Final | Stage::Won
                )
            && match stage {
                Stage::Crossing => self.elapsed < END && self.initial == 0,
                Stage::Final | Stage::Won => {
                    self.initial == MAX_LIFE - self.wounds.values().sum::<u16>()
                        && self.hp <= self.initial
                        && (self.hp == 0) == (stage == Stage::Won)
                        && self.attack < 13 * HZ
                }
                _ => self.initial == 0 && self.hp == 0,
            }
    }

    pub fn warning(&self, stage: Stage) -> Option<(Danger, u32)> {
        match stage {
            Stage::Crossing => STRIKES.into_iter().find_map(|(at, danger)| {
                (at.saturating_sub(WARNING)..at)
                    .contains(&self.elapsed)
                    .then(|| (danger, at - self.elapsed))
            }),
            Stage::Final => self
                .strike
                .map(|d| (d, (5 * HZ).saturating_sub(self.attack))),
            _ => None,
        }
    }

    pub fn open(&self, stage: Stage) -> bool {
        match stage {
            Stage::Crossing => (12 * HZ..25 * HZ).contains(&self.elapsed) && self.pending < LIMIT,
            Stage::Final => (5 * HZ..11 * HZ).contains(&self.attack) && self.hp > 0,
            _ => false,
        }
    }

    pub fn can_aim(&self, stage: Stage, pos: Vec2) -> bool {
        self.open(stage)
            && (stage == Stage::Final || (pos.x >= 1. && (-92. ..=-78.).contains(&pos.y)))
    }

    // World anchor of both the visible membrane and the spherical hit volume.
    pub fn target(&self, stage: Stage) -> Vec3 {
        let t = self.elapsed as f32 / HZ as f32;
        let breath = 0.32 * (t * 2.3).sin();
        if matches!(stage, Stage::Final | Stage::Won) {
            return Vec3::new(0., 4.8 + breath, -147.);
        }
        let arrival = ((12. - t) / 9.).clamp(0., 1.);
        let retreat = ((t - 25.) / 17.).clamp(0., 1.);
        let dive = ((t - 42.) / 6.).clamp(0., 1.);
        Vec3::new(
            11. - arrival * 4. + dive * 22.,
            4.4 + breath - arrival * 2. - dive * 12.,
            -90. - arrival * 17. - retreat * 17.,
        )
    }

    pub fn intensity(&self, stage: Stage) -> f32 {
        match stage {
            Stage::Crossing if self.elapsed >= REVEAL => {
                ((END - self.elapsed) as f32 / (END - RETREAT) as f32).min(1.)
            }
            Stage::Final => 1.,
            Stage::Won => 1. - (self.elapsed as f32 / (4 * HZ) as f32).min(1.),
            _ => 0.,
        }
    }

    pub(crate) fn shoot(&mut self, shot: Shot, pos: Vec2, stage: Stage) -> bool {
        if !self.can_aim(stage, pos) {
            return false;
        }
        let Some(dir) = shot.direction.try_normalize() else {
            return false;
        };
        let center = self.target(stage);
        let t = (center - shot.origin).dot(dir);
        let hit = shot.origin + dir * t;
        if t <= 0.
            || hit.distance(center) > RADIUS
            || !clear(stage, shot.origin, hit, 0.)
            || !clear(stage, chest(pos) + Vec3::Y * 0.24, hit, 0.)
        {
            return false;
        }
        if stage == Stage::Crossing {
            self.pending = (self.pending + 10).min(LIMIT);
        } else {
            self.hp = self.hp.saturating_sub(35);
        }
        true
    }

    pub(crate) fn resonate(&mut self) {
        self.hp = self.hp.saturating_sub(80);
        self.cooldown = 9 * HZ;
    }
}

fn impact(danger: Danger, players: &mut BTreeMap<PlayerId, Player>, events: &mut Vec<Event>) {
    events.push(Event::Impact(danger));
    for (&id, p) in players {
        if p.hp > 0 && danger.contains(p.pos) {
            p.hp = p.hp.saturating_sub(35);
            events.push(Event::Hurt(id));
        }
    }
}

impl Session {
    pub(crate) fn step_nef(&mut self, events: &mut Vec<Event>) {
        let n = &mut self.nef;
        match self.stage {
            Stage::Approach
                if n.wound(Encounter::Bridge).is_none()
                    && self
                        .players
                        .values()
                        .any(|p| p.hp > 0 && p.pos.y <= TRIGGER && p.pos.x.abs() <= 4.) =>
            {
                self.stage = Stage::Crossing;
                events.push(Event::Omen);
            }
            Stage::Crossing => {
                n.elapsed += 1;
                if n.elapsed == REVEAL {
                    events.push(Event::Reveal);
                }
                for (at, danger) in STRIKES {
                    if n.elapsed == at - WARNING {
                        events.push(Event::Warning(danger));
                    }
                    if n.elapsed == at {
                        impact(danger, &mut self.players, events);
                    }
                }
                if n.elapsed == END {
                    n.wounds.entry(Encounter::Bridge).or_insert(n.pending);
                    n.pending = 0;
                    self.stage = Stage::Cleared;
                    events.push(Event::Calm);
                }
            }
            Stage::Cleared if self.players.values().any(|p| p.hp > 0 && p.pos.y < -120.) => {
                self.stage = Stage::Cabin;
                events.push(Event::Checkpoint);
            }
            Stage::Final if n.hp == 0 => {
                self.stage = Stage::Won;
                n.strike = None;
                n.elapsed = 0;
                events.push(Event::Fall);
            }
            Stage::Final => {
                n.elapsed += 1;
                n.cooldown = n.cooldown.saturating_sub(1);
                n.attack += 1;
                if n.attack == 2 * HZ {
                    let danger = if n.wave {
                        Danger::Wave
                    } else if self.players.values().any(|p| p.hp > 0 && p.pos.x < 0.) {
                        Danger::West
                    } else {
                        Danger::East
                    };
                    n.strike = Some(danger);
                    events.push(Event::Warning(danger));
                }
                if n.attack == 5 * HZ
                    && let Some(danger) = n.strike.take()
                {
                    impact(danger, &mut self.players, events);
                }
                let period = if n.hp < MAX_LIFE / 2 { 11 } else { 13 };
                if n.attack >= period * HZ {
                    n.attack = 0;
                    n.wave = !n.wave;
                }
            }
            Stage::Won => n.elapsed = (n.elapsed + 1).min(4 * HZ),
            _ => {}
        }
    }

    pub(crate) fn start_final(&mut self) {
        self.nef.enter_final();
        self.stage = Stage::Final;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_health_is_locked_once_and_each_encounter_has_its_own_cap() {
        for (losses, expected) in [([0, 0, 0], 1000), ([15, 0, 30], 955), ([40, 40, 40], 880)] {
            let mut n = Nef::default();
            for (id, amount) in [Encounter::Bridge, Encounter::Canal, Encounter::Dock]
                .into_iter()
                .zip(losses)
            {
                n.wounds.insert(id, amount);
            }
            n.enter_final();
            assert_eq!((n.initial, n.hp), (expected, expected));
            n.hp -= 10;
            n.enter_final();
            assert_eq!(n.hp, expected - 10);
        }
    }
}
