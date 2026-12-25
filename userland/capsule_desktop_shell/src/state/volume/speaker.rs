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
//! output plays, and a speaker struck through when the service answers
//! that nothing can play, "No sound device" where none was found. With no
//! answer from the service it shows nothing. The service keeps the volume
//! in memory only.

use nonos_audio_proto::{MasterVolume, OUTPUT_NOT_ANSWERING, OUTPUT_NO_DEVICE, OUTPUT_READY};

use super::line::Line;
use super::notice::{notice, Heard};

/// The speaker on the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The output plays, at this volume.
    Playing(MasterVolume),
    /// The service answered that nothing plays, for the reason this output
    /// code names (`OUTPUT_NO_DEVICE` for no sound device at all).
    Silent(u32),
}

/// The speaker for an output whose code is `code`: the volume `in_force`
/// reads while it plays, which is asked of the service only then, and the
/// reason nothing plays when the service says so.
pub fn speaker(code: u32, in_force: impl FnOnce() -> Option<MasterVolume>) -> Option<Speaker> {
    match code {
        OUTPUT_READY => in_force().map(Speaker::Playing),
        OUTPUT_NOT_ANSWERING => None,
        code => Some(Speaker::Silent(code)),
    }
}

/// The speaker a volume key leaves: what the service plays now, or why
/// nothing plays, or none when the service did not answer.
pub fn speaker_after(heard: Heard) -> Option<Speaker> {
    match heard {
        Heard::Playing(volume) => Some(Speaker::Playing(volume)),
        Heard::NoOutput(Some(code)) => speaker(code, || None),
        Heard::NoOutput(None) => None,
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

const NO_SOUND_DEVICE: &[u8] = b"No sound device";

/// The speaker's tooltip into `out`: "Volume 45%" or "Muted" as the volume
/// keys' notice says them, "No sound device" where none was found, and the
/// notice's "No sound output: ..." for any other reason. Its length.
pub fn speaker_words(speaker: Speaker, out: &mut [u8]) -> usize {
    match speaker {
        Speaker::Playing(volume) => notice(Heard::Playing(volume), out),
        Speaker::Silent(OUTPUT_NO_DEVICE) => {
            let mut line = Line { out, n: 0 };
            line.put(NO_SOUND_DEVICE);
            line.n
        }
        Speaker::Silent(code) => notice(Heard::NoOutput(Some(code)), out),
    }
}
