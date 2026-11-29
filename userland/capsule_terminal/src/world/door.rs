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

//! Stepping into the console and back out. Stepping in, a frame grows from
//! the console's screen until it is the whole window, and then the shell
//! is there; stepping out, it shrinks back into the console. It eases to
//! rest in 280 ms and does not bounce: a state change, not a show.

use super::World;

pub(super) const DOOR_MS: i64 = 280;

pub struct Door {
    pub(super) start_ms: i64,
    pub(super) entering: bool,
    pub(super) from: (usize, usize),
}

impl World {
    /// Start stepping into the console (`entering`) or back out to it.
    pub(super) fn open_door(&mut self, entering: bool, now_ms: i64) {
        let from = self.scene.as_ref().map_or((0, 0), |s| s.console_cell());
        self.door = Some(Door { start_ms: now_ms, entering, from });
        (self.on, self.held) = (true, 0);
        self.cells.clear();
    }

    /// Some(true) while the door moves; at its end the shell is in front
    /// (stepping in) or the world is (stepping out). None with no door.
    pub(super) fn door_tick(&mut self, now_ms: i64) -> Option<bool> {
        let d = self.door.as_ref()?;
        if now_ms - d.start_ms < DOOR_MS {
            return Some(true);
        }
        if d.entering {
            (self.on, self.cells) = (false, alloc::vec::Vec::new());
        }
        self.door = None;
        Some(true)
    }
}
