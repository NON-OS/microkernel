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
//! whether a request stays inside it (rooted.rs).

use nonos_libc::mk_file_root;

use super::{normalize, rooted, Request};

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
/// no root.
pub(super) fn held(req: &Request<'_>, sender_pid: u32) -> bool {
    if sender_pid == 0 {
        return true;
    }
    let rest = req.payload.get(4..).unwrap_or(&[]);
    let within = |buf: &[u8], n: usize| match buf.get(..n).map(core::str::from_utf8) {
        Some(Ok(root)) => rooted::within(req.op, rest, root, normalize),
        _ => false,
    };
    // Most roots fit on the stack; the rare long one is asked again.
    let mut short = [0u8; ROOT_SHORT];
    match mk_file_root(sender_pid, &mut short) {
        Ok(None) => true,
        Ok(Some(n)) => within(&short, n),
        Err(ERANGE) => {
            let mut long = alloc::vec![0u8; ROOT_MAX];
            match mk_file_root(sender_pid, &mut long) {
                Ok(Some(n)) => within(&long, n),
                _ => false,
            }
        }
        Err(_) => false,
    }
}
