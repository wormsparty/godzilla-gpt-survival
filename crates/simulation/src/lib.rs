//! Fixed-step rules for the locks district. Positions lie in the XZ plane.
pub mod level;
pub mod nef;
mod prowler;

use nef::{Danger, Nef};

use glam::{Vec2, Vec3};
use level::{CACHES, Cache, Kind, Supply, chest, clear, solids};
pub use prowler::{Behaviour, Hunter, Prowler, WINDUP};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const HZ: u32 = 64;
pub const RADIUS: f32 = 0.34;
pub const LOCAL: PlayerId = PlayerId(0);
pub const SPAWN: Vec2 = Vec2::new(0., 2.5);
pub const MAGAZINE: u8 = 4;
pub const MAX_HP: u8 = 100;
pub const RELOAD_TICKS: u32 = HZ;
pub const SHOT_TICKS: u32 = HZ / 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u32);

/// Declaration order is the route order, used by the gates and checkpoint validator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Offline,
    Powered,
    #[serde(alias = "Balancing", alias = "Draining")]
    Pumping,
    Approach,
    Crossing,
    Cleared,
    Market,
    Unlocked,
    CanalReady,
    Flood,
    Return,
    Station,
    Quay,
    DockClear,
    Cabin,
    Final,
    Won,
}

impl Stage {
    pub fn hunters(self) -> &'static [Hunter] {
        match self {
            Self::Powered => &[Hunter::Alley],
            Self::Pumping => &[Hunter::Turbines, Hunter::Intake],
            Self::Market | Self::Unlocked => &[Hunter::Fishery, Hunter::Stores],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub origin: Vec3,
    pub direction: Vec3,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub direction: Vec2,
    pub running: bool,
    pub aiming: bool,
    pub interact: bool,
    pub shot: Option<Shot>,
    pub reload: bool,
    pub heal: bool,
}

pub struct Command {
    pub player: PlayerId,
    pub tick: u64,
    pub input: Input,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    Panel(Stage),
    Search(Cache),
    Resonance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Used(PlayerId, Interaction),
    Fired(PlayerId, bool),
    Empty(PlayerId),
    Reloaded(PlayerId),
    Healed(PlayerId),
    Hurt(PlayerId),
    Growl(Hunter),
    Swipe(Hunter),
    Neutralized(Hunter),
    Omen,
    Reveal,
    Warning(Danger),
    Impact(Danger),
    Calm,
    Checkpoint,
    Fall,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub pos: Vec2,
    pub hp: u8,
    pub loaded: u8,
    pub reserve: u8,
    pub kits: u8,
    pub reloading: u32,
    pub recoil: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            pos: SPAWN,
            hp: MAX_HP,
            loaded: MAGAZINE,
            reserve: 2,
            kits: 1,
            reloading: 0,
            recoil: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    players: BTreeMap<PlayerId, Player>,
    pub tick: u64,
    pub stage: Stage,
    pub prowler: Prowler,
    pub searched: BTreeSet<Cache>,
    #[serde(default)]
    pub nef: Nef,
    #[serde(default = "hall_patrols")]
    hall: [Prowler; 2],
    #[serde(default = "market_patrols")]
    market: [Prowler; 2],
}

fn market_patrols() -> [Prowler; 2] {
    [Hunter::Fishery, Hunter::Stores].map(Prowler::new)
}

fn hall_patrols() -> [Prowler; 2] {
    [Hunter::Turbines, Hunter::Intake].map(Prowler::new)
}

impl Default for Session {
    fn default() -> Self {
        Self {
            players: BTreeMap::from([(LOCAL, Player::default())]),
            tick: 0,
            stage: Stage::Offline,
            prowler: Prowler::default(),
            searched: BTreeSet::new(),
            nef: Nef::default(),
            hall: hall_patrols(),
            market: market_patrols(),
        }
    }
}

impl Session {
    pub fn hunter(&self, id: Hunter) -> &Prowler {
        match id {
            Hunter::Alley => &self.prowler,
            Hunter::Turbines => &self.hall[0],
            Hunter::Intake => &self.hall[1],
            Hunter::Fishery => &self.market[0],
            Hunter::Stores => &self.market[1],
        }
    }

    pub fn player(&self, player: PlayerId) -> &Player {
        &self.players[&player]
    }

    pub fn position(&self, player: PlayerId) -> Vec2 {
        self.player(player).pos
    }

