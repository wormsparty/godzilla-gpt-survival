//! Opt-in local playtest. The clock survives a checkpoint restore, unlike Session::tick.
use super::*;

#[derive(Default, Resource)]
pub struct Trial {
    steps: u64,
    deaths: u32,
}

impl Trial {
    pub fn report(&self, session: &Session, reason: &str) {
        let p = session.player(LOCAL);
        let t = self.steps / u64::from(HZ);
        println!(
            "{:02}m{:02}s | {:?} | {} | {} PV | {}+{} cartouches | {} kits | {} morts | {} caches",
            t / 60,
            t % 60,
            session.stage,
            reason,
            p.hp,
            p.loaded,
            p.reserve,
            p.kits,
            self.deaths,
            session.searched.len()
        );
    }

    pub fn step(&mut self, before: Stage, session: &Session, events: &[Event]) {
        if before == Stage::Won {
            return;
        }
        if self.steps == 0 {
            self.report(session, "départ");
        }
        self.steps += 1;
        if session.player(LOCAL).hp == 0 {
            self.deaths += 1;
            self.report(session, "mort");
        }
        if session.stage != before {
            self.report(
                session,
                if session.stage == Stage::Won {
                    "victoire"
                } else {
                    "entrée"
                },
            );
        }
        for event in events {
            if let Event::Used(_, Interaction::Search(cache)) = event {
                self.report(session, &format!("fouille {cache:?}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Page;

    #[test]
    fn playtime_excludes_menus_and_survives_restores() {
        let mut app = App::new();
        app.init_resource::<Station>()
            .init_resource::<Controls>()
            .init_resource::<Trial>()
            .add_systems(FixedUpdate, simulate);
        let w = app.world_mut();
        w.resource_mut::<Controls>().captured = true;
        w.run_schedule(FixedUpdate);
        w.resource_mut::<Controls>().page = Page::Options(1);
        w.run_schedule(FixedUpdate);
        assert_eq!(w.resource::<Trial>().steps, 1);
        assert_eq!(w.resource::<Station>().session.tick, 1);
        w.resource_mut::<Controls>().page = Page::Home;
        w.resource_mut::<Controls>().restore = true;
        w.run_schedule(FixedUpdate);
        assert_eq!(w.resource::<Station>().session.tick, 0);
        w.run_schedule(FixedUpdate);
        assert_eq!(w.resource::<Trial>().steps, 2);
        w.resource_mut::<Controls>().restart = true;
        w.run_schedule(FixedUpdate);
        assert_eq!(w.resource::<Trial>().steps, 0);
    }
}
