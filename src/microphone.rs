use bevy::app::App;
use bevy::log::error;
use bevy::prelude::{Commands, Resource, Startup, warn};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SupportedStreamConfig};
use flume::Receiver;
use std::ops::Deref;

pub struct MicrophonePlugin;

impl bevy::prelude::Plugin for MicrophonePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_microphone);
    }
}

#[derive(Resource)]
pub struct MicrophoneAudio {
    audio_data: Receiver<Vec<f32>>,
}

impl Deref for MicrophoneAudio {
    type Target = Receiver<Vec<f32>>;

    fn deref(&self) -> &Self::Target {
        &self.audio_data
    }
}

pub fn create_microphone(mut commands: Commands) {
    let (tx, rx) = flume::unbounded();

    let Some(device) = cpal::default_host().default_input_device() else {
        return warn!("no valid audio input device");
    };

    let Some(config) = get_config(&device) else {
        return warn!("no valid cofiguration for audio input device");
    };

    let err_fn =
        |err: cpal::StreamError| error!("an error occurred while streaming audio: {}", err);
    let stream = device
        .build_input_stream(
            &config.into(),
            move |d: &[f32], _| {
                tx.send(d.to_vec()).ok();
            },
            err_fn,
            None,
        )
        .expect("failed to build audio input stream");

    commands.insert_resource(MicrophoneAudio { audio_data: rx });

    stream.play().expect("failed to play audio stream");
    Box::leak(Box::new(stream));
}

fn get_config(device: &Device) -> Option<SupportedStreamConfig> {
    let Ok(mut configs) = device.supported_input_configs() else {
        return None;
    };

    let config = configs.find(|c| {
        c.sample_format() == cpal::SampleFormat::F32
            && c.channels() == 1
            && c.min_sample_rate().0 <= 48000
            && c.max_sample_rate().0 >= 48000
    })?;
    Some(config.with_sample_rate(cpal::SampleRate(48000)))
}