    pub fn interaction(&self, player: PlayerId) -> Option<Interaction> {
        let pos = self.players.get(&player)?.pos;
        if self.stage == Stage::Won {
            return None;
        }
        if self.stage == Stage::Final
            && self.nef.open(self.stage)
            && self.nef.cooldown == 0
            && level::at_resonator(pos)
        {
            return Some(Interaction::Resonance);
        }
        if solids(self.stage).any(|b| {
            let front = b.center + Vec3::Z * b.size.z * 0.5;
            b.kind == Kind::Panel(self.stage)
                && pos.y >= front.z
                && pos.distance(Vec2::new(front.x, front.z)) <= 1.65
        }) {
            return Some(Interaction::Panel(self.stage));
        }
        CACHES
            .into_iter()
            .find(|cache| {
                !self.searched.contains(cache)
                    && pos.distance(cache.position()) <= 1.4
                    && clear(self.stage, chest(pos), chest(cache.position()), 0.)
            })
            .map(Interaction::Search)
    }

    pub fn save(&self) -> Result<String, ron::Error> {
        ron::to_string(&(4u32, self))
    }

    pub fn load(data: &str) -> Option<Self> {
        let (version, mut s): (u32, Self) = ron::from_str(data).ok()?;
        // Older saves could be on the hall side of the new automatic door.
        if version == 2
            && s.stage == Stage::Approach
            && s.players.get(&LOCAL)?.pos.y > level::HALL_EXIT
        {
            s.stage = Stage::Pumping;
        }
        // The former test cabin now opens onto the market forecourt.
        if matches!(version, 2 | 3) && matches!(s.stage, Stage::Cabin | Stage::Final | Stage::Won) {
            s.stage = Stage::Market;
            s.nef.leave_test_cabin();
            for player in s.players.values_mut() {
                player.pos = Vec2::new(0., -122.);
            }
        }
        ((matches!(version, 2..=4)
            || (version == 1
                && matches!(s.stage, Stage::Offline | Stage::Powered | Stage::Pumping)))
            && s.nef.valid(s.stage)
            && s.hall.iter().chain(&s.market).all(Prowler::valid)
            && s.players.contains_key(&LOCAL)
            && s.players.values().all(|p| {
                p.pos.is_finite()
                    && p.hp > 0
                    && p.hp <= MAX_HP
                    && p.loaded <= MAGAZINE
                    && p.kits <= 4
                    && p.reserve <= 17
                    && p.reloading <= RELOAD_TICKS
                    && p.recoil <= SHOT_TICKS
            })
            && s.prowler.valid())
        .then_some(s)
    }

