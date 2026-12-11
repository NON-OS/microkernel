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

//! OP_PREAD and OP_PWRITE: a read or write at the offset the request names,
//! with the handle position as it was after. The OP_READ offset form moves
//! the position, which a pread must not, so a runtime with several threads
//! on one handle (ReadAt in Go beside Read, Seek and WriteAt) needs these.

use alloc::vec::Vec;

use super::read::AT_MAX_BYTES;
use super::util::{map_store_err, split_caller};
use crate::protocol::{encode_response, Request, EINVAL, EMSGSIZE, OP_PREAD, OP_PWRITE};
use crate::store::Store;

fn word(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn offset(b: &[u8], i: usize) -> u64 {
    u64::from(word(b, i)) | u64::from(word(b, i + 4)) << 32
}

// Payload: u32 caller_pid, u32 fd, u32 max_bytes, u64 offset: as the OP_READ
// offset form, op for op. Reply: the bytes, empty at or past end of file.
pub fn pread(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let refuse = |s| encode_response(OP_PREAD, req.flags, req.request_id, s, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return refuse(s),
    };
    if rest.len() != 16 {
        return refuse(EINVAL);
    }
    let (fd, max, at) = (word(rest, 0), word(rest, 4), offset(rest, 8));
    if max > AT_MAX_BYTES {
        return refuse(EMSGSIZE);
    }
    match store.read_at(fd, pid, at, max as usize) {
        Ok(data) => encode_response(OP_PREAD, req.flags, req.request_id, 0, &data),
        Err(e) => refuse(map_store_err(e)),
    }
}

// Payload: u32 caller_pid, u32 fd, u64 offset, then the bytes: as OP_WRITE,
// with the offset before the data. Reply: u32 bytes written. The frame
// payload limit leaves at most 65520 bytes of data.
pub fn pwrite(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let refuse = |s| encode_response(OP_PWRITE, req.flags, req.request_id, s, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return refuse(s),
    };
    if rest.len() < 12 {
        return refuse(EINVAL);
    }
    let (fd, at) = (word(rest, 0), offset(rest, 4));
    match store.write_at(fd, pid, at, &rest[12..]) {
        Ok(n) => encode_response(OP_PWRITE, req.flags, req.request_id, 0, &n.to_le_bytes()),
        Err(e) => refuse(map_store_err(e)),
    }
}
