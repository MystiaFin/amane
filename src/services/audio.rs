mod app;
mod pulse;

pub use app::AudioApp;

use crate::Service;
use crate::services::worker;

use pulse::Device;

/// the volume of the default speaker and microphone, and of each app playing sound
#[derive(Default)]
pub struct Audio {
    // 0 to 100, for the default output
    volume: u8,

    muted: bool,

    // 0 to 100, for the default microphone
    microphone_volume: u8,

    microphone_muted: bool,

    // the apps playing sound right now
    apps: Vec<AudioApp>,
}

// event-driven, the sound server announces every volume change
impl Service for Audio {
    fn new() -> Self {
        let mut audio = Self::default();

        audio.update();

        audio
    }

    fn update(&mut self) -> bool {
        let before = (
            self.volume,
            self.muted,
            self.microphone_volume,
            self.microphone_muted,
        );

        let output = pulse::read(Device::Output);
        let input = pulse::read(Device::Input);

        self.volume = output.volume;
        self.muted = output.muted;

        self.microphone_volume = input.volume;
        self.microphone_muted = input.muted;

        let apps = app::group(&pulse::streams());

        let apps_changed = apps != self.apps;

        self.apps = apps;

        let levels = (
            self.volume,
            self.muted,
            self.microphone_volume,
            self.microphone_muted,
        );

        levels != before || apps_changed
    }

    // the sound server also announces changes to devices nothing shows
    fn listen() {
        pulse::watch(|| {
            let mut audio = Self::write();

            if !audio.update() {
                audio.quiet();
            }
        });
    }
}

impl Audio {
    /// the speaker's volume, 0 to 100
    pub fn volume(&self) -> u8 {
        self.volume
    }

    /// true when the speaker is muted
    pub fn muted(&self) -> bool {
        self.muted
    }

    /// the microphone's volume, 0 to 100
    pub fn microphone_volume(&self) -> u8 {
        self.microphone_volume
    }

    /// true when the microphone is muted
    pub fn microphone_muted(&self) -> bool {
        self.microphone_muted
    }

    /// every app playing sound, oldest first
    pub fn apps(&self) -> &[AudioApp] {
        &self.apps
    }

    /// sets the speaker's volume, anything above 100 is treated as 100
    pub fn set_volume(volume: u8) {
        worker::run(move || pulse::set_volume(Device::Output, volume.min(100)));
    }

    /// mutes the speaker, or unmutes it
    pub fn toggle_mute() {
        worker::run(|| toggle(Device::Output));
    }

    /// sets the microphone's volume, anything above 100 is treated as 100
    pub fn set_microphone_volume(volume: u8) {
        worker::run(move || pulse::set_volume(Device::Input, volume.min(100)));
    }

    /// mutes the microphone, or unmutes it
    pub fn toggle_microphone_mute() {
        worker::run(|| toggle(Device::Input));
    }

    /// sets one app's volume
    ///
    /// every stream it plays gets the level, and anything above 100 is treated as 100
    pub fn set_app_volume(app: &AudioApp, volume: u8) {
        let app = app.clone();

        worker::run(move || {
            for stream in app_streams(&app) {
                pulse::set_stream_volume(&stream, volume.min(100));
            }
        });
    }

    /// mutes all of the app's streams, or unmutes them once they all are
    pub fn toggle_app_mute(app: &AudioApp) {
        let app = app.clone();

        worker::run(move || {
            let streams = app_streams(&app);

            let muted = streams.iter().all(|stream| stream.muted);

            for stream in &streams {
                pulse::set_stream_muted(stream, !muted);
            }
        });
    }
}

fn app_streams(app: &AudioApp) -> Vec<pulse::Stream> {
    let mut streams = pulse::streams();

    streams.retain(|stream| app.plays(stream));

    streams
}

fn toggle(device: Device) {
    let level = pulse::read(device);

    pulse::set_muted(device, !level.muted);
}
