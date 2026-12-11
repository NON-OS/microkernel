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

//! Who has heard from whom: for each receiving process, the pids it has
//! taken a message from, newest last, at most `KEEP`. MkCapCheck answers
//! about a process only to one that has heard from it (`check_gate.rs`), so
//! a server can still gate the sender of a request it holds, and a process
//! that never received from a pid learns nothing about it. Pure: the locked
//! table is `heard_table.rs`; host tests run this as the kernel does.

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// Senders kept per receiver. A server answers a request soon after it
/// takes it, and this many outlive any queue of requests in flight.
pub(crate) const KEEP: usize = 64;

#[derive(Default)]
pub(crate) struct Heard {
    by_receiver: BTreeMap<u32, Vec<u32>>,
}

impl Heard {
    pub(crate) const fn new() -> Self {
        Heard { by_receiver: BTreeMap::new() }
    }

    /// `receiver` took a message from `sender`. A kernel sender (0) is no
    /// process and is never kept.
    pub(crate) fn note(&mut self, receiver: u32, sender: u32) {
        if sender == 0 || sender == receiver {
            return;
        }
        let list = self.by_receiver.entry(receiver).or_default();
        list.retain(|&p| p != sender);
        if list.len() == KEEP {
            list.remove(0);
        }
        list.push(sender);
    }

    pub(crate) fn heard(&self, receiver: u32, sender: u32) -> bool {
        self.by_receiver.get(&receiver).is_some_and(|l| l.contains(&sender))
    }

    /// `pid` ended: nothing it heard is kept, and no one keeps having heard
    /// from it, so a later process given the same pid starts unknown.
    pub(crate) fn forget(&mut self, pid: u32) {
        self.by_receiver.remove(&pid);
        for l in self.by_receiver.values_mut() {
            l.retain(|&p| p != pid);
        }
    }
}
