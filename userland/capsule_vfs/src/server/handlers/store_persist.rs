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
use super::persist_gate::require_persistent;
use super::persist_rule::Keep;
use super::util::{map_blk_err, map_store_err, split_caller};
use crate::protocol::{encode_response, Request, EACCES, EINVAL, MAX_PATH_BYTES, OP_STORE_PERSIST};
use crate::store::owned::tool_tree_of;
use crate::store::Store;

pub fn store_persist(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, s, &[]),
    };
    if rest.is_empty() {
        return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, EINVAL, &[]);
    }
    let len = rest[0] as usize;
    if len == 0 || len > MAX_PATH_BYTES as usize || rest.len() < 1 + len {
        return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, EINVAL, &[]);
    }
    let path = match str::from_utf8(&rest[1..1 + len]) {
        Ok(s) => s,
        Err(_) => return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, EINVAL, &[]),
    };
    let Some(path) = normalize(path) else {
        return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, EINVAL, &[]);
    };
    // A run of a tool tree lives one boot (ADR 0006, the run page): no new
    // run reaches lasting storage. A record kept before this is still loaded.
    if tool_tree_of(&path).is_some() {
        return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, EACCES, &[]);
    }
    // A read-only tree is never written from a file the store holds: a file
    // planted in one by a caller would be loaded at every boot. /capsules is
    // written by the installer through OP_STORE_INSTALL, never through here.
    if is_read_only(&path) {
        return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, EACCES, &[]);
    }
    let data = match store.persistable(&path, pid) {
        Ok(d) => d,
        Err(e) => {
            return encode_response(
                OP_STORE_PERSIST,
                req.flags,
                req.request_id,
                map_store_err(e),
                &[],
            )
        }
    };
    let written = match require_persistent(&data, pid) {
        Ok(Keep::Record) => crate::blk::store_write::append(&path, &data),
        Ok(Keep::Withdraw) => crate::blk::store_withdraw::withdraw(&path, &data),
        Err(s) => return encode_response(OP_STORE_PERSIST, req.flags, req.request_id, s, &[]),
    };
    match super::full_said::noted(written, pid) {
        Ok(()) => encode_response(OP_STORE_PERSIST, req.flags, req.request_id, 0, &[]),
        Err(e) => encode_response(OP_STORE_PERSIST, req.flags, req.request_id, map_blk_err(e), &[]),
    }
}
