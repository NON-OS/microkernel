// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! PIT queries: the read-back status of a channel and `get_statistics`.

use super::io::read_channel_status;
use super::state::{
    CHANNELS, INITIALIZED, STATS_CALIBRATIONS, STATS_LAST_CALIBRATION, STATS_ONESHOT_COMPLETED,
    STATS_SPEAKER_BEEPS,
};
use super::types::{Channel, PitStatistics};
use core::sync::atomic::Ordering;

pub fn read_status(channel: Channel) -> u8 {
    read_channel_status(channel)
}

pub fn get_statistics() -> PitStatistics {
    let channels = CHANNELS.read();

    PitStatistics {
        initialized: INITIALIZED.load(Ordering::Relaxed),
        channel0_frequency: channels[0].frequency_hz,
        channel0_divisor: channels[0].divisor,
        channel0_ticks: channels[0].tick_count.load(Ordering::Relaxed),
        channel2_frequency: channels[2].frequency_hz,
        channel2_divisor: channels[2].divisor,
        calibrations: STATS_CALIBRATIONS.load(Ordering::Relaxed),
        last_calibration_hz: STATS_LAST_CALIBRATION.load(Ordering::Relaxed),
        speaker_beeps: STATS_SPEAKER_BEEPS.load(Ordering::Relaxed),
        oneshot_completed: STATS_ONESHOT_COMPLETED.load(Ordering::Relaxed),
    }
}
