use bevy::{
    prelude::*,
    window::{WindowMode, WindowResolution},
};

use crate::microphone::{MicrophoneAudio, MicrophonePlugin};

mod microphone;

fn main() -> AppExit {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "PngTuber".to_string(),
                        resolution: WindowResolution::new(512, 512),
                        mode: WindowMode::Windowed,
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(MicrophonePlugin)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                (blink_timer, detect_voice),
                (animate_tuber, animate_voice_indicator),
            )
                .chain(),
        )
        .run()
}

#[derive(Component)]
struct PngTuberAnimationIndices {
    idle: usize,
    talking: usize,
    blinking: usize,
    talking_blinking: usize,
}

#[derive(Component)]
struct PngTuberBlinkTimer(Timer);

#[derive(Component)]
struct PngTuberState {
    talking: bool,
    blinking: bool,
}

#[derive(Component)]
struct VoiceIndicator;

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.spawn((Camera2d, Msaa::Off));

    let png_tuber = asset_server.load("tubers/pngTuber.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::splat(32), 4, 1, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);
    let animation_indices = PngTuberAnimationIndices {
        idle: 0,
        talking: 1,
        blinking: 2,
        talking_blinking: 3,
    };
    commands.spawn((
        Sprite::from_atlas_image(
            png_tuber,
            TextureAtlas {
                layout: texture_atlas_layout,
                index: animation_indices.idle,
            },
        ),
        Transform::from_scale(Vec3::splat(16.0)),
        animation_indices,
        PngTuberBlinkTimer(Timer::from_seconds(0.5, TimerMode::Once)),
        PngTuberState {
            talking: false,
            blinking: false,
        },
    ));

    commands.spawn((
        Sprite {
            color: Color::WHITE,
            custom_size: Some(Vec2::splat(64.0)),
            ..default()
        },
        VoiceIndicator,
        Transform::from_translation(Vec3::new(220.0, -220.0, 0.0)),
    ));
}

fn detect_voice(mut tuber_state: Single<&mut PngTuberState>, mic: Res<MicrophoneAudio>) {
    let mut has_non_zero = false;
    for owo in mic.try_iter() {
        for o in owo {
            if o > 0.01 {
                tuber_state.talking = true;
                return;
            } else {
                has_non_zero = true;
            }
        }
    }

    if has_non_zero {
        tuber_state.talking = false;
    }
}

fn blink_timer(png: Single<(&mut PngTuberBlinkTimer, &mut PngTuberState)>, time: Res<Time>) {
    let (mut timer, mut state) = png.into_inner();
    timer.0.tick(time.delta());
    if timer.0.just_finished() {
        state.blinking = !state.blinking;
        if state.blinking {
            timer.0 = Timer::from_seconds(0.1, TimerMode::Once);
        } else {
            timer.0 = Timer::from_seconds(4.0, TimerMode::Once);
        }
    }
}

fn animate_tuber(png: Single<(&mut Sprite, &PngTuberAnimationIndices, &mut PngTuberState)>) {
    let (mut sprite, indices, tuber_state) = png.into_inner();

    if let Some(atlas) = &mut sprite.texture_atlas {
        if tuber_state.talking {
            if tuber_state.blinking {
                atlas.index = indices.talking_blinking;
            } else {
                atlas.index = indices.talking;
            }
        } else if tuber_state.blinking {
            atlas.index = indices.blinking;
        } else {
            atlas.index = indices.idle;
        }
    }
}

fn animate_voice_indicator(
    state: Single<&PngTuberState>,
    mut voice_indicator: Single<&mut Sprite, With<VoiceIndicator>>,
) {
    if state.talking {
        voice_indicator.color = Color::linear_rgb(0.0, 1.0, 0.0);
    } else {
        voice_indicator.color = Color::linear_rgb(1.0, 0.0, 0.0);
    }
}
