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

//! The connects cancel_tests.rs parks, and net.core played by the shim,
//! keeping which transports it was asked to close.

use std::sync::{Arc, Mutex};

use nonos_libc::set_responder;

use super::table::Pending;
use crate::protocol::OP_CONNECT;
use crate::sockets::SocketKey;

const NTCP: u32 = 0x4E54_4350;

pub(super) fn parked(pid: u32, handle: u32, transport: u32, ipc: u64) -> Pending {
    Pending {
        ipc,
        op: OP_CONNECT,
        request_id: 40 + handle,
        key: SocketKey { pid, handle },
        transport,
        ip: [10, 0, 2, 2],
        port: 80,
        deadline_ms: i64::MAX,
    }
}

/// net.core's CLOSE, kept: the transports closed.
pub(super) fn net_core() -> Arc<Mutex<Vec<u32>>> {
    let closed = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&closed);
    set_responder(move |_ep, req| {
        let op = u16::from_le_bytes([req[6], req[7]]);
        if op == 7 {
            keep.lock().unwrap().push(u32::from_le_bytes([req[20], req[21], req[22], req[23]]));
        }
        let mut r = vec![0u8; 20];
        r[0..4].copy_from_slice(&NTCP.to_le_bytes());
        r[4..6].copy_from_slice(&1u16.to_le_bytes());
        r[6..8].copy_from_slice(&op.to_le_bytes());
        r
    });
    closed
}