    /// Accept at most one command per player. Player ID breaks ties after all moves.
    pub fn advance(&mut self, commands: &[Command]) -> Vec<Event> {
        let mut events = Vec::new();
        if self.players.values().all(|p| p.hp == 0) {
            return events;
        }
        let tick = self.tick;
        let input = |id| {
            commands
                .iter()
                .find(|c| c.tick == tick && c.player == id)
                .map_or(Input::default(), |c| c.input)
        };
        if self.stage == Stage::Won {
            self.step_nef(&mut events);
            return events;
        }
        let mut noise = None;
        let mut actions = Vec::new();
        for (&id, player) in &mut self.players {
            if player.hp == 0 {
                continue;
            }
            let cmd = input(id);
            let running = cmd.running && !cmd.aiming;
            let speed = if cmd.aiming {
                1.35
            } else if running {
                5.
            } else {
                2.8
            };
            let delta = cmd.direction.clamp_length_max(1.) * (speed / HZ as f32);
            let before = player.pos;
            slide(&mut player.pos, delta, self.stage);
            if running && player.pos != before {
                noise = Some((player.pos, 6.5));
            }
            if cmd.interact {
                actions.push(id);
            }
        }
        for id in actions {
            let Some(action) = self.interaction(id) else {
                continue;
            };
            match action {
                Interaction::Panel(Stage::Offline) => self.stage = Stage::Powered,
                Interaction::Panel(Stage::Powered) => self.stage = Stage::Pumping,
                Interaction::Panel(Stage::Market) => self.stage = Stage::Unlocked,
                Interaction::Panel(Stage::Station) => {
                    self.begin_encounter(Stage::Quay, &mut events)
                }
                Interaction::Panel(Stage::Cabin) => self.start_final(),
                Interaction::Panel(_) => continue,
                Interaction::Resonance => self.nef.resonate(),
                Interaction::Search(cache) => {
                    self.searched.insert(cache);
                    let player = self.players.get_mut(&id).unwrap();
                    match cache.supply() {
                        Supply::Rounds(count) => player.reserve += count,
                        Supply::Kit => player.kits += 1,
                    }
                }
            }
            events.push(Event::Used(id, action));
        }
        for (&id, player) in &mut self.players {
            if player.hp == 0 {
                continue;
            }
            let cmd = input(id);
            player.recoil = player.recoil.saturating_sub(1);
            if cmd.heal && player.kits > 0 && player.hp < MAX_HP {
                player.hp = MAX_HP.min(player.hp + 50);
                player.kits -= 1;
                events.push(Event::Healed(id));
            }
            if player.reloading > 0 {
                player.reloading -= 1;
                if player.reloading == 0 {
                    let amount = (MAGAZINE - player.loaded).min(player.reserve);
                    player.loaded += amount;
                    player.reserve -= amount;
                    events.push(Event::Reloaded(id));
                }
            } else if cmd.reload && player.loaded < MAGAZINE && player.reserve > 0 {
                player.reloading = RELOAD_TICKS;
            } else if let Some(shot) = cmd.shot
                && player.recoil == 0
            {
                if player.loaded == 0 {
                    events.push(Event::Empty(id));
                } else {
                    player.loaded -= 1;
                    player.recoil = SHOT_TICKS;
                    let hit = prowler::shoot(
                        self.stage,
                        &mut self.prowler,
                        &mut self.hall,
                        &mut self.market,
                        shot,
                        player.pos,
                        &mut events,
                    ) || self.nef.shoot(shot, player.pos, self.stage);
                    events.push(Event::Fired(id, hit));
                    noise = Some((player.pos, 16.));
                }
            }
        }
        if self.stage == Stage::Pumping
            && self.players.values().any(|p| {
                p.hp > 0
                    && p.pos.x.abs() < 2.
                    && (nef::TRIGGER..=level::HALL_EXIT).contains(&p.pos.y)
            })
        {
            self.stage = Stage::Approach;
            events.push(Event::Checkpoint);
        }
        for &id in self.stage.hunters() {
            let hunter = id.get_mut(&mut self.prowler, &mut self.hall, &mut self.market);
            let heard = noise
                .filter(|(pos, range)| hunter.pos.distance(*pos) <= *range)
                .map(|(pos, _)| pos);
            hunter.step(id, self.stage, &mut self.players, heard, &mut events);
        }
        self.step_nef(&mut events);
        self.tick += 1;
        events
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
        assert!(s.advance(&[use_panel(LOCAL, 0)]).is_empty());
        walk(&mut s, Vec2::NEG_Y, 120);
        assert!((s.position(LOCAL).y + 4.56).abs() < 0.001);
        walk(&mut s, Vec2::Y, 12);
        walk(&mut s, Vec2::X, 31);
        assert!(!s.advance(&[use_panel(LOCAL, s.tick)]).is_empty());
        assert_eq!(s.stage, Stage::Powered);
        assert!(s.advance(&[use_panel(LOCAL, s.tick)]).is_empty());
        walk(&mut s, Vec2::NEG_X, 31);
        walk(&mut s, Vec2::NEG_Y, 200);
        assert!(s.position(LOCAL).y < -18.);
        assert!(!s.advance(&[use_panel(LOCAL, s.tick)]).is_empty());
        assert_eq!(s.stage, Stage::Pumping);
        assert!(s.advance(&[use_panel(LOCAL, s.tick)]).is_empty());
        walk(&mut s, Vec2::Y, 290);
        assert!(s.position(LOCAL).y > 4.);
    }

    #[test]
    fn simultaneous_activation_has_one_winner_and_stale_input_is_ignored() {
        let mut s = Session::default();
        let other = PlayerId(1);
        for id in [LOCAL, other] {
            s.players.entry(id).or_default().pos = Vec2::new(2.4, -3.5);
        }
        assert!(
            s.advance(&[use_panel(other, 1), use_panel(LOCAL, 9)])
                .is_empty()
        );
        assert_eq!(
            s.advance(&[use_panel(other, 1), use_panel(LOCAL, 1)]),
            vec![
                Event::Used(LOCAL, Interaction::Panel(Stage::Offline)),
                Event::Growl(Hunter::Alley)
            ]
        );
        s.players.get_mut(&other).unwrap().pos = Vec2::new(0., -18.);
        assert!(s.advance(&[use_panel(other, 1)]).is_empty());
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

#[cfg(test)]
mod survival_tests;
