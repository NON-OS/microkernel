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
use core::str;

use super::path::{is_read_only, normalize};
use super::util::{map_store_err, split_caller};
use crate::protocol::{
    encode_response, Request, EACCES, EINVAL, MAX_PATH_BYTES, OP_OPEN, O_APPEND, O_CREATE, O_EXCL,
    O_TRUNC, O_WRITE,
};
use crate::store::{Store, StoreError};

// Payload: u32 caller_pid, u8 path_len, path bytes, u32 flags (O_CREATE, O_TRUNC, O_APPEND,
// O_EXCL, O_WRITE).
pub fn open(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return encode_response(OP_OPEN, req.flags, req.request_id, s, &[]),
    };
    if rest.is_empty() {
        return encode_response(OP_OPEN, req.flags, req.request_id, EINVAL, &[]);
    }
    let path_len = rest[0] as usize;
    if path_len == 0 || path_len > MAX_PATH_BYTES as usize {
        return encode_response(OP_OPEN, req.flags, req.request_id, EINVAL, &[]);
    }
    if rest.len() < 1 + path_len + 4 {
        return encode_response(OP_OPEN, req.flags, req.request_id, EINVAL, &[]);
    }
    let path_bytes = &rest[1..1 + path_len];
    let path = match str::from_utf8(path_bytes) {
        Ok(s) => s,
        Err(_) => return encode_response(OP_OPEN, req.flags, req.request_id, EINVAL, &[]),
    };
    let flags_off = 1 + path_len;
    let flags = u32::from_le_bytes([
        rest[flags_off],
        rest[flags_off + 1],
        rest[flags_off + 2],
        rest[flags_off + 3],
    ]);
    let create = flags & O_CREATE != 0;
    let truncate = flags & O_TRUNC != 0;
    let append = flags & O_APPEND != 0;
    // O_EXCL means a new file: it needs O_CREATE, and truncating a file that
    // must not exist yet asks for nothing.
    let exclusive = flags & O_EXCL != 0;
    if exclusive && !create {
        return encode_response(OP_OPEN, req.flags, req.request_id, EINVAL, &[]);
    }
    let Some(path) = normalize(path) else {
        return encode_response(OP_OPEN, req.flags, req.request_id, EINVAL, &[]);
    };
    // The signed artifacts under /capsules open read-only: a write intent is
    // refused up front, and the handle itself carries no write permission.
    let read_only = is_read_only(&path);
    let demand = flags & O_WRITE != 0;
    if read_only && (create || truncate || append || demand) {
        return encode_response(OP_OPEN, req.flags, req.request_id, EACCES, &[]);
    }
    // A full table may be full of handles whose clients have ended.
    let mut mode = crate::store::OpenMode::new(create, exclusive, truncate, append, !read_only);
    if demand {
        mode = mode.demanding();
    }
    let opened = match store.open(&path, pid, mode) {
        Err(StoreError::Full) => {
            crate::server::reap::reap_now(store);
            store.open(&path, pid, mode)
        }
        other => other,
    };
    match opened {
        Ok(fd) => {
            store.journal_touch(&path);
            encode_response(OP_OPEN, req.flags, req.request_id, 0, &fd.to_le_bytes())
        }
        Err(e) => encode_response(OP_OPEN, req.flags, req.request_id, map_store_err(e), &[]),
    }
}
