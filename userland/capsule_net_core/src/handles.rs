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

//! Client socket handles: a table of up to 32 smoltcp sockets keyed by owner pid,
//! with passive (listener-taken) entries, reaping of ended owners and a full reset.

mod table;

use alloc::vec::Vec;

use nonos_libc::{mk_uptime_ms, random_fill};

use smoltcp::iface::SocketHandle;
use spin::Mutex;

use table::Handles;

pub const MAX_SOCKETS: usize = 32;

static TABLE: Mutex<Handles<SocketHandle, MAX_SOCKETS>> = Mutex::new(Handles::new());

/// The table, its era begun: drawn, so the handles of a net.core that
/// restarted are not those of the one before it.
fn table() -> spin::MutexGuard<'static, Handles<SocketHandle, MAX_SOCKETS>> {
    let mut t = TABLE.lock();
    if t.era() == 0 {
        let mut drawn = [0u8; 2];
        if random_fill(&mut drawn) != 2 {
            drawn = (mk_uptime_ms() as u16).to_le_bytes();
        }
        t.begin_era(u16::from_le_bytes(drawn));
    }
    t
}

pub fn alloc(owner_pid: u32, handle: SocketHandle) -> Option<u32> {
    let index = table().alloc(owner_pid, handle)?;
    fresh(owner_pid, index);
    Some(index)
}

pub fn alloc_passive(owner_pid: u32, handle: SocketHandle) -> Option<u32> {
    let index = table().alloc_passive(owner_pid, handle)?;
    fresh(owner_pid, index);
    Some(index)
}

/// A new connection never inherits a watch left on its handle number by
/// one that went before it (a close, or a stack rebuilt under it).
fn fresh(owner: u32, index: u32) {
    crate::watch::unwatch(crate::watch::key::Watched::Conn { owner, index });
}

/// The connections listeners took that are still held.
/// Every held connection that `may_stay` (its owner, its socket, whether a
/// listener took it) refuses.
pub fn refused_by(may_stay: impl Fn(u32, SocketHandle, bool) -> bool) -> Vec<SocketHandle> {
    TABLE.lock().each().filter(|&(o, h, p)| !may_stay(o, h, p)).map(|e| e.1).collect()
}

pub fn is_passive(index: u32, sender_pid: u32) -> bool {
    TABLE.lock().is_passive(index, sender_pid)
}

pub fn get(index: u32, sender_pid: u32) -> Option<SocketHandle> {
    TABLE.lock().get(index, sender_pid)
}

pub fn free(index: u32, sender_pid: u32) {
    TABLE.lock().free(index, sender_pid)
}

/// Take out the connections of every client `alive` says has ended.
pub fn take_ended(alive: impl Fn(u32) -> bool) -> Vec<SocketHandle> {
    TABLE.lock().take_ended(alive)
}

/// Forget every connection. A rebuilt stack has a new socket set: a handle
/// from the old one names some other client socket in it, or a socket of
/// the wrong kind, or none, and smoltcp panics on the last two.
pub fn forget_all() {
    TABLE.lock().forget_all()
}
