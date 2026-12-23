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
//! rest in 280 ms and does not bounce: a state change, not a show. With
//! reduced motion asked for it takes no time at all (door_time).

use super::World;

#[path = "door_time.rs"]
mod door_time;
use door_time::door_ms;

pub struct Door {
    pub(super) start_ms: i64,
    /// How long this step takes, fixed when it starts.
    pub(super) ms: i64,
    pub(super) entering: bool,
}

impl World {
    /// Start stepping into the console (`entering`) or back out to it.
    pub(super) fn open_door(&mut self, entering: bool, now_ms: i64) {
        self.door = Some(Door { start_ms: now_ms, ms: door_ms(), entering });
        self.on = true;
        self.held.clear();
        self.cells.clear();
        if entering {
            self.close_pages();
        }
        super::work::note::door(entering);
    }

    /// Step into the shell at once, with no door to watch: a key typed in
    /// the world is for the shell's line (`typed`), so the shell must be in
    /// front before it lands.
    pub(super) fn step_in_now(&mut self) {
        self.close_pages();
        super::work::note::door(true);
        super::work::note::door_done(true);
        (self.on, self.door, self.cells) = (false, None, alloc::vec::Vec::new());
        self.held.clear();
    }

    /// Some(true) while the door moves; at its end the shell is in front
    /// (stepping in) or the world is (stepping out). None with no door.
    pub(super) fn door_tick(&mut self, now_ms: i64) -> Option<bool> {
        let d = self.door.as_ref()?;
        if now_ms - d.start_ms < d.ms {
            return Some(true);
        }
        super::work::note::door_done(d.entering);
        if d.entering {
            (self.on, self.cells) = (false, alloc::vec::Vec::new());
        }
        self.door = None;
        Some(true)
    }

    /// Step to the world (`world`) or into the shell, as Ctrl+` does. False
    /// when that is already in front.
    pub fn step_to(&mut self, world: bool) -> bool {
        if world == self.on {
            return false;
        }
        self.open_door(self.on, nonos_libc::mk_uptime_ms());
        true
    }
}
