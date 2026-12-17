//! Each scripted encounter has its own fixed-step clock, armed by progression.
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
const BRIDGE: &[(u32, Danger)] = &[
    (BREAK, Danger::Rear),
    (19 * HZ, Danger::Deck),
    (28 * HZ, Danger::Deck),
    (39 * HZ, Danger::Deck),
];

const CANAL: &[(u32, Danger)] = &[
    (9 * HZ, Danger::Flood),
    (19 * HZ, Danger::Flood),
    (26 * HZ, Danger::Flood),
    (33 * HZ, Danger::PierWest),
    (41 * HZ, Danger::PierEast),
];
const DOCK: &[(u32, Danger)] = &[
    (10 * HZ, Danger::Awning(0)),
    (19 * HZ, Danger::Awning(1)),
    (28 * HZ, Danger::Awning(2)),
    (34 * HZ, Danger::Wash),
    (41 * HZ, Danger::Wash),
];

impl Stage {
    pub fn encounter(self) -> Option<Encounter> {
        match self {
            Stage::Crossing => Some(Encounter::Bridge),
            Stage::Flood => Some(Encounter::Canal),
            Stage::Quay => Some(Encounter::Dock),
            _ => None,
        }
    }

    fn strikes(self) -> &'static [(u32, Danger)] {
        match self {
            Stage::Crossing => BRIDGE,
            Stage::Flood => CANAL,
            Stage::Quay => DOCK,
            _ => &[],
        }
    }
}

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
    Flood,
    PierWest,
    PierEast,
    Awning(u8),
    Wash,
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
            Self::Flood => (Vec2::new(-4., -178.), Vec2::new(8., -130.)),
            Self::PierWest => (Vec2::new(10., -119.), Vec2::new(14., -42.)),
            Self::PierEast => (Vec2::new(14., -119.), Vec2::new(18., -42.)),
            Self::Awning(i) => (Vec2::new(-30., -17. - 14. * i as f32), Vec2::new(-12., 5.)),
            Self::Wash => (Vec2::new(-30., -54.), Vec2::new(-12., 5.)),
            Self::West => (Vec2::new(-30., -76.), Vec2::new(-21., -60.)),
            Self::East => (Vec2::new(-21., -76.), Vec2::new(-12., -60.)),
            Self::Wave => (Vec2::new(-30., -76.), Vec2::new(-12., -66.)),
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
    #[serde(default)]
    dodged: bool,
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

    pub(crate) fn leave_test_cabin(&mut self) {
        let wounds = std::mem::take(&mut self.wounds);
        *self = Self {
            wounds,
            ..Self::default()
        };
    }

    pub fn shelter_fallen(&self, stage: Stage, index: u8) -> bool {
        stage > Stage::Quay
            || (stage == Stage::Quay
                && DOCK
                    .iter()
                    .any(|&(at, danger)| danger == Danger::Awning(index) && self.elapsed >= at))
    }

    pub(crate) fn valid(&self, stage: Stage) -> bool {
        let progression = [
            (Encounter::Bridge, Stage::Cleared),
            (Encounter::Canal, Stage::Return),
            (Encounter::Dock, Stage::DockClear),
        ];
        progression
            .into_iter()
            .all(|(id, end)| self.wound(id).is_some() == (stage >= end))
            && self.wounds.values().all(|&v| v <= LIMIT)
            && self.pending <= LIMIT
            && (stage.encounter().is_some() || self.pending == 0)
            && (stage.encounter().is_none() || self.elapsed < END)
            && match stage {
                Stage::Final | Stage::Won => {
                    self.initial == MAX_LIFE - self.wounds.values().sum::<u16>()
                        && self.hp <= self.initial
                        && (self.hp == 0) == (stage == Stage::Won)
                        && self.attack < 13 * HZ
                        && self.cooldown <= 9 * HZ
                        && self
                            .strike
                            .is_none_or(|d| matches!(d, Danger::West | Danger::East | Danger::Wave))
                }
                _ => {
                    self.initial == 0
                        && self.hp == 0
                        && self.attack == 0
                        && self.strike.is_none()
                        && self.cooldown == 0
                }
            }
    }

    pub fn warning(&self, stage: Stage) -> Option<(Danger, u32)> {
        match stage {
            Stage::Crossing | Stage::Flood | Stage::Quay => {
                stage.strikes().iter().find_map(|&(at, danger)| {
                    (at.saturating_sub(WARNING)..at)
                        .contains(&self.elapsed)
                        .then(|| (danger, at - self.elapsed))
                })
            }
            Stage::Final => self
                .strike
                .map(|d| (d, (5 * HZ).saturating_sub(self.attack))),
            _ => None,
        }
    }

    pub fn open(&self, stage: Stage) -> bool {
        match stage {
            Stage::Crossing => (12 * HZ..25 * HZ).contains(&self.elapsed) && self.pending < LIMIT,
            Stage::Flood => (11 * HZ..24 * HZ).contains(&self.elapsed) && self.pending < LIMIT,
            Stage::Quay => (20 * HZ..33 * HZ).contains(&self.elapsed) && self.pending < LIMIT,
            Stage::Final => self.dodged && (5 * HZ..11 * HZ).contains(&self.attack) && self.hp > 0,
            _ => false,
        }
    }

    pub fn can_aim(&self, stage: Stage, pos: Vec2) -> bool {
        self.open(stage)
            && match stage {
                Stage::Final => true,
                Stage::Crossing => pos.x >= 1. && (-92. ..=-78.).contains(&pos.y),
                Stage::Flood => pos.x >= 4. && (-163. ..=-142.).contains(&pos.y),
                Stage::Quay => pos.x <= -25. && (-48. ..=-34.).contains(&pos.y),
                _ => false,
            }
    }

    // World anchor of both the visible membrane and the spherical hit volume.
    pub fn target(&self, stage: Stage) -> Vec3 {
        let t = self.elapsed as f32 / HZ as f32;
        let breath = 0.32 * (t * 2.3).sin();
        if matches!(stage, Stage::Final | Stage::Won) {
            return Vec3::new(-21., 4.8 + breath, -91.);
        }
        if stage == Stage::Flood {
            let approach = ((11. - t) / 8.).clamp(0., 1.);
            let leave = ((t - 24.) / 18.).clamp(0., 1.);
            let dive = (t - 42.).max(0.);
            return Vec3::new(
                15. + 9. * approach + 10. * leave,
                6. + breath + 5. * approach - 3. * dive,
                -148. + 14. * approach + 72. * leave,
            );
        }
        if stage == Stage::Quay {
            let approach = ((20. - t) / 17.).clamp(0., 1.);
            let leave = ((t - 33.) / 9.).clamp(0., 1.);
            let dive = (t - 42.).max(0.);
            return Vec3::new(
                -38. - 8. * approach + 17. * leave,
                4.6 + breath - 3. * dive,
                -44. + 35. * approach - 47. * leave,
            );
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
            Stage::Crossing | Stage::Flood | Stage::Quay if self.elapsed >= REVEAL => {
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
        if stage.encounter().is_some() {
            self.pending = (self.pending + 10).min(LIMIT);
        } else {
            self.hp = self.hp.saturating_sub(35);
        }
        true
    }

    pub(crate) fn resonate(&mut self) {
        self.hp = self.hp.saturating_sub(40);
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
    /// Independent, stationary viewpoints for the desktop renderer benchmark.
    /// Simulate the lead-in so the normal attack, opening and damage rules apply.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn benchmark(stage: Stage) -> Self {
        let (position, seconds) = match stage {
            Stage::Crossing => (Vec2::new(2., -82.), 11),
            Stage::Flood => (Vec2::new(6., -155.), 10),
            Stage::Quay => (Vec2::new(-27., -38.), 19),
            Stage::Final => (Vec2::new(-19., -64.), 2),
            _ => panic!("expected an encounter"),
        };
        let mut s = Self {
            stage,
            ..Self::default()
        };
        s.players.get_mut(&crate::LOCAL).unwrap().pos = position;
        for (id, end) in [
            (Encounter::Bridge, Stage::Cleared),
            (Encounter::Canal, Stage::Return),
            (Encounter::Dock, Stage::DockClear),
        ] {
            if stage >= end {
                s.nef.wounds.insert(id, 40);
            }
        }
        if stage == Stage::Final {
            s.start_final();
        }
        for _ in 0..seconds * HZ {
            s.advance(&[]);
        }
        if stage == Stage::Final {
            // Start the sample on the safe side of the first telegraphed strike.
            s.players.get_mut(&crate::LOCAL).unwrap().pos.x = -23.;
        }
        s
    }

    pub(crate) fn begin_encounter(&mut self, stage: Stage, events: &mut Vec<Event>) {
        self.stage = stage;
        self.nef.elapsed = 0;
        self.nef.pending = 0;
        events.push(Event::Omen);
    }

    pub(crate) fn step_nef(&mut self, events: &mut Vec<Event>) {
        let stage = self.stage;
        let n = &mut self.nef;
        let reached =
            |test: fn(Vec2) -> bool| self.players.values().any(|p| p.hp > 0 && test(p.pos));
        match stage {
            Stage::Approach if reached(|p| p.y <= TRIGGER && p.x.abs() <= 4.) => {
                self.begin_encounter(Stage::Crossing, events);
            }
            Stage::Cleared if reached(|p| p.y < -120.) => {
                self.stage = Stage::Market;
                events.push(Event::Checkpoint);
            }
            Stage::Unlocked if reached(|p| (-177. ..=-176.).contains(&p.y) && p.x.abs() <= 8.) => {
                self.stage = Stage::CanalReady;
                events.push(Event::Checkpoint);
            }
            Stage::CanalReady
                if reached(|p| (-175. ..=-130.).contains(&p.y) && p.x.abs() <= 8.) =>
            {
                self.begin_encounter(Stage::Flood, events);
            }
            Stage::Return if reached(|p| p.x < 4. && p.y > -5.) => {
                self.stage = Stage::Station;
                events.push(Event::Checkpoint);
            }
            Stage::DockClear if reached(|p| p.x < -12. && p.y < -61.) => {
                self.stage = Stage::Cabin;
                events.push(Event::Checkpoint);
            }
            Stage::Crossing | Stage::Flood | Stage::Quay => {
                n.elapsed += 1;
                if n.elapsed == REVEAL {
                    events.push(Event::Reveal);
                }
                for &(at, danger) in stage.strikes() {
                    if n.elapsed == at - WARNING {
                        events.push(Event::Warning(danger));
                    }
                    if n.elapsed == at {
                        impact(danger, &mut self.players, events);
                    }
                }
                if n.elapsed == END {
                    let encounter = stage.encounter().unwrap();
                    n.wounds.entry(encounter).or_insert(n.pending);
                    n.pending = 0;
                    self.stage = match encounter {
                        Encounter::Bridge => Stage::Cleared,
                        Encounter::Canal => Stage::Return,
                        Encounter::Dock => Stage::DockClear,
                    };
                    events.push(Event::Calm);
                }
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
                    } else if self.players.values().any(|p| p.hp > 0 && p.pos.x < -21.) {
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
                    n.dodged = self
                        .players
                        .values()
                        .any(|p| p.hp > 0 && !danger.contains(p.pos));
                    impact(danger, &mut self.players, events);
                }
                let period = if n.hp < MAX_LIFE / 2 { 11 } else { 13 };
                if n.attack >= period * HZ {
                    n.attack = 0;
                    n.dodged = false;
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
