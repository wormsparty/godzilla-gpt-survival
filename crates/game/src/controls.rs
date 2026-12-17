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

#[derive(Resource)]
pub struct Controls {
    pub yaw: f32,
    pub pitch: f32,
    pub captured: bool,
    pub shake_enabled: bool,
    pub restart: bool,
    pub restore: bool,
    pub inventory: bool,
    pub binding: Option<usize>,
    pub keys: [KeyCode; 11],
    pub input: Input,
    pending: [KeyCode; 11],
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: -0.13,
            captured: false,
            shake_enabled: true,
            restart: false,
            restore: false,
            inventory: false,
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

    pub fn reset_view(&mut self, stage: Stage) {
        // Face the exit, away from the shutter that just closed behind us.
        let yaw = match stage {
            Stage::CanalReady => std::f32::consts::PI,
            Stage::Station => 2.25,
            _ => 0.,
        };
        *self = Self {
            yaw,
            keys: self.keys,
            captured: self.captured,
            shake_enabled: self.shake_enabled,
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
            && !matches!(key, KeyCode::F3 | KeyCode::F4 | KeyCode::F9)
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
    station: Res<Station>,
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
    if controls.binding.is_none() && keys.just_pressed(KeyCode::F3) {
        controls.shake_enabled = !controls.shake_enabled;
    }
    if !controls.captured || controls.binding.is_some() {
        controls.input = Input::default();
        controls.inventory = false;
        return;
    }
    controls.restart |= keys.just_pressed(KeyCode::F4);
    controls.restore |= keys.just_pressed(KeyCode::F9);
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
    ] = controls.keys;
    controls.inventory = keys.pressed(inventory);
    let aiming = mouse.pressed(MouseButton::Right) || keys.pressed(aim);
    if was_captured {
        let delta = motion.delta * if aiming { 0.0016 } else { 0.003 };
        controls.yaw -= delta.x;
        controls.pitch = (controls.pitch - delta.y).clamp(-1.1, 0.95);
    }
    let down = |k| f32::from(keys.pressed(k));
    let local = Vec3::new(down(right) - down(left), 0., down(back) - down(forward));
    let shot = controls.input.shot.or_else(|| {
        (keys.just_pressed(fire) || (was_captured && mouse.just_pressed(MouseButton::Left))).then(
            || {
                let (origin, rotation) =
                    camera::view(&station.session, controls.yaw, controls.pitch, aiming);
                Shot {
                    origin,
                    direction: rotation * Vec3::NEG_Z,
                }
            },
        )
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
        assert_eq!(controls.keys[0], KeyCode::ArrowUp);
    }
}
