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

//! The band at the foot of the screen that new windows keep clear of. Only the
//! desktop shell sets it, and only when it draws something there (its dock):
//! with nothing set the band is nil and windows place against the whole
//! height below the menubar. Kept with the pid that set it, so a shell that
//! ended, or a process that took its pid after, leaves no band behind.

/// The tallest band a shell may set, at scale 1. The dock's is 80; a band past
/// this would leave too little of the screen to place a window in.
pub const BOTTOM_BAND_MAX: u32 = 240;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BottomBand {
    /// The pid that set the band, 0 for none.
    pid: u32,
    /// The band at scale 1, in logical pixels.
    logical: u32,
}

impl BottomBand {
    pub const fn new() -> Self {
        Self { pid: 0, logical: 0 }
    }

    /// `pid` sets the band to `logical`; 0 clears it. False, with nothing
    /// changed, past `BOTTOM_BAND_MAX`.
    pub fn set(&mut self, pid: u32, logical: u32) -> bool {
        if logical > BOTTOM_BAND_MAX {
            return false;
        }
        *self = if logical == 0 { Self::new() } else { Self { pid, logical } };
        true
    }

    /// The band at scale 1 while `shell_pid` is the pid that set it, else nil.
    pub fn logical_for(&self, shell_pid: u32) -> u32 {
        if shell_pid != 0 && self.pid == shell_pid {
            self.logical
        } else {
            0
        }
    }
}
