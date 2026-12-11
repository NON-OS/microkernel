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

//! Socket table queries: `with` runs a closure on one socket, `first` and
//! `count` select by a predicate.

use crate::sockets::SocketKey;

use super::types::{Socket, Table};

impl Table {
    pub fn with<F, R>(&self, key: SocketKey, f: F) -> Option<R>
    where
        F: FnOnce(&mut Socket) -> R,
    {
        let mut g = self.inner.lock();
        for s in g.iter_mut().flatten() {
            if s.key.handle == key.handle && s.key.pid == key.pid {
                return Some(f(s));
            }
        }
        None
    }

    /// The first socket `f` picks, as it stands.
    pub fn first(&self, f: impl Fn(&Socket) -> bool) -> Option<Socket> {
        self.inner.lock().iter().flatten().find(|s| f(s)).copied()
    }

    /// How many sockets `f` picks.
    pub fn count(&self, f: impl Fn(&Socket) -> bool) -> usize {
        self.inner.lock().iter().flatten().filter(|s| f(s)).count()
    }
}
