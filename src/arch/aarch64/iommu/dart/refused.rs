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

//! The DARTs a boot refused, together by what their registers read: the
//! panel keeps few lines at a stop, and a DART that reads as its neighbour
//! does was refused for the same reason.

extern crate alloc;

use alloc::vec::Vec;

/// PARAMS3, PARAMS4 and PROTECT, as read.
pub type Words = [u32; 3];

pub struct Group {
    pub words: Words,
    /// The windows of the DARTs that read so, in tree order.
    pub bases: Vec<u64>,
}

/// The groups, each where its first DART was refused.
#[derive(Default)]
pub struct Refused(pub Vec<Group>);

impl Refused {
    pub fn add(&mut self, base: u64, words: Words) {
        match self.0.iter_mut().find(|g| g.words == words) {
            Some(group) => group.bases.push(base),
            None => self.0.push(Group { words, bases: alloc::vec![base] }),
        }
    }

    pub fn first(&self) -> Option<(u64, Words)> {
        self.0.first().and_then(|g| Some((*g.bases.first()?, g.words)))
    }
}
