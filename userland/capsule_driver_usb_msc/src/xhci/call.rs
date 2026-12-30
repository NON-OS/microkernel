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

//! One request to driver.xhci0 and its reply.

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::ipc_call;

use super::reply::reply;
use super::window::left_ms;
use super::wire::{BULK_MAX, DATA_AT, HDR_LEN, MAGIC, VERSION};
use crate::protocol::{E_IO, E_TIMEDOUT};

/// Longer than the wait of xHCI for a transfer (5 s) plus its endpoint
/// recovery, so the controller, not this call, says why a transfer failed;
/// shortened to what the open window has left.
const CALL_TIMEOUT_MS: u64 = 12_000;

static SEQ: AtomicU32 = AtomicU32::new(1);

/// Send `op` with `body`, 4 + BULK_MAX bytes at most; the reply lands in
/// `resp`. Returns the data length of the reply after the status word, or the
/// negative status, `E_TIMEDOUT` when the window ran out before or during
/// the call, or `E_IO` when the call or its framing failed. A reply that
/// comes after its call gave up is dropped by the kernel, which matches
/// each reply to its call.
/// A request driver.xhci0 refused untouched is sent again (`asks_again`).
pub fn call(port: u32, op: u16, body: &[u8], resp: &mut [u8]) -> Result<usize, i32> {
    let mut tries = 0;
    loop {
        match once(port, op, body, resp) {
            Err(status) if asks_again(status, tries) => tries += 1,
            got => return got,
        }
    }
}

/// driver.xhci0 answered `E_AGAIN` to a request it took too late to serve
/// in its caller's time: the controller was not touched, so the request is
/// sent again, `AGAIN_MAX` times at most. Each try waits only what the open
/// window has left, and one with nothing left is not sent but fails
/// `E_TIMEDOUT`, so the window bounds the tries as well.
pub const AGAIN_MAX: u32 = 3;
/// The status driver.xhci0 refuses a request it took too late with.
pub const XHCI_E_AGAIN: i32 = -11;

/// Whether a call answered `status`, after `tries` asked again already, is
/// sent once more.
pub const fn asks_again(status: i32, tries: u32) -> bool {
    status == XHCI_E_AGAIN && tries < AGAIN_MAX
}

fn once(port: u32, op: u16, body: &[u8], resp: &mut [u8]) -> Result<usize, i32> {
    let mut req = [0u8; HDR_LEN + 4 + BULK_MAX];
    let total = HDR_LEN + body.len();
    if total > req.len() || resp.len() < DATA_AT {
        return Err(E_IO);
    }
    let wait = left_ms(CALL_TIMEOUT_MS);
    if wait == 0 {
        return Err(E_TIMEDOUT);
    }
    let rid = SEQ.fetch_add(1, Ordering::Relaxed).max(1);
    req[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    req[4..6].copy_from_slice(&VERSION.to_le_bytes());
    req[6..8].copy_from_slice(&op.to_le_bytes());
    req[12..16].copy_from_slice(&rid.to_le_bytes());
    req[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
    req[HDR_LEN..total].copy_from_slice(body);
    let n = ipc_call(port as u64, &req[..total], &mut resp[..], wait);
    super::heard::heard(n != E_TIMEDOUT as i64, wait);
    if n == E_TIMEDOUT as i64 {
        return Err(E_TIMEDOUT);
    }
    reply(resp, n, rid)
}
