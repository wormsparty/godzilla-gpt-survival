use crate::Controls;
use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type Surface = ExtendedMaterial<StandardMaterial, Ink>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Ink {
    // A full 16-byte uniform also fits the WebGL layout.
    #[uniform(100)]
    style: Vec4,
}

impl Default for Ink {
    fn default() -> Self {
        Self { style: Vec4::X }
    }
}

impl Ink {
    pub fn paint(character: bool) -> Self {
        Self {
            style: vec4(1., f32::from(character), 1., 0.),
        }
    }
}

impl MaterialExtension for Ink {
    fn fragment_shader() -> ShaderRef {
        "embedded://game/ink.wesl".into()
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "ink.wesl");
    app.add_plugins(MaterialPlugin::<Surface>::default())
        .add_systems(Update, options);
}

fn options(
    controls: Res<Controls>,
    mut materials: ResMut<Assets<Surface>>,
    mut last: Local<Option<bool>>,
) {
    let on = controls.settings.hatching;
    if *last != Some(on) {
        for (_, m) in materials.iter_mut() {
            m.extension.style.x = f32::from(on);
        }
        *last = Some(on);
    }
}
