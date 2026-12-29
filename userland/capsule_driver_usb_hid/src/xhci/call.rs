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

//! One call to the xHCI controller driver, and the ways it can fail.

use nonos_libc::ipc_call;

use super::seq;
use super::wire::{parse_response, read_i32, write_request, HDR_LEN, STATUS_LEN};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XhciClientError {
    SendFailed,
    BadResponse,
    BufferTooSmall,
    /// Another class driver holds the port.
    Busy,
    /// driver.xhci0 gave no answer in `CALL_TIMEOUT_MS`: it is wedged, or
    /// came back without the slots it had. The device is taken up afresh.
    TimedOut,
}

/// How long a call waits for driver.xhci0: as long as its other callers wait
/// (capsule_driver_xhci server/late_line.rs), by which time it answers any
/// request it took in time. An interrupt IN read is answered at once, a
/// report or none pending, so this bound only ends a wait for a dead
/// controller driver. With no bound, one that never answered held this
/// driver, and every keyboard and mouse on it, for good.
pub const CALL_TIMEOUT_MS: u64 = 12_000;
const E_TIMEDOUT: i64 = -110;

/// Whether a call failed for no answer, after which the device is taken up
/// afresh (orchestrator/poll/run.rs).
pub fn missed(e: &XhciClientError) -> bool {
    *e == XhciClientError::TimedOut
}

pub fn call(
    port: u32,
    op: u16,
    body: &[u8],
    resp: &mut [u8],
) -> Result<(i32, usize), XhciClientError> {
    let total_req = HDR_LEN + body.len();
    let mut req = [0u8; HDR_LEN + 64];
    if total_req > req.len() {
        return Err(XhciClientError::BufferTooSmall);
    }
    let rid = seq::next();
    if !write_request(&mut req, op, rid, body.len() as u32) {
        return Err(XhciClientError::BufferTooSmall);
    }
    req[HDR_LEN..total_req].copy_from_slice(body);
    let n = ipc_call(port as u64, &req[..total_req], &mut resp[..], CALL_TIMEOUT_MS);
    if n == E_TIMEDOUT {
        return Err(XhciClientError::TimedOut);
    }
    if n < 0 {
        return Err(XhciClientError::SendFailed);
    }
    let (_op, _rid_back, plen) = parse_response(resp).ok_or(XhciClientError::BadResponse)?;
    if resp.len() < HDR_LEN + STATUS_LEN {
        return Err(XhciClientError::BadResponse);
    }
    let status = read_i32(resp, HDR_LEN).ok_or(XhciClientError::BadResponse)?;
    let data_len = plen.saturating_sub(STATUS_LEN as u32) as usize;
    Ok((status, data_len))
}
