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

//! The four gates of a request in their order (`fs_gate.rs`), as one
//! answer, which `admit.rs` asks of a request, of each link on its way and
//! of the request rebuilt over where its links lead.

use alloc::vec::Vec;

use super::fs_gate::{owned_refusal, read_only_refusal, refusal, tool_refusal, Asks, Met};
use crate::protocol::Request;
use crate::store::OneRoot;

/// The reply that refuses `req` from `sender_pid`, or None, each gate
/// asking the one answer `root` of the request; `met` says that its walk
/// met a link, which holds sender 0 to the root of its pid too; `asks`
/// what the kernel and the registry answer (refuse.rs).
pub fn refused(
    req: &Request<'_>,
    sender_pid: u32,
    root: &OneRoot<'_>,
    met: bool,
    asks: &impl Asks,
) -> Option<Vec<u8>> {
    let at = Met { root, met };
    refusal(req, sender_pid, at, asks)
        .or_else(|| owned_refusal(req, sender_pid, asks))
        .or_else(|| tool_refusal(req, sender_pid, at))
        .or_else(|| read_only_refusal(req))
}
