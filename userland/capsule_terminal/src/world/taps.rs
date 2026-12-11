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

//! On a busy machine key events reach the window late. A tap let go before
//! any frame walked it is owed a walk as long as it was held; a key let go
//! after a frame walked past that moment has the extra taken back. So the
//! figure walks as long as the key was held, however late its events come.

use super::held::UP;

/// Maximum correction for one direction in a frame, in seconds.
const CATCHUP_LIMIT: f32 = 1.0;

#[derive(Default)]
pub struct Held {
    pub bits: u8,
    /// When each key went down, the keys a frame has walked since, and the
    /// time the last frame walked to, all in uptime nanoseconds.
    down_ns: [u64; 4],
    walked: u8,
    at_ns: u64,
    /// Owed walks: the key and seconds, negative to take a late let-go back.
    pub owed: [(u8, f32); 4],
    /// Where a click sent the figure, the place to use there, and whether
    /// it was east of the figure when sent.
    pub goal: Option<(f32, Option<nonos_scene::Spot>, bool)>,
}

fn place(bit: u8) -> usize {
    (bit.max(UP).trailing_zeros() as usize).min(3)
}

impl Held {
    pub fn down(&mut self, bit: u8, at_ns: u64) {
        if bit != 0 && self.bits & bit == 0 {
            (self.bits, self.walked) = (self.bits | bit, self.walked & !bit);
            self.down_ns[place(bit)] = at_ns;
        }
    }

    pub fn up(&mut self, bit: u8, at_ns: u64) {
        if bit == 0 || self.bits & bit == 0 {
            return;
        }
        self.bits &= !bit;
        let index = place(bit);
        let held = at_ns.saturating_sub(self.down_ns[index]) as f32 / 1.0e9;
        let secs = match (self.walked & bit == 0, at_ns) {
            (true, 0) => 0.1,
            (true, _) => held.clamp(0.0, CATCHUP_LIMIT),
            // Walked past its let-go by a late event: taken back.
            (false, t) if t != 0 && self.at_ns > t => {
                -((self.at_ns - t) as f32 / 1.0e9).min(CATCHUP_LIMIT)
            }
            _ => return,
        };
        let pending = self.owed[index].1 + secs;
        self.owed[index] = (bit, pending.clamp(-CATCHUP_LIMIT, CATCHUP_LIMIT));
    }

    pub fn walked(&mut self, now_ns: u64) {
        (self.walked, self.at_ns) = (self.walked | self.bits, now_ns);
    }

    pub fn clear(&mut self) {
        *self = Held::default();
    }
}
