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

//! What the bar's speaker shows: the master volume in force while the
//! output plays, and nothing while it does not, so a machine with no sound
//! shows no speaker. The service keeps the volume in memory only.

use nonos_audio_proto::{MasterVolume, OUTPUT_READY};

use super::notice::Heard;

/// The speaker for an output whose code is `code`: the volume `in_force`
/// reads while it plays, which is asked of the service only then.
pub fn speaker(code: u32, in_force: impl FnOnce() -> Option<MasterVolume>) -> Option<MasterVolume> {
    if code == OUTPUT_READY {
        in_force()
    } else {
        None
    }
}

/// The speaker a volume key leaves: what the service plays now, or none.
pub fn speaker_after(heard: Heard) -> Option<MasterVolume> {
    match heard {
        Heard::Playing(volume) => Some(volume),
        Heard::NoOutput(_) => None,
    }
}

/// How many waves the speaker draws at `volume`: none muted or at 0, one
/// up to half, two past it.
pub fn waves(volume: MasterVolume) -> u32 {
    match volume.level {
        _ if volume.muted => 0,
        0 => 0,
        1..=50 => 1,
        _ => 2,
    }
}
