// Original mono effects, synthesized without external assets.
use crate::{Controls, Station};
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source, SpatialScale, Volume},
    prelude::*,
};
use simulation::{Event, Interaction, LOCAL, Stage};
use std::{f32::consts::TAU, sync::Arc, time::Duration};

pub struct Effects;

impl Plugin for Effects {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Effect>()
            .add_systems(Startup, preload)
            .add_systems(Update, (play, mix));
    }
}

#[derive(Asset, TypePath, Clone)]
struct Effect {
    hz: f32,
    grit: f32,
    seconds: f32,
    samples: Option<Arc<[f32]>>,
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
        if let Some(clip) = &self.effect.samples {
            let sample = clip.get(self.index as usize).copied();
            self.index += 1;
            return sample;
        }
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
    controls: Res<Controls>,
    mut last_step: Local<u32>,
    mut playing: Query<(Entity, &mut Lifetime, Option<&mut AudioSink>)>,
    time: Res<Time>,
) {
    // Bound the lifetime even on machines without an audio device.
    let gain = controls.settings.effects as f32 * 0.1;
    for (id, mut life, sink) in &mut playing {
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(gain));
            if controls.playing() {
                sink.play();
            } else {
                sink.pause();
            }
        }
        if controls.playing() && life.0.tick(time.delta()).just_finished() {
            commands.entity(id).despawn();
        }
    }
    let station = &mut *station;
    let step = (station.distance / 0.92) as u32;
    if step > *last_step {
        let grit = if controls.input.running { 0.45 } else { 0.19 };
        commands.spawn((
            AudioPlayer(audio.add(Effect {
                hz: if step.is_multiple_of(2) { 108. } else { 93. },
                grit,
                seconds: 0.126,
                samples: None,
            })),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(gain)),
            Lifetime(Timer::from_seconds(0.3, TimerMode::Once)),
        ));
    }
    *last_step = step;
    for event in station.sounds.drain(..) {
        let (hz, grit, seconds) = match event {
            Event::Checkpoint | Event::Calm => continue,
            Event::Neutralized(_) => continue,
            Event::Omen => (61., 0.02, 2.8),
            Event::Reveal => (48., 0.24, 2.1),
            Event::Warning(_) => (136., 0.18, 2.6),
            Event::Impact(_) => (67., 1.1, 1.25),
            Event::Fall => (54., 0.64, 3.7),
            Event::Used(_, Interaction::Resonance) => (315., 0.1, 1.8),
            Event::Growl(_) => (109., 0.08, 1.1),
            Event::Swipe(_) => (240., 0.32, 0.55),
            Event::Hurt(_) => (77., 0.45, 0.42),
            Event::Fired(_, _) => (155., 1.35, 0.28),
            Event::Empty(_) => (750., 0.28, 0.055),
            Event::Reloaded(_) => (570., 0.5, 0.16),
            Event::Healed(_) | Event::Used(_, _) => (640., 0.02, 0.25),
        };
        let source = match event {
            Event::Growl(id) | Event::Swipe(id) => Some(station.session.hunter(id).pos),
            _ => None,
        };
        let pos = source.unwrap_or_default();
        commands.spawn((
            AudioPlayer(audio.add(Effect {
                hz,
                grit,
                seconds,
                samples: None,
            })),
            PlaybackSettings::ONCE
                .with_volume(Volume::Linear(gain))
                .with_spatial(source.is_some())
                .with_spatial_scale(SpatialScale::new(0.23)),
            Transform::from_xyz(pos.x, 1.4, pos.y),
            Lifetime(Timer::from_seconds(seconds + 0.3, TimerMode::Once)),
        ));
    }
}

