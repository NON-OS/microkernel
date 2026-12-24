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

//! Whether the bound network leads past itself, as net_core judged it from
//! the lookups apps asked (net.core OP_REACH). The bar asks only net_core:
//! nothing goes out of the computer to find out, and nothing is opened.

use nonos_libc::{ipc_call, slice::service::service_lookup_into};

use super::reach_reply::{says_no_internet, HDR_LEN, MAGIC, OP_REACH, VERSION};

const SERVICE: &[u8] = b"net.dhcp.client";
const REPLY_TIMEOUT_MS: u64 = 64;

/// Ask net_core, once the lease is bound.
pub fn no_internet() -> bool {
    let mut port = 0u32;
    let rc = service_lookup_into(SERVICE, Some(&mut port), None);
    if rc < 0 || port == 0 {
        return false;
    }
    let mut tx = [0u8; HDR_LEN];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&OP_REACH.to_le_bytes());
    let mut rx = [0u8; HDR_LEN + 1];
    let n = ipc_call(port as u64, &tx, &mut rx[..], REPLY_TIMEOUT_MS);
    n == (HDR_LEN + 1) as i64 && says_no_internet(&rx)
}
