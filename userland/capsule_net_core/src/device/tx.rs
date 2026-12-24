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

//! `send_frame`: notes the frame in the sent ledger, then sends it in one
//! OP_TX_PACKET call; true only on a 4-byte reply with a non-negative status.

use alloc::vec;

use nonos_libc::ipc_call;

use super::tx_seq::next_rid;
use crate::device::DEVICE_CALL_MS;
use crate::protocol::header::{parse_response, write_request};
use crate::protocol::ops::{HDR_LEN, OP_TX_PACKET};

/// Hands `frame` to the NIC at `port`, counted in the sent ledger first, so
/// no frame leaves that the ledger does not hold.
///
/// By design a frame the NIC then refuses, or never answers for, stays
/// counted: the ledger says what may have left this machine, and counting
/// after the reply would miss a frame the NIC sent and whose answer was
/// lost. It may count a frame that did not leave, never miss one that did.
pub fn send_frame(port: u32, frame: &[u8]) -> bool {
    crate::sent::note(frame);
    let total = HDR_LEN + frame.len();
    let mut req = vec![0u8; total];
    if write_request(&mut req, OP_TX_PACKET, next_rid(), frame.len() as u32).is_none() {
        return false;
    }
    req[HDR_LEN..total].copy_from_slice(frame);
    let mut resp = [0u8; HDR_LEN + 4];
    let n = ipc_call(port as u64, &req[..total], &mut resp[..], DEVICE_CALL_MS);
    if n < 0 {
        return false;
    }
    let got = n as usize;
    if got < HDR_LEN + 4 {
        return false;
    }
    let view = &resp[..got.min(resp.len())];
    let (op, _, plen) = match parse_response(view) {
        Some(v) => v,
        None => return false,
    };
    if op != OP_TX_PACKET || plen as usize != 4 {
        return false;
    }
    let status = i32::from_le_bytes([
        view[HDR_LEN],
        view[HDR_LEN + 1],
        view[HDR_LEN + 2],
        view[HDR_LEN + 3],
    ]);
    status >= 0
}
