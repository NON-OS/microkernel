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

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_policy_proto::{Field, HDR_LEN, POLICY_SERVICE_NAME};

use super::wire::{decode_str, request, REQ_LEN};

/// A name is short, and this runs once per field. A quarter of a second is
/// long enough for a live policy server and short enough that a dead one does
/// not stall the first command of the session.
const TIMEOUT_MS: u64 = 250;

const RX_LEN: usize = HDR_LEN + 64;

/*
 * The string policy holds for `field`, as sent. The caller sanitizes it: a
 * hostname and a user name allow different bytes.
 */
pub fn string(field: Field, out: &mut [u8]) -> Option<usize> {
    let mut port = 0u32;
    let mut pid = 0u32;
    let rc = service_lookup_into(&POLICY_SERVICE_NAME, Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        return None;
    }
    let field = field as u32;
    let mut tx = [0u8; REQ_LEN];
    request(field, &mut tx);
    let mut rx = [0u8; RX_LEN];
    let n = ipc_call(port as u64, &tx, &mut rx[..], TIMEOUT_MS);
    if n < HDR_LEN as i64 || n as usize > RX_LEN {
        return None;
    }
    let body = decode_str(field, &rx[..n as usize])?;
    let k = body.len().min(out.len());
    out[..k].copy_from_slice(&body[..k]);
    Some(k)
}
