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
use crate::protocol::{encode_response, Request, EINVAL, EMSGSIZE, MAX_DATA_BYTES, OP_READ};
use crate::store::{SeekWhence, Store};

/// The most one read that names its offset returns: a window of a large file
/// in one round trip instead of a seek and sixteen reads, well inside the
/// kernel's message limit with the header.
pub const AT_MAX_BYTES: u32 = 512 * 1024;

// Payload: u32 caller_pid, u32 fd, u32 max_bytes, then optionally u64 offset.
// With the offset the read starts there, as a seek to it and a read would,
// and may return up to AT_MAX_BYTES.
pub fn read(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let refuse = |s| encode_response(OP_READ, req.flags, req.request_id, s, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return refuse(s),
    };
    let word = |i: usize| u32::from_le_bytes([rest[i], rest[i + 1], rest[i + 2], rest[i + 3]]);
    let (most, at) = match rest.len() {
        8 => (MAX_DATA_BYTES, None),
        16 => (AT_MAX_BYTES, Some(u64::from(word(8)) | u64::from(word(12)) << 32)),
        _ => return refuse(EINVAL),
    };
    let (fd, max) = (word(0), word(4));
    if max > most {
        return refuse(EMSGSIZE);
    }
    if let Some(at) = at {
        let Ok(at) = i64::try_from(at) else { return refuse(EINVAL) };
        if let Err(e) = store.seek(fd, pid, SeekWhence::Set, at) {
            return refuse(map_store_err(e));
        }
    }
    match store.read(fd, pid, max as usize) {
        Ok(data) => encode_response(OP_READ, req.flags, req.request_id, 0, &data),
        Err(e) => refuse(map_store_err(e)),
    }
}
