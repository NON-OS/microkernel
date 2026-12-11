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

use core::ptr;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

const SERVICE: &[u8] = b"policy";
const HDR_LEN: usize = 12;
const OP_GET: u16 = 0x0001;
const FIELD_CLOCK_FORMAT24: u32 = 0x0118;
const KIND_BOOL: u8 = 1;
const E_OK: u16 = 0;
const REPLY_TIMEOUT_MS: u64 = 64;

/// What one read of the clock format found.
pub enum Read {
    /// No policy store is registered: nothing was waited on.
    Absent,
    /// The store is registered but did not answer within the reply timeout.
    Silent,
    /// The store answered: the value, or None when it holds none.
    Answered(Option<bool>),
}

pub fn clock_24h(port_slot: &mut u32) -> Read {
    if *port_slot == 0 {
        let mut port = 0u32;
        let rc = service_lookup_into(&SERVICE, Some(&mut port), None);
        if rc < 0 || port == 0 {
            return Read::Absent;
        }
        *port_slot = port;
    }
    let mut tx = [0u8; HDR_LEN];
    tx[0..2].copy_from_slice(&OP_GET.to_le_bytes());
    tx[2..6].copy_from_slice(&FIELD_CLOCK_FORMAT24.to_le_bytes());
    tx[6] = KIND_BOOL;
    let mut rx = [0u8; HDR_LEN + 4];
    let n = ipc_call(*port_slot as u64, &tx, &mut rx[..], REPLY_TIMEOUT_MS);
    if n < HDR_LEN as i64 {
        *port_slot = 0;
        return Read::Silent;
    }
    let status = u16::from_le_bytes([rx[8], rx[9]]);
    if status != E_OK || rx[6] != KIND_BOOL || n < (HDR_LEN + 1) as i64 {
        return Read::Answered(None);
    }
    Read::Answered(Some(rx[HDR_LEN] != 0))
}
