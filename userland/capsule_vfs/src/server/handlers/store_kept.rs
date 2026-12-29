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

use super::path::normalize;
use super::util::{map_blk_err, split_caller};
use crate::protocol::{
    encode_response, Request, EINVAL, MAX_DATA_BYTES, MAX_PATH_BYTES, OP_STORE_KEPT,
};
use crate::store::Store;
use nonos_disk_map::{MAX_ENTRIES, NAME_LEN};

/// Every child of one folder the disk can keep fits one reply: at most
/// MAX_ENTRIES records, each named in at most NAME_LEN bytes after its two
/// leading bytes. So no reply is cut, and no kept file is said gone.
const _: () = assert!(MAX_ENTRIES * (2 + NAME_LEN) <= MAX_DATA_BYTES as usize);

/// Which children of a folder a power off brings back. Payload: u32 caller
/// pid, u8 len, the folder. Reply: per child kept, u8 how (Kept::byte), u8
/// len and the name below the folder, as many as fit one reply.
pub fn store_kept(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let reply = |status: i32, body: &[u8]| {
        encode_response(OP_STORE_KEPT, req.flags, req.request_id, status, body)
    };
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return reply(s, &[]),
    };
    let Some((&len, tail)) = rest.split_first() else {
        return reply(EINVAL, &[]);
    };
    let len = usize::from(len);
    if len == 0 || len > MAX_PATH_BYTES as usize || tail.len() < len {
        return reply(EINVAL, &[]);
    }
    let Some(dir) = str::from_utf8(&tail[..len]).ok().and_then(normalize) else {
        return reply(EINVAL, &[]);
    };
    let records = match crate::blk::store_kept::records() {
        Ok(r) => r,
        Err(e) => return reply(map_blk_err(e), &[]),
    };
    let mut body = Vec::new();
    for (name, how) in store.kept_children(&dir, pid, &records) {
        let Ok(n) = u8::try_from(name.len()) else {
            continue;
        };
        body.push(how.byte());
        body.push(n);
        body.extend_from_slice(name.as_bytes());
    }
    reply(0, &body)
}
