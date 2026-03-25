// SPDX-License-Identifier: GPL-3.0-only

use cosmic::cosmic_config::CosmicConfigEntry;
use cosmic::cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic::cosmic_config::{self};

#[derive(Debug, Clone, CosmicConfigEntry, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    pub work_duration_secs: u64,
    pub short_break_secs: u64,
    pub long_break_secs: u64,
    pub sessions_before_long_break: u32,
    pub sound_work_complete: bool,
    pub sound_short_break_complete: bool,
    pub sound_long_break_complete: bool,
    pub sound_work_start: bool,
    pub sound_pause: bool,
    pub sound_resume: bool,
    pub sound_volume: u8,
    pub auto_start_work: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_duration_secs: 1500,
            short_break_secs: 300,
            long_break_secs: 900,
            sessions_before_long_break: 4,
            sound_work_complete: true,
            sound_short_break_complete: true,
            sound_long_break_complete: true,
            sound_work_start: true,
            sound_pause: true,
            sound_resume: true,
            sound_volume: 100,
            auto_start_work: false,
        }
    }
}
