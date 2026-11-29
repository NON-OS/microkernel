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

//! The launch list as last answered, and its generation: the generation moves
//! when, and only when, the entries answered change, so an asker holding the
//! one now is told its list is the shell's still. Pure; held in
//! desktop_proofs.

use alloc::vec::Vec;

use nonos_launch_proto::next_generation;

pub struct LaunchList {
    generation: u32,
    entries: Vec<u8>,
}

impl LaunchList {
    pub const fn new() -> Self {
        Self { generation: 0, entries: Vec::new() }
    }

    /// The generation for a list whose entries are `entries`, as written
    /// after the generation: the one held when they are the ones last
    /// answered, the next one when they are not.
    pub fn settle(&mut self, entries: &[u8]) -> u32 {
        if self.generation == 0 || self.entries != entries {
            self.generation = next_generation(self.generation);
            self.entries.clear();
            self.entries.extend_from_slice(entries);
        }
        self.generation
    }
}

impl Default for LaunchList {
    fn default() -> Self {
        Self::new()
    }
}
