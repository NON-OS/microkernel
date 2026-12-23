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

//! Bound UDP ports: up to 16 sockets keyed by owner pid and port, one owner per
//! port, with reaping of ended owners and a full reset.

mod table;

use alloc::vec::Vec;

use smoltcp::iface::SocketHandle;
use spin::Mutex;

use table::Ports;

pub const MAX_UDP_SOCKETS: usize = 16;

static TABLE: Mutex<Ports<SocketHandle, MAX_UDP_SOCKETS>> = Mutex::new(Ports::new());

/// What a bind came to in the table.
pub enum Placed {
    Bound,
    /// Some client, perhaps one that ended, holds the port.
    InUse,
    Full,
}

pub fn insert(owner_pid: u32, local_port: u16, handle: SocketHandle) -> Placed {
    let mut table = TABLE.lock();
    if table.holds(local_port) {
        return Placed::InUse;
    }
    if !table.insert(owner_pid, local_port, handle) {
        return Placed::Full;
    }
    drop(table);
    // A new bind never inherits a watch left on the port by an old one.
    crate::watch::unwatch(crate::watch::key::Watched::Udp { owner: owner_pid, port: local_port });
    Placed::Bound
}

pub fn get(owner_pid: u32, local_port: u16) -> Option<SocketHandle> {
    TABLE.lock().get(owner_pid, local_port)
}

pub fn remove(owner_pid: u32, local_port: u16) {
    TABLE.lock().remove(owner_pid, local_port)
}

/// Take out the ports of every client `alive` says has ended.
pub fn take_ended(alive: impl Fn(u32) -> bool) -> Vec<SocketHandle> {
    TABLE.lock().take_ended(alive)
}

/// Take out every port, for the caller to unbind: the route is no longer
/// Direct, and a port takes datagrams in from anyone only on Direct.
pub fn take_all() -> Vec<SocketHandle> {
    TABLE.lock().take_ended(|_| false)
}

/// Forget every bound port. A rebuilt stack has a new socket set: a handle
/// from the old one names some other client socket in it, or a socket of
/// the wrong kind, or none, and smoltcp panics on the last two.
pub fn forget_all() {
    TABLE.lock().forget_all()
}
