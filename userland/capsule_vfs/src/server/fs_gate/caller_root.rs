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

//! The one root of a request (`CallerRoot`), read from the kernel answer
//! (MkFileRoot), and the rooted gate asked of it. Sender 0, the client of
//! the kernel, is held on every request to the root of the pid it acts
//! for, so the kernel reaches nothing for a pid that the pid could not
//! reach itself. Pure but for kernel_root.rs, so the host proofs run the
//! gate as it stands.

use alloc::string::String;

use super::reach::caller_of;
use super::rooted::{own_toolchain, within};
use crate::protocol::{OP_READLINK, OP_SYMLINK};
// The kernel answer, apart from the pure rule it feeds.
#[path = "kernel_root.rs"]
mod kernel;
pub use kernel::kernel_root;

pub use crate::store::{CallerRoot, OneRoot};

/// The kernel gave no answer for a pid: no live process, a failed ask, or
/// a root that is not text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unanswered;

/// The root of the caller of a request with `payload` (caller pid first)
/// from `sender`: the sender, or for sender 0 the pid it names. `root_of`
/// is asked once, and never for pid 0.
pub fn caller_root(
    payload: &[u8],
    sender: u32,
    root_of: impl FnOnce(u32) -> Result<Option<String>, Unanswered>,
) -> CallerRoot {
    // A payload too short for a pid acts for its sender; for sender 0 that
    // is pid 0, `Kernel`, which the gates pass and its handler refuses.
    let named = payload.first_chunk::<4>().map_or(sender, |pid| u32::from_le_bytes(*pid));
    match caller_of(sender, named) {
        0 => CallerRoot::Kernel,
        caller => match root_of(caller) {
            Ok(Some(root)) => CallerRoot::Rooted(root),
            Ok(None) => CallerRoot::Unrooted,
            Err(Unanswered) => CallerRoot::Unknown,
        },
    }
}

/// Whether a request `op` with `payload` from `sender` stays inside the
/// root of its caller, `root` the one answer of the request (rooted.rs).
/// Every op is held to `within` for a rooted caller, sender 0 acting for a
/// rooted pid included, and refused to a root the kernel cannot answer. A
/// link op is refused to pid 0 for itself; pid 0 is otherwise held by the
/// walk, which lets it remove a link and use none.
pub fn held_by<'r>(
    op: u16,
    payload: &[u8],
    sender: u32,
    normalize: impl Fn(&str) -> Option<String>,
    root: impl FnOnce() -> &'r CallerRoot,
) -> bool {
    // Pid 0 acting for itself makes and reads no link (the place page).
    let link_op = op == OP_SYMLINK || op == OP_READLINK;
    match root() {
        CallerRoot::Unrooted => true,
        CallerRoot::Rooted(root) => within_or_own(op, payload, root, normalize),
        CallerRoot::Kernel => sender == 0 && !link_op,
        CallerRoot::Unknown => false,
    }
}

/// `within` for a caller held to `root`, and when it refuses, what the
/// bundle of the tree of `root` gives beside it (rooted.rs `own_toolchain`).
fn within_or_own(
    op: u16,
    payload: &[u8],
    root: &str,
    normalize: impl Fn(&str) -> Option<String>,
) -> bool {
    let rest = payload.get(4..).unwrap_or(&[]);
    within(op, rest, root, &normalize) || own_toolchain(op, rest, root, normalize)
}
