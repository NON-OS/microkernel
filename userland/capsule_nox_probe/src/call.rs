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

//! One call to nox_settle on the wire of settle_proto.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{ipc_call, mk_time_millis, slice::service::service_lookup_into};
use nonos_settle_proto::{reply_body, request, ReplyError, EAGAIN, EINVAL, EIO};
use nonos_settle_proto::{HDR_LEN, SERVICE, STATUS_LEN};

/// A READ goes to the chain, over the local lane of a development image.
const TIMEOUT_MS: u64 = 60_000;
/// The largest READ answer: a count byte and 255 words.
const BODY_MAX: usize = 1 + 255 * 32;

/// The reply body of `op` with `body`, or the status nox_settle answered.
pub(crate) fn call(op: u16, body: &[u8]) -> Result<Vec<u8>, i32> {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid)) != 0 || pid == 0 {
        return Err(EAGAIN);
    }
    let id = mk_time_millis() as u32;
    let tx = request(op, id, body).ok_or(EINVAL)?;
    let mut rx = vec![0u8; HDR_LEN + STATUS_LEN + BODY_MAX];
    let n = ipc_call(u64::from(port), &tx, &mut rx[..], TIMEOUT_MS);
    if n <= 0 {
        return Err(EAGAIN);
    }
    match reply_body(rx.get(..n as usize).unwrap_or(&[]), op, id) {
        Ok(b) => Ok(b.to_vec()),
        Err(ReplyError::Status(s)) => Err(s),
        Err(_) => Err(EIO),
    }
}
