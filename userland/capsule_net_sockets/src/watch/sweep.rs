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
//! For a service that walks its watches and reads every level itself
//! after its stack moves (net.core), rather than learning of each change
//! from the op that made it: the level-fall rule, the walk, the count it
//! skips an idle turn by, and forgetting the watches of owners that ended.
//! net.sockets, which sees every op and drops a watch with its socket,
//! does not mount this.

use super::table::Watches;

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    /// Every watch whose key `gone` names (a process that went, a service
    /// that restarted), and every waiter left watching nothing.
    pub fn forget(&mut self, gone: impl Fn(&K) -> bool) {
        for slot in self.watches.iter_mut() {
            if slot.is_some_and(|w| gone(&w.key)) {
                *slot = None;
            }
        }
        self.drop_idle_waiters();
    }

    /// For a service that reads levels itself, after every request and
    /// every turn of its stack (net.core): a direction that fell since the
    /// level read last is armed again, then the level is observed. Reading
    /// at every point a level can change, the service sees each fall and
    /// each rise, so this is the E_AGAIN rule without hooking every op: a
    /// read that drains a socket is a fall, and the next byte is news.
    pub fn observe_level(&mut self, key: K, level: u8) -> Option<u32> {
        let i = self.find(key)?;
        let w = self.watches[i].as_mut()?;
        w.armed |= w.last & !level & w.interest;
        w.last = level;
        self.observe(key, level)
    }

    /// The key watched in slot `i`, for a service that walks its watches
    /// to read each one's level after its stack has moved.
    pub fn key_at(&self, i: usize) -> Option<K> {
        self.watches.get(i).copied().flatten().map(|w| w.key)
    }

    /// The number of live watches: none means a sweep has nothing to do.
    pub fn watching(&self) -> usize {
        self.watches.iter().flatten().count()
    }
}
