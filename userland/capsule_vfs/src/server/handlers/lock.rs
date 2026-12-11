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

use alloc::vec::Vec;

use super::util::{map_store_err, split_caller};
use crate::protocol::{encode_response, Request, EINVAL, LOCK_EX, LOCK_SH, LOCK_UN, OP_LOCK};
use crate::store::{Lock, Store};

// Payload: u32 caller_pid, u32 fd, u8 LOCK_UN | LOCK_SH | LOCK_EX.
// A lock another handle holds answers EAGAIN at once; the caller waits.
pub fn lock(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let reply = |status| encode_response(OP_LOCK, req.flags, req.request_id, status, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return reply(s),
    };
    let [a, b, c, d, mode] = rest[..] else { return reply(EINVAL) };
    let want = match mode {
        LOCK_UN => Lock::Unlocked,
        LOCK_SH => Lock::Shared,
        LOCK_EX => Lock::Exclusive,
        _ => return reply(EINVAL),
    };
    match store.lock(u32::from_le_bytes([a, b, c, d]), pid, want) {
        Ok(()) => reply(0),
        Err(e) => reply(map_store_err(e)),
    }
}
