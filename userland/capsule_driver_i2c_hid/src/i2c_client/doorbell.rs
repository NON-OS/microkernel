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

//! Whether the GPIO interrupt of the pad is latched, asked of the I2C
//! controller driver with a budget longer than a scheduler tick.

use nonos_libc::ipc_call;

use crate::i2c_client::seq;
use crate::i2c_client::wire::{HDR_LEN, MAGIC, OP_GPIO_DOORBELL, VERSION};

/// The controller driver answers this from one register read, but it is a
/// process of its own and has to be scheduled to do it: a budget shorter than
/// a scheduler tick timed out under ordinary load, and each miss was a kernel
/// `ipc.call unanswered` line.
const CALL_TIMEOUT_MS: u64 = 25;
// Header (20) + status (4) + present (4) + fired (4).
const MIN_REPLY: usize = HDR_LEN + 4 + 8;

/// Ask the host driver whether the pad GPIO interrupt-status bit is latched
/// (a fresh input report is waiting). Returns (present, fired): `present` is
/// false when the platform declared no usable doorbell. The host clears the
/// bit when it reports fired.
pub fn query_doorbell(port: u32) -> Option<(bool, bool)> {
    let request_id = seq::next();
    let mut tx = [0u8; HDR_LEN];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&OP_GPIO_DOORBELL.to_le_bytes());
    tx[8..16].copy_from_slice(&request_id.to_le_bytes());

    let mut rx = [0u8; 48];
    if !super::gate::may_call() {
        return None;
    }
    let got = ipc_call(port as u64, &tx[..HDR_LEN], &mut rx[..], CALL_TIMEOUT_MS);
    super::gate::record(got);
    if got < MIN_REPLY as i64 {
        return None;
    }
    if u32::from_le_bytes([rx[0], rx[1], rx[2], rx[3]]) != MAGIC {
        return None;
    }
    if u64::from_le_bytes(rx[8..16].try_into().ok()?) != request_id {
        return None;
    }
    if i32::from_le_bytes([rx[20], rx[21], rx[22], rx[23]]) != 0 {
        return None;
    }
    let present = u32::from_le_bytes([rx[24], rx[25], rx[26], rx[27]]) != 0;
    let fired = u32::from_le_bytes([rx[28], rx[29], rx[30], rx[31]]) != 0;
    Some((present, fired))
}
