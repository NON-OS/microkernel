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

//! Any number of sessions hold a destination at once (NKA-2026-154): the
//! handler `OP_SET_DESTINATION` runs as it ships against the one session
//! table of the capsule, and a second session is no longer turned away.
//!
//! The helpers here open sessions on that shared table and ask the handlers
//! for a proof; every proof that touches the table holds `hold` throughout.

use std::sync::MutexGuard;

use crate::protocol::{E_OK, OP_SET_DESTINATION};
use crate::server::handlers::set_destination;
use crate::server::parse_req::Request;
use crate::state::{Gateway, Transport, TABLE};

const A: u32 = 71;
const B: u32 = 72;

/// One proof at a time over the shared table, key store and pools, and over
/// the replies the stand-in for the kernel keeps.
pub(crate) fn hold() -> MutexGuard<'static, ()> {
    let held = nonos_libc::serial();
    let _ = nonos_libc::take_replies();
    held
}

/// Open a session for `pid` on the shared table, and give its id.
pub(crate) fn open(pid: u32) -> u32 {
    let gateway = Gateway {
        ip: [10, 0, 0, 9],
        port: 1789,
        stream: 1,
        transport: Transport::RawTcp,
        identity: [0; 32],
        tls: None,
    };
    {
        let _slot = crate::wipes::key_slot_tests::SLOT.lock().unwrap_or_else(|e| e.into_inner());
        TABLE.lock().set_gateway(gateway);
    }
    match TABLE.lock().open(pid, [7; 32]) {
        Ok(id) => id,
        Err(_) => panic!("a session opens"),
    }
}

/// Call a handler as `pid` with `body`, and give the reply code it answered.
pub(crate) fn ask(
    pid: u32,
    op: u16,
    body: &[u8],
    handle: fn(u32, &Request, &[u8], &mut [u8]),
) -> u16 {
    let mut tx = vec![0u8; 256];
    handle(pid, &Request { op, request_id: 9 }, body, &mut tx);
    u16::from_le_bytes([tx[8], tx[9]])
}

/// Bind the session `id` of `pid` to a destination of all `fill` bytes.
pub(crate) fn bind(pid: u32, id: u32, fill: u8) -> u16 {
    let mut body = id.to_le_bytes().to_vec();
    body.extend_from_slice(&[fill; 96]);
    ask(pid, OP_SET_DESTINATION, &body, set_destination::handle)
}

#[test]
fn two_sessions_hold_destinations_at_once() {
    let _held = hold();
    let (a, b) = (open(A), open(B));
    let first = bind(A, a, 0xA1);
    let second = bind(B, b, 0xB2);
    TABLE.lock().close(A, a);
    TABLE.lock().close(B, b);
    assert_eq!(first, E_OK, "the first session binds");
    assert_eq!(second, E_OK, "a second session binds while the first still holds one");
}
