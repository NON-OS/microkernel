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

//! How many live objects each process has made. The object pool is shared
//! (`objects::OBJECTS`), so one process making all it could would leave
//! none for any other: each may make at most its limit, and an object it
//! made counts against it until the object is freed, even once every
//! capability to it has been handed to another process.

use alloc::vec::Vec;

/// Objects a process may have made and not yet freed.
pub const DEFAULT_LIMIT: u32 = 64;
/// The limit of a process that answers other processes: one holding
/// RegisterService, whose clients each need endpoints of their own.
pub const SERVICE_LIMIT: u32 = 1024;
/// RegisterService bit in the capability word, which a table class
/// mask is (capabilities/types/defs.rs).
const REGISTER_SERVICE: u32 = 10;

/// The limit of a process the class mask of whose table is `mask`: taken from
/// the capabilities its signed manifest grants, not from anything it asks.
pub const fn limit_for(mask: u64) -> u32 {
    if mask >> REGISTER_SERVICE & 1 == 1 {
        SERVICE_LIMIT
    } else {
        DEFAULT_LIMIT
    }
}
/// No maker: an object the holder set up itself.
const NONE: u32 = u32::MAX;

pub struct Quota {
    /// By pid: live objects it made.
    pub count: Vec<u32>,
    /// By object index: the pid that made it.
    pub maker: Vec<u32>,
}

impl Quota {
    pub const fn new() -> Quota {
        Quota { count: Vec::new(), maker: Vec::new() }
    }

    /// Live objects `pid` made.
    pub fn of(&self, pid: u32) -> u32 {
        self.count.get(pid as usize).copied().unwrap_or(0)
    }

    /// Whether `pid` may make one more under `limit`.
    pub fn room(&self, pid: u32, limit: u32) -> bool {
        self.of(pid) < limit
    }

    /// The object at index `i` was made by `pid`.
    pub fn charge(&mut self, pid: u32, i: usize) {
        if self.maker.len() <= i {
            self.maker.resize(i + 1, NONE);
        }
        if self.count.len() <= pid as usize {
            self.count.resize(pid as usize + 1, 0);
        }
        self.maker[i] = pid;
        self.count[pid as usize] += 1;
    }

    /// `pid` is opened for a new process or closed: nothing it made counts
    /// against it any more, and an object it made that is freed later
    /// takes nothing off the count of a process given the pid after it.
    pub fn forget(&mut self, pid: u32) {
        if let Some(c) = self.count.get_mut(pid as usize) {
            *c = 0;
        }
        let mut i = 0;
        while i < self.maker.len() {
            if self.maker[i] == pid {
                self.maker[i] = NONE;
            }
            i += 1;
        }
    }

    /// The object at index `i` is freed: its maker may make another.
    pub fn release(&mut self, i: usize) {
        let Some(m) = self.maker.get_mut(i) else { return };
        let pid = core::mem::replace(m, NONE);
        if let Some(c) = self.count.get_mut(pid as usize) {
            *c = c.saturating_sub(1);
        }
    }
}
