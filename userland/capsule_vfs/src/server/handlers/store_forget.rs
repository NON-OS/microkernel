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
use super::util::{map_blk_err, map_store_err, split_caller};
use crate::protocol::{encode_response, Request, EACCES, EINVAL, MAX_PATH_BYTES, OP_STORE_FORGET};
use crate::store::Store;

/// The kept copy of a file taken off the disk, for the program that created
/// the file. Payload: u32 caller pid, u8 len, the path. The file in memory
/// stays as it is; only what a power off would bring back goes.
pub fn store_forget(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let reply =
        |status: i32| encode_response(OP_STORE_FORGET, req.flags, req.request_id, status, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return reply(s),
    };
    let Some((&len, tail)) = rest.split_first() else {
        return reply(EINVAL);
    };
    let len = usize::from(len);
    if len == 0 || len > MAX_PATH_BYTES as usize || tail.len() < len {
        return reply(EINVAL);
    }
    let Some(path) = str::from_utf8(&tail[..len]).ok().and_then(normalize) else {
        return reply(EINVAL);
    };
    // A read-only tree is the installer's (OP_STORE_REMOVE), never a caller's.
    if is_read_only(&path) {
        return reply(EACCES);
    }
    if let Err(e) = store.owned_file(&path, pid) {
        return reply(map_store_err(e));
    }
    match crate::blk::store_withdraw::forget(&path) {
        Ok(()) => reply(0),
        Err(e) => reply(map_blk_err(e)),
    }
}
