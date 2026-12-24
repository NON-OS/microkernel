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
//! (tool_tree.rs), each asked of the one kernel answer for this request.

use super::caller_root::{kernel_root, CallerRoot, Met, OneRoot};
use super::{normalize, tool_tree, Request};

/// Whether `req` stays inside the file root of its sender (rooted.rs). The
/// kernel is asked once a request, at the first need (`OneRoot`), as it is
/// asked for the caps of the sender: a sender it has no live process for is
/// refused, never read as one the whole store is open to. Sender 0 is held
/// to no root here but for the two link ops and a request that met a link
/// (caller_root.rs); tool_held holds it to the root of its pid.
pub(super) fn held(req: &Request<'_>, sender_pid: u32, at: Met<'_, '_>) -> bool {
    // Named in full, so the text a proof pins is the gate it runs.
    let by = (sender_pid, at.met);
    super::caller_root::held_by(req.op, req.payload, by, super::normalize, || at.root.get())
}

/// Whether `req` names no path in a tool tree its caller may not reach: the
/// sender, or for the kernel client (0) the pid it names (reach.rs
/// `caller_of`), each held to the root the kernel answers for that pid, the
/// one answer of the request. Pid 0 itself and a pid with no live process
/// reach no tool tree, nor a caller with no root but for its work (below).
pub(super) fn tool_held(req: &Request<'_>, sender_pid: u32, root: &OneRoot<'_>) -> bool {
    tool_tree::tool_served(req.op, req.payload, sender_pid, normalize, |_| match root.get() {
        CallerRoot::Rooted(root) => Some(root.clone()),
        CallerRoot::Unrooted | CallerRoot::Kernel | CallerRoot::Unknown => None,
    }) || starter_held(req, sender_pid, root)
}

/// The root of the caller of a request with `payload` from `sender_pid`,
/// as the gates read it (caller_root.rs): `Unknown` for a pid the kernel
/// cannot answer for. The one ask of a request, held by dispatch in a
/// `OneRoot`; crate wide so the host proofs mount the gates as they ship.
pub(crate) fn request_root(payload: &[u8], sender_pid: u32) -> CallerRoot {
    super::caller_root::caller_root(payload, sender_pid, kernel_root)
}

/// Whether `req` falls in the work a starter held to no root lays for a
/// root start (starter_work.rs), the kernel asked last whether its caller
/// has a root.
fn starter_held(req: &Request<'_>, sender_pid: u32, root: &OneRoot<'_>) -> bool {
    tool_tree::starter_served(req.op, req.payload, sender_pid, normalize, || {
        matches!(root.get(), CallerRoot::Unrooted)
    })
}
