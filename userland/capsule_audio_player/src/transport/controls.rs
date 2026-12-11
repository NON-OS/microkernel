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


//! Seeking, volume and mute, and what the transport says of itself.

use super::defs::State;
use super::machine::Transport;

impl Transport {
    pub fn seek_frames(&mut self, f: u64) -> bool {
        let target = f.min(self.dur_frames);
        if !self.decoder.as_mut().is_some_and(|d| d.seek(target)) {
            return false;
        }
        self.pos_frames = target;
        self.scratch_out.clear();
        true
    }
    pub fn set_volume(&mut self, q15: i32) {
        self.volume_q15 = q15.clamp(0, 1 << 15);
        self.muted_q15 = 0;
    }
    pub fn toggle_mute(&mut self) {
        let restore = self.muted_q15;
        self.muted_q15 = if restore == 0 { self.volume_q15.max(1) } else { 0 };
        self.volume_q15 = if restore == 0 { 0 } else { restore };
    }
    pub fn muted(&self) -> bool { self.muted_q15 != 0 }
    pub fn state(&self) -> State { self.state }
    pub fn pos_frames(&self) -> u64 { self.pos_frames }
    pub fn dur_frames(&self) -> u64 { self.dur_frames }
    pub fn volume_q15(&self) -> i32 { self.volume_q15 }
    pub fn fault(&self) -> Option<&'static str> { self.fault }
    /// `frames` of this track in milliseconds, at its own rate.
    pub fn frames_to_ms(&self, frames: u64) -> u32 {
        (frames.saturating_mul(1000) / self.rate.max(1) as u64).min(u32::MAX as u64) as u32
    }
    /// How many of the frames of this track `secs` seconds is.
    pub fn secs_to_frames(&self, secs: u32) -> u64 { secs as u64 * self.rate as u64 }
    /// The level of the output while it plays, 0 to 32767; 0 when it does not.
    pub fn level(&self) -> u16 {
        if self.state == State::Playing { self.level } else { 0 }
    }
}
