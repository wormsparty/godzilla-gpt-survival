// The browser owns pointer capture and layout. Sample its pending taps once per
// rendered frame, before the same fixed-step input buffer used by the keyboard.
use bevy::prelude::*;

#[derive(Default)]
pub struct Touch {
    pub active: bool,
    pub movement: Vec2,
    pub look: Vec2,
    pub run: bool,
    pub aim: bool,
    pub fire: bool,
    pub interact: bool,
    pub reload: bool,
    pub heal: bool,
    pub inventory: bool,
    pub start: bool,
    pub pause: bool,
    pub menu: Option<KeyCode>,
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use crate::{Controls, Station, controls::Page};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(raw_module = "./touch.js")]
    extern "C" {
        fn axis(name: &str) -> f32;
        fn button(name: &str) -> bool;
        fn display(page: &str, resume: bool, temporary: bool);
    }

    pub fn read() -> Touch {
        if !button("active") {
            return Touch::default();
        }
        let menu = [
            ("back", KeyCode::Escape),
            ("options", KeyCode::F1),
            ("restore", KeyCode::F9),
            ("restart", KeyCode::F4),
            ("up", KeyCode::ArrowUp),
            ("down", KeyCode::ArrowDown),
            ("less", KeyCode::ArrowLeft),
            ("more", KeyCode::ArrowRight),
        ]
        .into_iter()
        .find_map(|(name, key)| button(name).then_some(key));
        Touch {
            active: true,
            movement: vec2(axis("x"), axis("y")),
            look: vec2(axis("dx"), axis("dy")),
            run: button("run"),
            aim: button("aim"),
            fire: button("fire"),
            interact: button("interact"),
            reload: button("reload"),
            heal: button("heal"),
            inventory: button("inventory"),
            start: button("start"),
            pause: button("pause"),
            menu,
        }
    }

    pub fn sync(
        controls: Res<Controls>,
        station: Res<Station>,
        mut last: Local<Option<(&'static str, bool, bool)>>,
    ) {
        let page = if !controls.touch {
            "desktop"
        } else if controls.playing() {
            "play"
        } else {
            match controls.page {
                Page::Options(_) => "options",
                Page::Confirm => "confirm",
                Page::Home => "home",
            }
        };
        let resume = controls.started || station.session.tick > 0;
        let state = (page, resume, controls.temporary);
        if *last != Some(state) {
            display(page, resume, controls.temporary);
            *last = Some(state);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use browser::{read, sync};
