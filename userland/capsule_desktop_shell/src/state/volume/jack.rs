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

//! Headphones plugged in or pulled out, as the bar says it: the audio
//! service's output status read once a tick, and a notice only on a change
//! the jack itself sensed.
//!
//! The HD Audio driver switches the outputs on its own (speakers off with
//! headphones in, back on when they come out) and reports the jack in bit 8
//! of the flags. A jack with no presence sense always reads unplugged, so
//! it never changes and nothing is said. Nor is anything said for the first
//! reading, for an output that is not playing, or for one with no speaker
//! and headphone jack both: there the sound has nowhere to move.

use nonos_audio_proto::{FLAG_HEADPHONE, FLAG_PLUGGED, FLAG_SPEAKER, OUTPUT_READY};

use super::line::Line;

/// Where the sound went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    ToHeadphones,
    ToSpeakers,
}

/// The jack as the last reading left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JackWatch {
    /// Whether headphones were in, or None with no reading that could say.
    last: Option<bool>,
}

impl JackWatch {
    pub const fn new() -> Self {
        JackWatch { last: None }
    }

    /// Note the service's output `code` and `flags`, and say where the sound
    /// moved if the jack changed since the last reading that could tell.
    pub fn seen(&mut self, code: u32, flags: u32) -> Option<Moved> {
        let both = FLAG_SPEAKER | FLAG_HEADPHONE;
        if code != OUTPUT_READY || flags & both != both {
            self.last = None;
            return None;
        }
        let plugged = flags & FLAG_PLUGGED != 0;
        match self.last.replace(plugged) {
            Some(was) if was != plugged => {
                Some(if plugged { Moved::ToHeadphones } else { Moved::ToSpeakers })
            }
            _ => None,
        }
    }
}

const IN: &[u8] = b"Headphones in; sound moved to them";
const OUT: &[u8] = b"Headphones out; sound on the speakers";

/// The notice for `moved`, in `out`; the bytes written. Each fits a toast.
pub fn jack_notice(moved: Moved, out: &mut [u8]) -> usize {
    let mut line = Line { out, n: 0 };
    line.put(match moved {
        Moved::ToHeadphones => IN,
        Moved::ToSpeakers => OUT,
    });
    line.n
}

/// Whether a toast's `text` is a jack notice, which the next one replaces:
/// headphones worked in and out leave one line, the one now true.
pub fn is_jack_notice(text: &[u8]) -> bool {
    text == IN || text == OUT
}

/// The console line for a jack notice, as a volume key says its own.
pub fn jack_said_line(notice: &[u8], out: &mut [u8]) -> usize {
    let mut line = Line { out, n: 0 };
    line.put(b"[SHELL] headphones: ");
    line.put(notice);
    line.put(b"; said on screen\n");
    line.n
}
