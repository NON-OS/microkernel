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
use super::util::split_caller;
use crate::protocol::{encode_response, Request, EINVAL, MAX_LIST_BYTES, MAX_PATH_BYTES, OP_LIST};
use crate::store::Store;

// Payload: u32 caller_pid, u8 prefix_len, prefix bytes: a directory, whose
// names below it are listed, never a sibling that only begins the same.
// Reply body: concatenated `<u8 name_len><name bytes>` entries, capped
// at MAX_LIST_BYTES.
pub fn list(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return encode_response(OP_LIST, req.flags, req.request_id, s, &[]),
    };
    if rest.is_empty() {
        return encode_response(OP_LIST, req.flags, req.request_id, EINVAL, &[]);
    }
    let prefix_len = rest[0] as usize;
    if prefix_len > MAX_PATH_BYTES as usize {
        return encode_response(OP_LIST, req.flags, req.request_id, EINVAL, &[]);
    }
    if rest.len() < 1 + prefix_len {
        return encode_response(OP_LIST, req.flags, req.request_id, EINVAL, &[]);
    }
    let prefix = match str::from_utf8(&rest[1..1 + prefix_len]) {
        Ok(s) => s,
        Err(_) => return encode_response(OP_LIST, req.flags, req.request_id, EINVAL, &[]),
    };
    // The directory the prefix names, as every other handler reads a path,
    // so `<run>.1` lists no name of a sibling `<run>.10` (store/fdtable/query.rs).
    let Some(prefix) = normalize(prefix) else {
        return encode_response(OP_LIST, req.flags, req.request_id, EINVAL, &[]);
    };
    let prefix = prefix.as_str();
    let body: Vec<u8> = store.list(prefix, MAX_LIST_BYTES as usize, pid);
    // A guarded or owned prefix got here only from its owner (fs_gate.rs);
    // any other listing leaves a Linux app's files and the owned trees out.
    let body =
        if crate::store::owned::hidden(prefix) { body } else { super::guard::strip_listing(&body) };
    encode_response(OP_LIST, req.flags, req.request_id, 0, &body)
}
