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
//! the lookups apps asked (net.core OP_REACH), and whether it wants the
//! person to sign in on a page of its own first (OP_SIGN_IN). Settings only
//! asks net_core: nothing goes out of the computer to find out, and no page
//! is opened for the person.

use super::net_poll::LEASE_TIMEOUT_MS;
use nonos_libc::{ipc_call, slice::service::service_lookup_into};

const NET_DHCP_SERVICE: &[u8] = b"net.dhcp.client";
const MAGIC_NDHC: u32 = 0x4E44_4843;
const OP_REACH: u16 = 6;
const OP_SIGN_IN: u16 = 8;
const HDR_LEN: usize = 20;
/// net_core's byte for a network nothing past answers.
pub const NO_INTERNET: u8 = 2;

/// Whether the reach byte `body` says no internet. An old net_core, or no
/// answer, says nothing, and the row stays "Connected".
pub fn says_no_internet(body: &[u8]) -> bool {
    body.first() == Some(&NO_INTERNET)
}

/// Whether the sign-in byte `body` says the network wants a sign-in. An old
/// net_core, which has no such answer, says nothing.
pub fn says_sign_in(body: &[u8]) -> bool {
    body.first() == Some(&1)
}

/// Ask net_core, once a lease is bound.
pub fn no_internet() -> bool {
    ask(OP_REACH).is_some_and(|b| says_no_internet(&[b]))
}

/// Ask net_core, once no internet is known.
pub fn wants_sign_in() -> bool {
    ask(OP_SIGN_IN).is_some_and(|b| says_sign_in(&[b]))
}

/// net_core's one-byte answer to `op`, or none.
fn ask(op: u16) -> Option<u8> {
    let mut port: u32 = 0;
    let rc = service_lookup_into(NET_DHCP_SERVICE, Some(&mut port), None);
    if rc != 0 || port == 0 {
        return None;
    }
    let mut req = [0u8; HDR_LEN];
    req[0..4].copy_from_slice(&MAGIC_NDHC.to_le_bytes());
    req[4..6].copy_from_slice(&1u16.to_le_bytes());
    req[6..8].copy_from_slice(&op.to_le_bytes());
    let mut resp = [0u8; HDR_LEN + 1];
    let n = ipc_call(port as u64, &req, &mut resp[..], LEASE_TIMEOUT_MS);
    let errno = u16::from_le_bytes([resp[8], resp[9]]);
    (n == (HDR_LEN + 1) as i64 && errno == 0).then_some(resp[HDR_LEN])
}
