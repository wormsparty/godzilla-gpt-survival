use crate::{Station, camera};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use simulation::{Input, Shot, Stage};

pub const ACTIONS: [&str; 11] = [
    "Avancer",
    "Reculer",
    "Gauche",
    "Droite",
    "Courir",
    "Interagir",
    "Viser",
    "Tirer",
    "Recharger",
    "Se soigner",
    "Inventaire",
];
const DEFAULT_KEYS: [KeyCode; 11] = [
    KeyCode::KeyW,
    KeyCode::KeyS,
    KeyCode::KeyA,
    KeyCode::KeyD,
    KeyCode::ShiftLeft,
    KeyCode::KeyE,
    KeyCode::ControlLeft,
    KeyCode::KeyF,
    KeyCode::KeyR,
    KeyCode::KeyH,
    KeyCode::KeyI,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub keys: [KeyCode; 11],
    pub sensitivity: u8,
    pub shake: u8,
    pub music: u8,
    pub effects: u8,
    pub hatching: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            keys: DEFAULT_KEYS,
            sensitivity: 10,
            shake: 10,
            music: 8,
            effects: 10,
            hatching: true,
        }
    }
}

fn reserved(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Escape | KeyCode::F1 | KeyCode::F2 | KeyCode::F3 | KeyCode::F4 | KeyCode::F9
    )
}

impl Settings {
    pub fn valid(&self) -> bool {
        (1..=20).contains(&self.sensitivity)
            && self.shake <= 10
            && self.music <= 10
            && self.effects <= 10
            && self
                .keys
                .iter()
                .enumerate()
                .all(|(i, &k)| !reserved(k) && !self.keys[..i].contains(&k))
    }

    fn adjust(&mut self, row: usize, delta: i8) {
        match row {
            0 => self.sensitivity = self.sensitivity.saturating_add_signed(delta).clamp(1, 20),
            1 => self.shake = self.shake.saturating_add_signed(delta).min(10),
            2 => self.music = self.music.saturating_add_signed(delta).min(10),
            3 => self.effects = self.effects.saturating_add_signed(delta).min(10),
            _ => self.hatching = !self.hatching,
        }
    }
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum Page {
    #[default]
    Home,
    Options(usize),
    Confirm,
}

#[derive(Resource)]
pub struct Controls {
    pub yaw: f32,
    pub pitch: f32,
    pub captured: bool,
    pub settings: Settings,
    pub page: Page,
    pub temporary: bool,
    pub started: bool,
    pub restart: bool,
    pub restore: bool,
    pub inventory: bool,
    pub binding: Option<usize>,
    pub input: Input,
    pending: [KeyCode; 11],
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: -0.13,
            captured: false,
            settings: Settings::default(),
            page: Page::Home,
            temporary: false,
            started: false,
            restart: false,
            restore: false,
            inventory: false,
            binding: None,
            pending: DEFAULT_KEYS,
            input: Input::default(),
        }
    }
}

impl Controls {
    pub fn playing(&self) -> bool {
        self.captured && self.page == Page::Home && self.binding.is_none()
    }

    pub fn default_bindings(&self) -> bool {
        self.settings.keys == DEFAULT_KEYS
    }

    pub fn reset_view(&mut self, stage: Stage) {
        // Face the exit, away from the shutter that just closed behind us.
        let yaw = match stage {
            Stage::CanalReady => std::f32::consts::PI,
            Stage::Station => 2.25,
            _ => 0.,
        };
        *self = Self {
            yaw,
            settings: self.settings,
            started: self.started,
            temporary: self.temporary,
            captured: self.captured,
            ..default()
        };
    }

    pub fn take_input(&mut self) -> Input {
        let input = self.input;
        self.input.interact = false;
        self.input.shot = None;
        self.input.reload = false;
        self.input.heal = false;
        input
    }

    fn rebind(&mut self, keys: &ButtonInput<KeyCode>) {
        if keys.just_pressed(KeyCode::Escape) {
            self.binding = None;
        } else if keys.just_pressed(KeyCode::F2) {
            self.binding = Some(0);
        } else if let Some(index) = self.binding
            && let Some(&key) = keys.get_just_pressed().next()
            && !reserved(key)
            && !self.pending[..index].contains(&key)
        {
            self.pending[index] = key;
            if index + 1 == ACTIONS.len() {
                self.settings.keys = self.pending;
                self.binding = None;
            } else {
                self.binding = Some(index + 1);
            }
        }
    }

    fn menu(&mut self, keys: &ButtonInput<KeyCode>) {
        let pressed = |k| keys.just_pressed(k);
        if self.binding.is_some() || pressed(KeyCode::F2) {
            self.page = Page::Home;
            self.rebind(keys);
        } else if pressed(KeyCode::Escape) {
            self.page = Page::Home;
        } else if self.page == Page::Confirm {
            if pressed(KeyCode::F4) {
                self.page = Page::Home;
                self.restart = true;
            }
        } else if pressed(KeyCode::F4) {
            self.page = Page::Confirm;
        } else if pressed(KeyCode::F1) {
            self.page = if self.page == Page::Home {
                Page::Options(0)
            } else {
                Page::Home
            };
        } else if pressed(KeyCode::F3) {
            self.settings.shake = if self.settings.shake == 0 { 10 } else { 0 };
        } else if let Page::Options(row) = self.page {
            if pressed(KeyCode::ArrowUp) {
                self.page = Page::Options((row + 4) % 5);
            } else if pressed(KeyCode::ArrowDown) {
                self.page = Page::Options((row + 1) % 5);
            } else if pressed(KeyCode::ArrowLeft) || pressed(KeyCode::ArrowRight) {
                self.settings
                    .adjust(row, if pressed(KeyCode::ArrowLeft) { -1 } else { 1 });
            }
        } else if pressed(KeyCode::F9) {
            self.restore = true;
        }
    }
}

