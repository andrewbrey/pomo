// SPDX-License-Identifier: GPL-3.0-only

use crate::config::Config;
use rodio::source::SineWave;
use rodio::source::Source;
use std::path::PathBuf;
use std::time::Duration;

const APP_ID: &str = crate::APP_ID;
const EXTENSIONS: &[&str] = &["ogg", "wav", "mp3", "flac"];

#[derive(Debug, Clone, Copy)]
pub(crate) enum SoundEvent {
    WorkComplete,
    ShortBreakComplete,
    LongBreakComplete,
    WorkStart,
    Pause,
    Resume,
}

impl SoundEvent {
    fn file_stem(self) -> &'static str {
        match self {
            Self::WorkComplete => "work-complete",
            Self::ShortBreakComplete => "short-break-complete",
            Self::LongBreakComplete => "long-break-complete",
            Self::WorkStart => "work-start",
            Self::Pause => "pause",
            Self::Resume => "resume",
        }
    }

    fn is_enabled(self, config: &Config) -> bool {
        match self {
            Self::WorkComplete => config.sound_work_complete,
            Self::ShortBreakComplete => config.sound_short_break_complete,
            Self::LongBreakComplete => config.sound_long_break_complete,
            Self::WorkStart => config.sound_work_start,
            Self::Pause => config.sound_pause,
            Self::Resume => config.sound_resume,
        }
    }

    fn fallback_freq(self) -> f32 {
        match self {
            Self::WorkComplete => 880.0,
            Self::ShortBreakComplete | Self::LongBreakComplete => 440.0,
            Self::WorkStart | Self::Resume => 660.0,
            Self::Pause => 550.0,
        }
    }

    fn fallback_duration(self) -> Duration {
        match self {
            Self::WorkComplete | Self::ShortBreakComplete | Self::LongBreakComplete => {
                Duration::from_millis(600)
            }
            Self::WorkStart | Self::Resume => Duration::from_millis(200),
            Self::Pause => Duration::from_millis(150),
        }
    }
}

pub(crate) fn play_sound(event: SoundEvent, config: &Config) {
    if !event.is_enabled(config) {
        return;
    }

    let Ok(mut handle) = rodio::DeviceSinkBuilder::open_default_sink() else {
        return;
    };
    handle.log_on_drop(false);

    let volume = f32::from(config.sound_volume.clamp(5, 100)) / 100.0;

    if let Some(path) = resolve_user_sound(event)
        && let Ok(file) = std::fs::File::open(&path)
            && let Ok(source) = rodio::Decoder::try_from(file) {
                let player = rodio::Player::connect_new(handle.mixer());
                player.append(source.amplify(volume));
                player.sleep_until_end();
                return;
            }

    let source = SineWave::new(event.fallback_freq())
        .take_duration(event.fallback_duration())
        .fade_in(Duration::from_millis(20))
        .amplify(0.3 * volume);
    let player = rodio::Player::connect_new(handle.mixer());
    player.append(source);
    player.sleep_until_end();
}

fn resolve_user_sound(event: SoundEvent) -> Option<PathBuf> {
    let data_dir = dirs::data_local_dir()?.join(APP_ID).join("sounds");
    let stem = event.file_stem();

    EXTENSIONS
        .iter()
        .map(|ext| data_dir.join(format!("{stem}.{ext}")))
        .find(|p| p.is_file())
}
