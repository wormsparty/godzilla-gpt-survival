// Original mono effects, synthesized without external assets.
use crate::Station;
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source, SpatialScale},
    prelude::*,
};
use simulation::Event;
use std::{f32::consts::TAU, time::Duration};

pub struct Effects;

impl Plugin for Effects {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Effect>().add_systems(Update, play);
    }
}

#[derive(Asset, TypePath, Clone)]
struct Effect {
    hz: f32,
    grit: f32,
    seconds: f32,
}

impl Decodable for Effect {
    type Decoder = Wave;
    fn decoder(&self) -> Wave {
        Wave {
            effect: self.clone(),
            index: 0,
            seed: 17,
        }
    }
}

struct Wave {
    effect: Effect,
    index: u32,
    seed: u32,
}

const RATE: u32 = 24000;

impl Iterator for Wave {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let t = self.index as f32 / RATE as f32;
        let u = t / self.effect.seconds;
        if u >= 1. {
            return None;
        }
        self.index += 1;
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = self.seed as f32 / u32::MAX as f32 - 0.5;
        let phase = t * TAU * self.effect.hz * (1. - 0.32 * u);
        let tone = (phase + 1.3 * (2.1 * phase).sin()).sin();
        Some((tone * 0.25 + self.effect.grit * noise) * (1. - u).powi(2))
    }
}

impl Source for Wave {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(1).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(self.effect.seconds))
    }
}

#[derive(Component)]
struct Lifetime(Timer);

fn play(
    mut commands: Commands,
    mut station: ResMut<Station>,
    mut audio: ResMut<Assets<Effect>>,
    mut playing: Query<(Entity, &mut Lifetime)>,
    time: Res<Time>,
) {
    // Bound the lifetime even on machines without an audio device.
    for (id, mut life) in &mut playing {
        if life.0.tick(time.delta()).just_finished() {
            commands.entity(id).despawn();
        }
    }
    let pos = station.session.prowler.pos;
    for event in station.sounds.drain(..) {
        let (hz, grit, seconds) = match event {
            Event::Growl => (109., 0.08, 1.1),
            Event::Swipe => (240., 0.32, 0.55),
            Event::Hurt(_) => (77., 0.45, 0.42),
            Event::Fired(_, _) => (155., 1.35, 0.28),
            Event::Empty(_) => (750., 0.28, 0.055),
            Event::Reloaded(_) => (570., 0.5, 0.16),
            Event::Healed(_) | Event::Used(_, _) => (640., 0.02, 0.25),
        };
        let spatial = matches!(event, Event::Growl | Event::Swipe);
        commands.spawn((
            AudioPlayer(audio.add(Effect { hz, grit, seconds })),
            PlaybackSettings::ONCE
                .with_spatial(spatial)
                .with_spatial_scale(SpatialScale::new(0.23)),
            Transform::from_xyz(pos.x, 1.4, pos.y),
            Lifetime(Timer::from_seconds(seconds + 0.3, TimerMode::Once)),
        ));
    }
}
