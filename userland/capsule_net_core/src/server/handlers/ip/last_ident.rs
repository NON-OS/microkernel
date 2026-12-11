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

//! The ICMP identifier of the last send packed with the pid of its sender, so a poll
//! reaches that socket only for the process that sent it.

use core::sync::atomic::{AtomicU64, Ordering};

/// The identifier the last send bound the socket to, and who sent it.
///
/// A poll carries only a protocol byte, so it has no identifier of its own to
/// bind with. Remembering what was last sent is what lets a poll reach the
/// same socket the request went out on. The sender is kept with it: any
/// process holding the endpoint of net.ip may poll, and the replies to one
/// process echo (the host that answered, and the payload) are that
/// process alone. A poll from anyone else finds nothing, and does not
/// take the reply away from the process waiting for it. Zero means nothing
/// has been sent yet.
static LAST: AtomicU64 = AtomicU64::new(0);

/// `ident` was sent by `pid`.
pub fn remember_ident(pid: u32, ident: u16) {
    LAST.store(pack(pid, ident), Ordering::Relaxed);
}

/// The identifier `pid` last sent with, if the last send was `pid`.
pub fn last_ident(pid: u32) -> Option<u16> {
    owned_by(LAST.load(Ordering::Relaxed), pid)
}

pub fn pack(pid: u32, ident: u16) -> u64 {
    (u64::from(pid) << 16) | u64::from(ident)
}

/// The identifier in `last` when `pid` sent it; none for an unsent slot or
/// another sender.
pub fn owned_by(last: u64, pid: u32) -> Option<u16> {
    let (owner, ident) = ((last >> 16) as u32, last as u16);
    (last != 0 && ident != 0 && owner == pid).then_some(ident)
}
