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
use super::util::{map_store_err, split_caller};
use crate::protocol::{
    encode_response, Request, EINVAL, ENOTDIR, LIST_CHILDREN, LIST_LINKS, MAX_LIST_BYTES,
    MAX_PATH_BYTES, OP_LIST,
};
use crate::store::{CallerRoot, Store};

// Payload: u32 caller_pid, u8 prefix_len, prefix bytes: a directory, whose
// names below it are listed, never a sibling that only begins the same.
// Then an optional flags byte: LIST_CHILDREN asks for its children alone,
// after an optional u8 length and name (store/fdtable/children.rs), and
// LIST_LINKS, alone or with it, marks the links the caller may use, under
// `root`, the root of the caller, asked only then.
// Reply body: concatenated `<u8 name_len><name bytes>` entries, capped
// at MAX_LIST_BYTES.
pub fn list(
    store: &mut Store,
    req: Request<'_>,
    sender_pid: u32,
    root: impl FnOnce() -> CallerRoot,
) -> Vec<u8> {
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
    let Some((asked, marks)) = asked(&rest[1 + prefix_len..]) else {
        return encode_response(OP_LIST, req.flags, req.request_id, EINVAL, &[]);
    };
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
    // The bundles answer an empty listing for a path they refuse, so under
    // /toolchains the stat says why first: ENOENT, EIO, EAGAIN, or ENOTDIR
    // for a file, which has nothing below it to list.
    if crate::store::toolchains::under(prefix) {
        let refused = match store.stat(prefix) {
            Ok((_, true, _, _)) => None,
            Ok((_, false, _, _)) => Some(ENOTDIR),
            Err(e) => Some(map_store_err(e)),
        };
        if let Some(status) = refused {
            return encode_response(OP_LIST, req.flags, req.request_id, status, &[]);
        }
    }
    let max = MAX_LIST_BYTES as usize;
    let root = marks.then(root);
    let marks = root.as_ref();
    let body = match asked {
        Asked::Paths => store.list(prefix, max, pid, marks),
        Asked::Children(after) => store.children(prefix, max, pid, after, marks),
    };
    // A guarded or owned prefix got here only from its owner (fs_gate.rs);
    // any other listing walks only the nodes the store shows, which leave a
    // Linux app's files and the owned trees out (store/fdtable/shown.rs).
    encode_response(OP_LIST, req.flags, req.request_id, 0, &body)
}

/// What the bytes past the prefix ask for.
enum Asked<'a> {
    /// None at all: every stored path below the directory.
    Paths,
    /// `LIST_CHILDREN`: its children, after the name when one is sent.
    Children(Option<&'a str>),
}

/// The ask of `tail`, or None for a flag or tail no client sends. The name
/// is one component, so the answer never reads it as a path.
/// What is asked, and whether the links of the caller are marked. A flag
/// this server does not know is refused, never ignored, so a reader that
/// asked for more than it gets is told so.
fn asked(tail: &[u8]) -> Option<(Asked<'_>, bool)> {
    let Some((&flags, after)) = tail.split_first() else { return Some((Asked::Paths, false)) };
    let marks = flags & LIST_LINKS != 0;
    match flags & !LIST_LINKS {
        0 if marks && after.is_empty() => return Some((Asked::Paths, true)),
        LIST_CHILDREN => {}
        _ => return None,
    }
    let Some((&len, name)) = after.split_first() else {
        return Some((Asked::Children(None), marks));
    };
    let one = |n: &&str| n.len() == usize::from(len) && !n.is_empty() && !n.contains('/');
    let name = str::from_utf8(name).ok().filter(one)?;
    Some((Asked::Children(Some(name)), marks))
}
