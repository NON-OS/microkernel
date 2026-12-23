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

//! Whether a request stays inside the tree the kernel holds its caller to
//! (caller_root.rs, rooted.rs) and inside the tool tree it names
//! (tool_tree.rs), each asked of the kernel answer for this request.

use super::caller_root::{kernel_root, CallerRoot};
use super::{normalize, tool_tree, Request};

/// Whether `req` stays inside its sender's file root (rooted.rs). The kernel
/// is asked for each request, just after it is received, as it is for the
/// sender's caps: a sender it has no live process for is refused, never read
/// as one the whole store is open to. The kernel's own client (0) is held to
/// no root here but for the two link ops (caller_root.rs); tool_held holds
/// it to the root of the pid it names.
pub(super) fn held(req: &Request<'_>, sender_pid: u32) -> bool {
    // Named in full, so the text a proof pins is the gate it runs.
    super::caller_root::held_by(
        req.op,
        req.payload,
        sender_pid,
        super::normalize,
        super::caller_root::kernel_root,
    )
}

/// Whether `req` names no path in a tool tree its caller may not reach: the
/// sender, or for the kernel client (0) the pid it names (reach.rs
/// `caller_of`), each held to the root the kernel answers for that pid. A
/// caller with no root, pid 0 itself and a pid with no live process reach
/// no tool tree.
pub(super) fn tool_held(req: &Request<'_>, sender_pid: u32) -> bool {
    tool_tree::tool_served(req.op, req.payload, sender_pid, normalize, |pid| {
        kernel_root(pid).ok().flatten()
    })
}

/// The root of the caller of a request with `payload` from `sender_pid`,
/// as the link gate reads it (caller_root.rs): a pid the kernel cannot
/// answer for is `Unknown`, which no handler takes for unrooted.
pub(in crate::server) fn request_root(payload: &[u8], sender_pid: u32) -> CallerRoot {
    super::caller_root::caller_root(payload, sender_pid, kernel_root)
}

/// The root a link op hands the store: `request_root`, held shut to every
/// rooted caller as the gate is (caller_root.rs `shut_to_rooted`).
pub(in crate::server) fn link_root(payload: &[u8], sender_pid: u32) -> CallerRoot {
    super::caller_root::shut_to_rooted(request_root(payload, sender_pid))
}
