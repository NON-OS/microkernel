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

//! The DHCP lease of Query net_core. It registers `net.dhcp.client` only after binding
//! an interface, so a failed lookup means the stack bound nothing.

use super::lease::NetStatus;
use super::lease_read::decode;
use super::net_poll::LEASE_TIMEOUT_MS;
use core::ptr;
use nonos_libc::{ipc_call, slice::service::service_lookup_into};

const NET_DHCP_SERVICE: &[u8] = b"net.dhcp.client";

const MAGIC_NDHC: u32 = 0x4E44_4843;

const OP_LEASE_STATUS: u16 = 3;

const HDR_LEN: usize = 20;

/// Query net_core for its lease. `Down` when the service is not registered;
/// otherwise the bound port and any address it holds.
pub fn net_status() -> NetStatus {
    let mut port: u32 = 0;
    let rc = service_lookup_into(&NET_DHCP_SERVICE, Some(&mut port), None);
    if rc != 0 || port == 0 {
        return NetStatus::NoService;
    }
    let mut req = [0u8; HDR_LEN];
    req[0..4].copy_from_slice(&MAGIC_NDHC.to_le_bytes());
    req[4..6].copy_from_slice(&1u16.to_le_bytes());
    req[6..8].copy_from_slice(&OP_LEASE_STATUS.to_le_bytes());
    let mut resp = [0u8; HDR_LEN + 22];
    let n = ipc_call(port as u64, &req, &mut resp[..], LEASE_TIMEOUT_MS);
    if n < (HDR_LEN + 22) as i64 {
        return NetStatus::NoReply;
    }
    decode(&resp[HDR_LEN..])
}
