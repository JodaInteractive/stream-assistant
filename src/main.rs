use bevy::{
    color::palettes::css::{GREEN, RED},
    prelude::*,
    window::WindowMode,
};
use bevy_mod_audio::{ModAudioPlugins, microphone::MicrophoneAudio};

fn main() -> AppExit {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "PngTuber".to_string(),
                        resolution: (512., 512.).into(),
                        mode: WindowMode::Windowed,
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(ModAudioPlugins)
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, (detect_voice, animate_tuber))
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
struct PngTuberAnimationTimer(Timer);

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
    commands.spawn((Camera2d { ..default() }, Msaa::Off));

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
                ..default()
            },
        ),
        Transform::from_scale(Vec3::splat(16.0)),
        animation_indices,
        PngTuberAnimationTimer(Timer::from_seconds(0.5, TimerMode::Once)),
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
        Visibility::Hidden,
    ));
}

fn detect_voice(
    mut voice_indicator: Query<&mut Sprite, With<VoiceIndicator>>,
    mut tuber_state: Query<&mut PngTuberState>,
    mic: Res<MicrophoneAudio>,
) {
    let mut sprite = voice_indicator.single_mut().unwrap();
    let mut max: f32 = 0.0;
    for owo in mic.try_iter() {
        for o in owo.iter() {
            max = max.max(*o);
        }
    }

    let mut state = tuber_state.single_mut().unwrap();
    if max == 0.0 {
        return;
    } else if max > 0.1 {
        sprite.color = Color::srgb(GREEN.red, GREEN.green, GREEN.blue);
        state.talking = true;
    } else {
        sprite.color = Color::srgb(RED.red, RED.green, RED.blue);
        state.talking = false;
    }
}

fn animate_tuber(
    mut png: Query<(
        &mut Sprite,
        &PngTuberAnimationIndices,
        &mut PngTuberAnimationTimer,
        &mut PngTuberState,
    )>,
    time: Res<Time>,
) {
    let (mut sprite, indices, anim_timer, mut tuber_state) = png.single_mut().unwrap();

    let mut timer = anim_timer;
    timer.0.tick(time.delta());
    if timer.0.just_finished() {
        tuber_state.blinking = !tuber_state.blinking;
        if tuber_state.blinking {
            timer.0 = Timer::from_seconds(0.1, TimerMode::Once);
        } else {
            timer.0 = Timer::from_seconds(4.0, TimerMode::Once);
        }
    }
    if let Some(atlas) = &mut sprite.texture_atlas {
        match tuber_state.talking {
            true => {
                if tuber_state.blinking {
                    atlas.index = indices.talking_blinking;
                } else {
                    atlas.index = indices.talking;
                }
            }
            false => {
                if tuber_state.blinking {
                    atlas.index = indices.blinking;
                } else {
                    atlas.index = indices.idle;
                }
            }
        }
    }
}
