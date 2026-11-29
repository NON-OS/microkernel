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
//! The E_AGAIN rule, for a service that sees every op its clients make on
//! a watched object (net.sockets): an op that answered "nothing now" in a
//! direction arms that direction again, so its next rise is news.

use super::table::Watches;

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    /// An op on `key` answered E_AGAIN in `dir`: its next rise is news.
    pub fn rearm(&mut self, key: K, dir: u8) {
        if let Some(Some(w)) = self.find(key).map(|i| &mut self.watches[i]) {
            w.armed |= dir & w.interest;
        }
    }
}
