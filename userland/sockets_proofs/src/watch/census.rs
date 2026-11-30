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
//! What the bound proofs count in the watch table and no service needs:
//! how many waiters hold state, and whether one has a doorbell out. A
//! sibling of the mounted table, so it reads the fields the table keeps
//! for its own module and nothing is widened for a test.

use super::table::Watches;

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    /// The number of waiters with state.
    pub fn waiters(&self) -> usize {
        self.waiters.iter().flatten().count()
    }

    /// Whether `tid` has a doorbell outstanding.
    pub fn outstanding(&mut self, tid: u32) -> Option<u64> {
        self.waiter(tid).and_then(|w| w.outstanding)
    }
}
