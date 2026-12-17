use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use simulation::Input;

pub const ACTIONS: [&str; 7] = [
    "Avancer",
    "Reculer",
    "Gauche",
    "Droite",
    "Courir",
    "Interagir",
    "Viser",
];
const DEFAULT_KEYS: [KeyCode; 7] = [
    KeyCode::KeyW,
    KeyCode::KeyS,
    KeyCode::KeyA,
    KeyCode::KeyD,
    KeyCode::ShiftLeft,
    KeyCode::KeyE,
    KeyCode::ControlLeft,
];

#[derive(Resource)]
pub struct Controls {
    pub yaw: f32,
    pub pitch: f32,
    pub captured: bool,
    pub restart: bool,
    pub binding: Option<usize>,
    pub keys: [KeyCode; 7],
    pub input: Input,
    pending: [KeyCode; 7],
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: -0.13,
            captured: false,
            restart: false,
            binding: None,
            keys: DEFAULT_KEYS,
            pending: DEFAULT_KEYS,
            input: Input::default(),
        }
    }
}

impl Controls {
    pub fn default_bindings(&self) -> bool {
        self.keys == DEFAULT_KEYS
    }

    pub fn reset_view(&mut self) {
        *self = Self {
            keys: self.keys,
            captured: self.captured,
            ..default()
        };
    }

    pub fn take_input(&mut self) -> Input {
        let input = self.input;
        self.input.interact = false;
        input
    }

    fn rebind(&mut self, keys: &ButtonInput<KeyCode>) {
        if keys.just_pressed(KeyCode::Escape) {
            self.binding = None;
        } else if keys.just_pressed(KeyCode::F2) {
            self.binding = Some(0);
        } else if let Some(index) = self.binding
            && let Some(&key) = keys.get_just_pressed().next()
            && key != KeyCode::F4
            && !self.pending[..index].contains(&key)
        {
            self.pending[index] = key;
            if index + 1 == ACTIONS.len() {
                self.keys = self.pending;
                self.binding = None;
            } else {
                self.binding = Some(index + 1);
            }
        }
    }
}

pub fn sample(
    mut controls: ResMut<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window>,
    #[cfg(not(target_arch = "wasm32"))] mut cursor: Single<&mut bevy::window::CursorOptions>,
) {
    let was_captured = controls.captured;
    #[cfg(not(target_arch = "wasm32"))]
    {
        use bevy::window::CursorGrabMode;
        if !window.focused || keys.just_pressed(KeyCode::Escape) {
            controls.captured = false;
        } else if mouse.just_pressed(MouseButton::Left) {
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
    controls.rebind(&keys);
    if !controls.captured || controls.binding.is_some() {
        controls.input = Input::default();
        return;
    }
    controls.restart |= keys.just_pressed(KeyCode::F4);
    let [forward, back, left, right, run, interact, aim] = controls.keys;
    let aiming = mouse.pressed(MouseButton::Right) || keys.pressed(aim);
    if was_captured {
        let delta = motion.delta * if aiming { 0.0016 } else { 0.003 };
        controls.yaw -= delta.x;
        controls.pitch = (controls.pitch - delta.y).clamp(-1.1, 0.95);
    }
    let down = |k| f32::from(keys.pressed(k));
    let local = Vec3::new(down(right) - down(left), 0., down(back) - down(forward));
    controls.input = Input {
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
    fn rebinding_applies_only_after_seven_distinct_keys() {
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
        controls.reset_view();
        assert_eq!(controls.keys[0], KeyCode::ArrowUp);
    }
}
