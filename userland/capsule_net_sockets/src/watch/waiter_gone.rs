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
//! For a service that rings threads it does not own (net.sockets rings
//! its clients' threads): a waiter thread that is gone takes its watches
//! with it, or its doorbell would be retried for as long as its process
//! lives.

use super::table::Watches;

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    /// Drop every watch that rings `tid`, and `tid` with them.
    pub fn forget_waiter(&mut self, tid: u32) {
        for slot in self.watches.iter_mut() {
            if slot.is_some_and(|w| w.waiter == tid) {
                *slot = None;
            }
        }
        self.drop_idle_waiters();
    }
}
