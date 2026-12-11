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
//! The two keyring calls `nonos dev publish` makes, framed by nonos_devkey:
//! the developer public key of this machine, and the proposal sealed by it
//! once the person has said yes. The private key never leaves the keyring.

use alloc::vec;
use alloc::vec::Vec;

use nonos_devkey::client::{key, key_request, publish_request, published};
use nonos_libc::{ipc_call, mk_getpid, slice::service::service_lookup_into};

const SERVICE: &[u8] = b"keyring";
/// A publish waits on nothing but the keyring itself and the kernel answer
/// about the grant.
const TIMEOUT_MS: u64 = 5_000;
/// The largest sealed index a reply carries: the proposal and two
/// signatures with their framing.
const REPLY_MAX: usize = nonos_dev_listing::PROPOSAL_MAX + 1024;
const SEQ: u32 = 1;

fn call(request: &[u8], room: usize) -> Result<Vec<u8>, i32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SERVICE.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        return Err(-2);
    }
    let mut rx = vec![0u8; room];
    let n = ipc_call(port as u64, request, &mut rx[..], TIMEOUT_MS);
    let n = usize::try_from(n).map_err(|_| n as i32)?.min(rx.len());
    rx.truncate(n);
    Ok(rx)
}

/// The developer public key, or the keyring status.
pub(super) fn public_key() -> Result<[u8; 32], i32> {
    key(&call(&key_request(SEQ, mk_getpid()), 64)?, SEQ)
}

/// The sealed one-entry index for `proposal`, or the keyring status.
pub(super) fn seal(proposal: &[u8]) -> Result<Vec<u8>, i32> {
    let request = publish_request(SEQ, mk_getpid(), proposal).ok_or(-22)?;
    published(&call(&request, REPLY_MAX)?, SEQ)
}
