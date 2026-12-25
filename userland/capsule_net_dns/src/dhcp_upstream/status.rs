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

//! `status`: sends net.dhcp OP_LEASE_STATUS and returns the lease DNS address
//! only when the reply is whole, errno 0 and the client is Bound (state 3).
//! A client that does not answer within `LEASE_MS` is no lease, so a lookup
//! that asks again is never held behind it.

use nonos_libc::ipc_call;

/// How long net.dhcp.client has to say its lease.
const LEASE_MS: u64 = 500;

pub fn status(port: u32) -> Option<[u8; 4]> {
    let mut tx = [0u8; 20];
    let mut rx = [0u8; 38];
    tx[0..4].copy_from_slice(&super::DHCP_MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&super::OP_LEASE_STATUS.to_le_bytes());
    tx[12..16].copy_from_slice(&1u32.to_le_bytes());
    let n = ipc_call(port as u64, &tx, &mut rx[..], LEASE_MS);
    if n < 38 || u16::from_le_bytes([rx[8], rx[9]]) != 0 || rx[20] != 3 {
        return None;
    }
    Some([rx[30], rx[31], rx[32], rx[33]])
}
