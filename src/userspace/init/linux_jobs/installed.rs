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

//! The listings whose install finished and then left the stage table to
//! make room (evict.rs). Without this the store read a listing that had
//! installed as never asked for and offered Install instead of Open, after
//! the 33rd install of a boot. Only the outcome is kept, not the stage;
//! a new request for the listing takes it out again. Apart from the table
//! so the proofs can hold it (`kernel_proofs`).

extern crate alloc;

use alloc::collections::VecDeque;
use alloc::string::String;

/// More than one boot installs: past it the oldest is let go.
pub(super) const KEPT: usize = 256;

pub(super) struct Installed {
    names: VecDeque<String>,
}

impl Installed {
    pub(super) const fn new() -> Self {
        Self { names: VecDeque::new() }
    }

    /// `name` installed and its stage gave way.
    pub(super) fn remember(&mut self, name: &str) {
        self.forget(name);
        if self.names.len() >= KEPT {
            self.names.pop_front();
        }
        self.names.push_back(String::from(name));
    }

    /// `name` was asked for again: its stage is what the store reads now.
    pub(super) fn forget(&mut self, name: &str) {
        self.names.retain(|n| n != name);
    }

    pub(super) fn holds(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name)
    }
}
