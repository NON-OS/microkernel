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

//! The finding of the family for the process a pidfd_open names, lent to the
//! guest answering it: only the family sees every process, its threads and
//! the zombies their parents hold.

use nonos_libc::ForeignFrame;

use super::super::family::Family;
use crate::linux::abi::nr_sig as ns;
use crate::linux::call::pidfd::life::Life;
use crate::linux::call::pidfd::Found;
use crate::linux::guest::Guest;

impl Family {
    pub(in super::super) fn lend_pidfd(&mut self, i: usize, frame: &ForeignFrame) {
        if frame.nr == ns::PIDFD_OPEN {
            self.guests[i].pidfd_found = found(&self.guests, frame.arg0 as u32);
        }
    }
}

/// Kernel pid `k` as the family holds it.
fn found(guests: &[Guest], k: u32) -> Found {
    if guests.iter().any(|g| g.pid == k) {
        Found::Leader(Life::Running)
    } else if guests.iter().any(|g| g.threads.contains(&k)) {
        Found::Thread
    } else if guests.iter().any(|g| g.ended.iter().any(|e| e.0 == k)) {
        Found::Leader(Life::Ended)
    } else {
        Found::Nowhere
    }
}
