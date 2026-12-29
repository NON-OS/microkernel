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

//! Making and reading a symbolic link (store/fdtable/links.rs).

use alloc::vec::Vec;

use super::path::{is_read_only, normalize};
use super::util::{map_store_err, split_caller};
use crate::protocol::{encode_response, Request, EACCES, EINVAL, OP_READLINK, OP_SYMLINK};
use crate::store::{CallerRoot, Store};

/// A `<u8 len><bytes>` pair at the start of `bytes`, and what follows it.
fn pair(bytes: &[u8]) -> Option<(&str, &[u8])> {
    let (&len, tail) = bytes.split_first()?;
    let text = tail.get(..usize::from(len)).filter(|t| !t.is_empty())?;
    Some((core::str::from_utf8(text).ok()?, &tail[usize::from(len)..]))
}

/// `OP_SYMLINK`: pid, the link path, the target text.
pub fn symlink(
    store: &mut Store,
    req: Request<'_>,
    sender_pid: u32,
    root: impl FnOnce() -> CallerRoot,
) -> Vec<u8> {
    let reply = |status: i32| encode_response(OP_SYMLINK, req.flags, req.request_id, status, &[]);
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return reply(s),
    };
    let Some((path, after)) = pair(rest) else { return reply(EINVAL) };
    let Some((target, _)) = pair(after) else { return reply(EINVAL) };
    let Some(path) = normalize(path) else { return reply(EINVAL) };
    if is_read_only(&path) {
        return reply(EACCES);
    }
    match store.make_link(&path, target, pid, &root()) {
        Ok(()) => reply(0),
        Err(e) => reply(map_store_err(e)),
    }
}

/// `OP_READLINK`: pid, the path; the reply is the target, to a caller that may use it.
pub fn readlink(
    store: &mut Store,
    req: Request<'_>,
    sender_pid: u32,
    root: impl FnOnce() -> CallerRoot,
) -> Vec<u8> {
    let reply = |status: i32, body: &[u8]| {
        encode_response(OP_READLINK, req.flags, req.request_id, status, body)
    };
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return reply(s, &[]),
    };
    let Some(path) = pair(rest).and_then(|(p, _)| normalize(p)) else { return reply(EINVAL, &[]) };
    match store.read_link(&path, pid, &root()) {
        Ok(target) => reply(0, target.as_bytes()),
        Err(e) => reply(map_store_err(e), &[]),
    }
}