#[derive(Resource)]
struct Tracks {
    fan: Handle<Effect>,
    pulse: Handle<Effect>,
    drums: Handle<Effect>,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Loop {
    Room,
    Pulse,
    Drums,
}

fn preload(mut commands: Commands, mut audio: ResMut<Assets<Effect>>) {
    let mut clip = |samples: Vec<f32>| {
        audio.add(Effect {
            hz: 0.,
            grit: 0.,
            seconds: samples.len() as f32 / RATE as f32,
            samples: Some(samples.into()),
        })
    };
    let fan = clip(
        (0..RATE * 4)
            .map(|i| {
                let t = i as f32 / RATE as f32 * TAU;
                let drip = ((i % (RATE * 2)) as f32 / RATE as f32 - 0.32).max(0.);
                let water = (TAU * (414. + 380. * drip) * drip).sin() * (-24. * drip).exp();
                0.029 * water
                    + 0.037 * (56. * t + 0.27 * (t * 0.5).sin()).sin()
                    + 0.012 * (119. * t).sin()
                    + 0.009 * (247. * t).sin()
            })
            .collect(),
    );
    // Both stems start on the reveal. Mix the second up during danger
    // without restarting the beat or waiting for an audio asset to load.
    const BEAT: u32 = RATE * 60 / 125;
    let (pulse, drums): (Vec<_>, Vec<_>) = (0..32 * BEAT)
        .map(|i| {
            let beat = i / BEAT;
            let t = (i % BEAT) as f32 / RATE as f32;
            let u = (i % (BEAT / 2)) as f32 / RATE as f32;
            let v = (i % (BEAT / 4)) as f32 / RATE as f32;
            let root = [55., 43.654, 65.406, 48.999][(beat / 8) as usize];
            let pitch = [2., 3., 4., 4.757, 6., 4., 3., 2.][((i / (BEAT / 2)) % 8) as usize];
            let bass = (TAU * root * u).sin() + 0.32 * (TAU * root * 2. * u).sin();
            let lead = (TAU * root * pitch * u).sin() * (10. * u).min(1.);
            let kick = (TAU * (45. * t + 1.6 * (1. - (-35. * t).exp()))).sin();
            let grit = i.wrapping_mul(2654435761).rotate_left(11) as f32 / u32::MAX as f32 - 0.5;
            let hat = if beat >= 16 { v } else { u };
            let snare = if beat % 2 == 1 {
                0.26 * (-19. * t).exp()
            } else {
                0.
            };
            let bar = (i % (BEAT * 4)) as f32 / RATE as f32;
            let pad = [2., 3., 4.01]
                .map(|h| (TAU * root * h * bar).sin())
                .iter()
                .sum::<f32>()
                * (bar * (1.92 - bar)).max(0.)
                * 0.024;
            let decay = (24. * (0.24 - u)).min(1.);
            let melody = (0.18 * bass * (-9. * u).exp() + 0.11 * lead * (-11. * u).exp()) * decay
                + pad
                + 0.27 * kick * (-17. * t).exp();
            let drums = grit * (snare + 0.14 * (-67. * hat).exp())
                + 0.08 * (TAU * 82. * u).sin() * (-26. * u).exp();
            (melody, drums)
        })
        .unzip();
    commands.insert_resource(Tracks {
        fan,
        pulse: clip(pulse),
        drums: clip(drums),
    });
}

fn mix(
    mut commands: Commands,
    station: Res<Station>,
    controls: Res<Controls>,
    tracks: Res<Tracks>,
    mut loops: Query<(Entity, &Loop, Option<&mut AudioSink>)>,
) {
    let s = &station.session;
    let heat = s.nef.intensity(s.stage);
    let music = heat > 0. && s.stage != Stage::Won;
    let silence = s.stage == Stage::Won
        || (s.stage.encounter().is_some() && !music)
        || s.player(LOCAL).hp == 0;
    let paused = !controls.playing();
    let warning = s.nef.warning(s.stage).is_some();
    let gain = controls.settings.music as f32 * 0.1 * heat * if warning { 0.26 } else { 1. };
    let intense = warning || (s.stage == Stage::Final && s.nef.hp < simulation::nef::MAX_LIFE / 2);
    let levels = [
        (
            Loop::Room,
            &tracks.fan,
            controls.settings.effects as f32 * 0.1,
        ),
        (Loop::Pulse, &tracks.pulse, gain),
        (
            Loop::Drums,
            &tracks.drums,
            gain * if intense { 1. } else { 0.38 },
        ),
    ];
    for (track, clip, level) in levels {
        let needed = !silence && music == (track != Loop::Room);
        let volume = Volume::Linear(level);
        if let Some((id, _, sink)) = loops.iter_mut().find(|(_, kind, _)| **kind == track) {
            if !needed {
                commands.entity(id).despawn();
            } else if let Some(mut sink) = sink {
                sink.set_volume(volume);
                if paused {
                    sink.pause();
                } else {
                    sink.play();
                }
            }
        } else if needed && !paused {
            commands.spawn((
                track,
                AudioPlayer(clip.clone()),
                PlaybackSettings::LOOP.with_volume(volume),
            ));
        }
    }
}
