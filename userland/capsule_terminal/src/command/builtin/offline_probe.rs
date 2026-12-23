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

//! Asks the DHCP client whether this machine has an address, for the offline
//! gate (offline_gate.rs). The question the side rail asks, with the same
//! short wait: the client answers it at once when it is free.

use alloc::vec::Vec;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use super::offline_gate::{offline_line, LeaseSeen, STATE_NO_CARD, STATE_NO_LEASE};
use crate::rail::net_decode::{decode_lease, HDR_LEN, REPLY_LEN, REPLY_MIN};

const SERVICE: &[u8] = b"net.dhcp.client";
const MAGIC: u32 = 0x4E44_4843;
const OP_LEASE_STATUS: u16 = 3;
const TIMEOUT_MS: u64 = 100;

/// Why `command` sends nothing now, or None when it may go ahead.
pub fn offline(command: &[u8]) -> Option<Vec<u8>> {
    offline_line(command, lease_seen())
}

fn lease_seen() -> LeaseSeen {
    let mut port = 0u32;
    let mut pid = 0u32;
    let rc = service_lookup_into(SERVICE.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        return LeaseSeen::NoClient;
    }
    let mut tx = [0u8; HDR_LEN];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&OP_LEASE_STATUS.to_le_bytes());
    let mut rx = [0u8; REPLY_LEN];
    let n = ipc_call(port as u64, &tx, &mut rx[..], TIMEOUT_MS);
    if n < REPLY_MIN as i64 {
        return LeaseSeen::Silent;
    }
    if rx[HDR_LEN] == STATE_NO_CARD {
        return LeaseSeen::NoCard;
    }
    if rx[HDR_LEN] == STATE_NO_LEASE {
        return LeaseSeen::NoLease;
    }
    if decode_lease(&rx[..n as usize]).up {
        LeaseSeen::Bound
    } else {
        LeaseSeen::Unbound
    }
}
