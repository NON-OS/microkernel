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

//! What the lab card heard, for the capturing sockets: the last FRAMES
//! frames, each with its sequence number. A socket reads from its own
//! cursor; one that falls behind by more than the ring holds skips to the
//! oldest frame kept and is told how many it missed. Pure: net_raw_proofs
//! mounts this file.

extern crate alloc;

use alloc::vec::Vec;

/// Frames kept.
pub const FRAMES: usize = 128;

pub struct Ring {
    frames: Vec<Vec<u8>>,
    /// The sequence number the next frame heard gets.
    next: u64,
}

impl Default for Ring {
    fn default() -> Self {
        Ring { frames: (0..FRAMES).map(|_| Vec::new()).collect(), next: 0 }
    }
}

impl Ring {
    /// The sequence number the next frame gets: where a new socket starts.
    pub fn head(&self) -> u64 {
        self.next
    }

    /// Keep `frame`, over the oldest one when full.
    pub fn push(&mut self, frame: &[u8]) {
        let slot = &mut self.frames[(self.next % FRAMES as u64) as usize];
        slot.clear();
        slot.extend_from_slice(frame);
        self.next += 1;
    }

    /// The next frame at `cursor`, and how many were missed before it;
    /// advances the cursor. None when the socket has read everything.
    pub fn take(&self, cursor: &mut u64) -> Option<(u64, &[u8])> {
        let oldest = self.next.saturating_sub(FRAMES as u64);
        let missed = oldest.saturating_sub(*cursor);
        *cursor = (*cursor).max(oldest);
        if *cursor >= self.next {
            return None;
        }
        let frame = &self.frames[(*cursor % FRAMES as u64) as usize];
        *cursor += 1;
        Some((missed, frame))
    }
}
