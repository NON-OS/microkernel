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
//! A socket that goes while its connect waits: closed by another thread of
//! its owner, or reaped with its owner. The thread blocked in the connect is
//! answered at once, not when the handshake resolves or its deadline passes,
//! and the half-open connection under it is let go then too.

extern crate alloc;

use alloc::vec::Vec;

use crate::clients::tcp;
use crate::protocol::E_NO_TRANSPORT;
use crate::server::respond::respond_to;
use crate::sockets::SocketKey;
use crate::state;

use super::table::PENDING;

/// Answer and drop every connect waiting on `key`: how many there were.
pub fn cancel(key: SocketKey) -> usize {
    let gone: Vec<_> = {
        let mut list = PENDING.lock();
        let (gone, keep) = core::mem::take(&mut *list).into_iter().partition(|p| p.key == key);
        *list = keep;
        gone
    };
    let mut tx = [0u8; 20];
    for p in &gone {
        let _ = tcp::close(state::tcp(), p.transport);
        let _ = respond_to(p.ipc, p.op, E_NO_TRANSPORT, p.request_id, &mut tx);
    }
    gone.len()
}