pub fn sample(
    mut controls: ResMut<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window>,
    station: Res<Station>,
    #[cfg(not(target_arch = "wasm32"))] mut cursor: Single<&mut bevy::window::CursorOptions>,
) {
    let was_playing = controls.playing();
    let settings = controls.settings;
    if window.focused {
        controls.menu(&keys);
    }
    if settings != controls.settings {
        controls.temporary = !crate::storage::save_settings(&controls.settings);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use bevy::window::CursorGrabMode;
        let was_captured = controls.captured;
        if !window.focused || keys.just_pressed(KeyCode::Escape) {
            controls.captured = false;
        } else if controls.page == Page::Home
            && controls.binding.is_none()
            && (mouse.just_pressed(MouseButton::Left) || controls.restart || controls.restore)
        {
            controls.captured = true;
        }
        if was_captured != controls.captured {
            cursor.visible = !controls.captured;
            cursor.grab_mode = if controls.captured {
                CursorGrabMode::Locked
            } else {
                CursorGrabMode::None
            };
        }
    }
    // The browser releases pointer lock on Escape without forwarding the key.
    #[cfg(target_arch = "wasm32")]
    {
        controls.captured = window.focused
            && web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.pointer_lock_element())
                .is_some();
    }
    if !controls.playing() || !was_playing {
        controls.input = Input::default();
        controls.inventory = false;
        if controls.playing() {
            controls.started = true;
        }
        return;
    }
    let [
        forward,
        back,
        left,
        right,
        run,
        interact,
        aim,
        fire,
        reload,
        heal,
        inventory,
    ] = controls.settings.keys;
    controls.inventory = keys.pressed(inventory);
    let aiming = mouse.pressed(MouseButton::Right) || keys.pressed(aim);
    {
        let delta = motion.delta
            * (controls.settings.sensitivity as f32 / 10.)
            * if aiming { 0.0016 } else { 0.003 };
        controls.yaw -= delta.x;
        controls.pitch = (controls.pitch - delta.y).clamp(-1.1, 0.95);
    }
    let down = |k| f32::from(keys.pressed(k));
    let local = Vec3::new(down(right) - down(left), 0., down(back) - down(forward));
    let shot = controls.input.shot.or_else(|| {
        (keys.just_pressed(fire) || mouse.just_pressed(MouseButton::Left)).then(|| {
            let (origin, rotation) =
                camera::view(&station.session, controls.yaw, controls.pitch, aiming);
            Shot {
                origin,
                direction: rotation * Vec3::NEG_Z,
            }
        })
    });
    controls.input = Input {
        shot,
        reload: controls.input.reload || keys.just_pressed(reload),
        heal: controls.input.heal || keys.just_pressed(heal),
        direction: (Quat::from_rotation_y(controls.yaw) * local).xz(),
        running: keys.pressed(run),
        aiming,
        interact: controls.input.interact || keys.just_pressed(interact),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_requires_a_second_press_and_can_be_cancelled() {
        let mut c = Controls {
            captured: true,
            ..default()
        };
        for (key, confirm, restart) in [
            (KeyCode::F4, true, false),
            (KeyCode::Escape, false, false),
            (KeyCode::F4, true, false),
            (KeyCode::F4, false, true),
        ] {
            let mut keys = ButtonInput::default();
            keys.press(key);
            c.menu(&keys);
            assert_eq!(c.page == Page::Confirm, confirm);
            assert_eq!(c.playing(), !confirm);
            assert_eq!(c.restart, restart);
        }
    }

    #[test]
    fn settings_round_trip_and_invalid_bindings_are_rejected() {
        let mut settings = Settings::default();
        settings.keys[0] = KeyCode::ArrowUp;
        for _ in 0..30 {
            settings.adjust(0, 1);
            settings.adjust(1, -1);
            settings.adjust(2, -1);
        }
        settings.adjust(4, 1);
        assert!(settings.valid());
        assert_eq!(
            (
                settings.sensitivity,
                settings.shake,
                settings.music,
                settings.hatching
            ),
            (20, 0, 0, false)
        );
        let saved = ron::to_string(&settings).unwrap();
        assert_eq!(ron::from_str::<Settings>(&saved).unwrap(), settings);
        settings.keys[1] = settings.keys[0];
        assert!(!settings.valid());
        settings.keys[1] = KeyCode::F1;
        assert!(!settings.valid());
        settings.keys[1] = KeyCode::KeyS;
        settings.effects = 11;
        assert!(!settings.valid());
    }

    #[test]
    fn rebinding_applies_only_after_all_distinct_keys() {
        let mut controls = Controls::default();
        let press = |c: &mut Controls, key| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            c.rebind(&keys);
        };
        press(&mut controls, KeyCode::F2);
        press(&mut controls, KeyCode::ArrowUp);
        press(&mut controls, KeyCode::ArrowUp);
        assert_eq!(controls.binding, Some(1));
        assert!(controls.default_bindings());
        for key in &DEFAULT_KEYS[1..] {
            press(&mut controls, *key);
        }
        assert_eq!(controls.binding, None);
        controls.reset_view(Stage::CanalReady);
        assert_eq!(controls.yaw, std::f32::consts::PI);
        assert_eq!(controls.settings.keys[0], KeyCode::ArrowUp);
    }
}
