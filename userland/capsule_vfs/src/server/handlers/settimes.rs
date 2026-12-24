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
    encode_response, Request, EACCES, EINVAL, MAX_PATH_BYTES, OP_SETTIMES, REQ_NOFOLLOW, TIME_OMIT,
};
use crate::store::{CallerRoot, Store};

// Payload: u32 caller_pid, u8 path_len, path bytes, u64 atime, u64 mtime, each
// in unix milliseconds or TIME_OMIT to leave it. Held to what chmod is held
// to: metadata of a path under a read-only part of the store does not move.
// Asked not to follow, at a link, it sets the link itself, under the one
// root of the request (link_times.rs); no link stands in a read-only part,
// as links stand only below /tmp, so that check never meets one.
pub fn settimes(
    store: &mut Store,
    req: Request<'_>,
    sender_pid: u32,
    root: impl FnOnce() -> CallerRoot,
) -> Vec<u8> {
    let reply = |status| encode_response(OP_SETTIMES, req.flags, req.request_id, status, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return reply(s),
    };
    let Some((&len, tail)) = rest.split_first() else { return reply(EINVAL) };
    let len = len as usize;
    if len == 0 || len > MAX_PATH_BYTES as usize || tail.len() < len + 16 {
        return reply(EINVAL);
    }
    let Some(path) = str::from_utf8(&tail[..len]).ok().and_then(normalize) else {
        return reply(EINVAL);
    };
    let word = |at: usize| {
        let mut b = [0u8; 8];
        b.copy_from_slice(&tail[at..at + 8]);
        Some(u64::from_le_bytes(b)).filter(|&t| t != TIME_OMIT)
    };
    if is_read_only(&path) {
        return reply(EACCES);
    }
    let (accessed, modified) = (word(len), word(len + 8));
    let done = if req.flags & REQ_NOFOLLOW != 0 && store.link_at(&path).is_some() {
        store.set_link_times(&path, pid, &root(), accessed, modified)
    } else {
        store.set_times(&path, accessed, modified)
    };
    match done {
        Ok(()) => reply(0),
        Err(e) => reply(map_store_err(e)),
    }
}
