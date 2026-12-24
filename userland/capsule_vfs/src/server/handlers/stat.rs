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
use crate::protocol::{encode_response, Request, EINVAL, MAX_PATH_BYTES, OP_STAT, REQ_NOFOLLOW};
use crate::store::Store;

// Reply flag bits.
const FLAG_DIR: u32 = 1 << 0;
const FLAG_WRITABLE: u32 = 1 << 1;
const FLAG_LINK: u32 = 1 << 2;
// Owner-write permission bit.
const MODE_WRITE: u16 = 0o200;

// Payload: u32 caller_pid, u8 path_len, path bytes.
// Reply body: u64 size, u32 flags, then u64 mtime, u64 atime and u64 birth
// time in unix milliseconds, then u64 inode number (fixed for the file
// life, store/fdtable/ino.rs) and u32 permission bits; a reader that knows
// fewer stops where it knows. The volume is one device to every reader.
pub fn stat(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let (_pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return encode_response(OP_STAT, req.flags, req.request_id, s, &[]),
    };
    if rest.is_empty() {
        return encode_response(OP_STAT, req.flags, req.request_id, EINVAL, &[]);
    }
    let path_len = rest[0] as usize;
    if path_len == 0 || path_len > MAX_PATH_BYTES as usize {
        return encode_response(OP_STAT, req.flags, req.request_id, EINVAL, &[]);
    }
    if rest.len() < 1 + path_len {
        return encode_response(OP_STAT, req.flags, req.request_id, EINVAL, &[]);
    }
    let path = match str::from_utf8(&rest[1..1 + path_len]) {
        Ok(s) => s,
        Err(_) => return encode_response(OP_STAT, req.flags, req.request_id, EINVAL, &[]),
    };
    let Some(path) = normalize(path) else {
        return encode_response(OP_STAT, req.flags, req.request_id, EINVAL, &[]);
    };
    if req.flags & REQ_NOFOLLOW != 0 {
        if let Some((size, times, ino)) = store.link_stat(&path) {
            return encode_response(
                OP_STAT,
                req.flags,
                req.request_id,
                0,
                &link_body(size, times, ino),
            );
        }
    }
    match store.stat(&path).and_then(|s| Ok((s, store.times(&path)?, store.ino(&path)?))) {
        Ok(((size, is_dir, mtime, mode), times, ino)) => {
            let writable = mode & MODE_WRITE != 0 && !is_read_only(&path);
            let mut flags = 0u32;
            if is_dir {
                flags |= FLAG_DIR;
            }
            if writable {
                flags |= FLAG_WRITABLE;
            }
            let mut body = Vec::with_capacity(48);
            body.extend_from_slice(&size.to_le_bytes());
            body.extend_from_slice(&flags.to_le_bytes());
            body.extend_from_slice(&mtime.to_le_bytes());
            body.extend_from_slice(&times.accessed.to_le_bytes());
            body.extend_from_slice(&times.born.to_le_bytes());
            body.extend_from_slice(&ino.to_le_bytes());
            // A read-only tree shows no write bits whatever the file itself holds.
            let bits = if writable { mode & 0o777 } else { mode & 0o555 };
            body.extend_from_slice(&u32::from(bits).to_le_bytes());
            encode_response(OP_STAT, req.flags, req.request_id, 0, &body)
        }
        Err(e) => encode_response(OP_STAT, req.flags, req.request_id, map_store_err(e), &[]),
    }
}

/// The reply body for a link (store/fdtable/links.rs) in the layout above:
/// its target length, `FLAG_LINK`, its modification, access and birth
/// times, its inode number and all permission bits, as lstat(2) shows a
/// link.
fn link_body(size: u64, times: [u64; 3], ino: u64) -> Vec<u8> {
    let mut body = Vec::with_capacity(48);
    body.extend_from_slice(&size.to_le_bytes());
    body.extend_from_slice(&FLAG_LINK.to_le_bytes());
    for t in times {
        body.extend_from_slice(&t.to_le_bytes());
    }
    body.extend_from_slice(&ino.to_le_bytes());
    body.extend_from_slice(&0o777u32.to_le_bytes());
    body
}
