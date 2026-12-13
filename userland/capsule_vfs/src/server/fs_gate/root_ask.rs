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

//! The kernel's answer to which tree a sender is held to (MkFileRoot), and
//! whether a request stays inside it (rooted.rs) and inside the tool tree
//! it names (tool_tree.rs).

use alloc::string::String;

use nonos_libc::mk_file_root;

use super::{normalize, rooted, tool_tree, Request};

/// The longest file root the kernel hands out (MkProcSpawn's local form).
const ROOT_MAX: usize = 4096;
/// The root length most requests are answered within.
const ROOT_SHORT: usize = 256;
/// MkFileRoot's answer when the root does not fit.
const ERANGE: i64 = -34;

/// Whether `req` stays inside its sender's file root (rooted.rs). The kernel
/// is asked for each request, just after it is received, as it is for the
/// sender's caps: a sender it has no live process for is refused, never read
/// as one the whole store is open to. The kernel's own client (0) is held to
/// no root here; tool_held holds it to the root of the pid it names.
pub(super) fn held(req: &Request<'_>, sender_pid: u32) -> bool {
    if sender_pid == 0 {
        return true;
    }
    let rest = req.payload.get(4..).unwrap_or(&[]);
    match with_root(sender_pid, |root| root.map(|r| rooted::within(req.op, rest, r, normalize))) {
        Some(None) => true,
        Some(Some(within)) => within,
        None => false,
    }
}

/// Whether `req` names no path in a tool tree its caller may not reach: the
/// sender, or for the kernel client (0) the pid it names (reach.rs
/// `caller_of`), each held to the root the kernel answers for that pid. A
/// caller with no root, pid 0 itself and a pid with no live process reach
/// no tool tree.
pub(super) fn tool_held(req: &Request<'_>, sender_pid: u32) -> bool {
    tool_tree::tool_served(req.op, req.payload, sender_pid, normalize, |pid| {
        with_root(pid, |root| root.map(String::from)).flatten()
    })
}

/// The file root the kernel answers for the caller of a request with
/// `payload` from `sender_pid`: the sender, or for the kernel client (0) the
/// pid it names (reach.rs `caller_root_with`), as tool_held asks it. None
/// for pid 0, a caller held to no root, or one the kernel cannot answer for.
pub(in crate::server) fn caller_root(payload: &[u8], sender_pid: u32) -> Option<String> {
    super::reach::caller_root_with(payload, sender_pid, |pid| {
        with_root(pid, |root| root.map(String::from)).flatten()
    })
}

/// `with` applied to the file root of `pid`, None when the kernel holds it
/// to none, or None in place of an answer when the kernel cannot say.
fn with_root<T>(pid: u32, with: impl FnOnce(Option<&str>) -> T) -> Option<T> {
    // Most roots fit on the stack; the rare long one is asked again.
    let mut short = [0u8; ROOT_SHORT];
    match mk_file_root(pid, &mut short) {
        Ok(None) => Some(with(None)),
        Ok(Some(n)) => read(&short, n).map(|root| with(Some(root))),
        Err(ERANGE) => {
            let mut long = alloc::vec![0u8; ROOT_MAX];
            match mk_file_root(pid, &mut long) {
                Ok(Some(n)) => read(&long, n).map(|root| with(Some(root))),
                _ => None,
            }
        }
        Err(_) => None,
    }
}

/// The first `n` bytes of `buf` as text, None when they are not.
fn read(buf: &[u8], n: usize) -> Option<&str> {
    buf.get(..n).and_then(|b| core::str::from_utf8(b).ok())
}
