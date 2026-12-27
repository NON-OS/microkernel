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

//! The device at an address given back to the I2C controller driver: this
//! driver will not drive it, so the controller takes it out of reach and
//! names the other devices declared on its bus.

use nonos_libc::ipc_call;

use crate::i2c_client::seq;
use crate::i2c_client::wire::{HDR_LEN, MAGIC, OP_REFUSE_HID, VERSION};

const CALL_TIMEOUT_MS: u64 = 250;
// Header (20) + status (4).
const MIN_REPLY: usize = HDR_LEN + 4;

/// Give the device at `addr` back; whether the controller took it.
pub fn refuse_hid(port: u32, addr: u8) -> bool {
    let request_id = seq::next();
    let mut tx = [0u8; HDR_LEN + 1];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&OP_REFUSE_HID.to_le_bytes());
    tx[8..16].copy_from_slice(&request_id.to_le_bytes());
    tx[16..20].copy_from_slice(&1u32.to_le_bytes());
    tx[HDR_LEN] = addr;
    let mut rx = [0u8; 32];
    if !super::gate::may_call() {
        return false;
    }
    let got = ipc_call(port as u64, &tx, &mut rx[..], CALL_TIMEOUT_MS);
    super::gate::record(got);
    got >= MIN_REPLY as i64
        && u32::from_le_bytes([rx[0], rx[1], rx[2], rx[3]]) == MAGIC
        && rx.get(8..16) == Some(&request_id.to_le_bytes()[..])
        && i32::from_le_bytes([rx[20], rx[21], rx[22], rx[23]]) == 0
}
