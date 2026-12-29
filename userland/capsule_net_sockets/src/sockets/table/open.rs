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

//! `Table::open`: a new socket with the next handle, refused once a process
//! holds PER_PID_MAX sockets or no slot is free.

use core::sync::atomic::Ordering;

use crate::sockets::{Kind, SocketKey};

use super::types::{Socket, Table, PER_PID_MAX};

impl Table {
    pub fn open(&self, pid: u32, kind: Kind) -> Option<SocketKey> {
        let mut g = self.inner.lock();
        if g.iter().flatten().filter(|s| s.key.pid == pid).count() >= PER_PID_MAX {
            return None;
        }
        let handle = self.next_handle.fetch_add(1, Ordering::Relaxed);
        let key = SocketKey { pid, handle };
        for slot in g.iter_mut() {
            if slot.is_none() {
                *slot = Some(Socket::new(key, kind));
                return Some(key);
            }
        }
        None
    }
}

impl Socket {
    pub fn new(key: SocketKey, kind: Kind) -> Self {
        Self {
            key,
            kind,
            local: None,
            remote: None,
            transport_handle: 0,
            tunnel: false,
            tunnel_level: 0,
            bound: false,
            listening: false,
            looped: false,
            here_only: false,
        }
    }
}
