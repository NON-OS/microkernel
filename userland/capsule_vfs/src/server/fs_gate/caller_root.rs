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
//! the kernel, is held for the two link ops to the root of the pid it acts
//! for, so the kernel makes or reads no link the pid could not itself. Pure
//! but for kernel_root.rs, so the host proofs run the gate as it stands.

use alloc::string::String;

use super::reach::caller_of;
use super::rooted::{own_toolchain, within};
use crate::protocol::{OP_READLINK, OP_SYMLINK};
// The kernel answer, apart from the pure rule it feeds.
#[path = "kernel_root.rs"]
mod kernel;
pub use kernel::kernel_root;

pub use crate::store::{CallerRoot, OneRoot};

/// What the rooted gate reads of a request beside its bytes: the one root
/// of the request, and whether its walk met a link (link_walk.rs).
#[derive(Clone, Copy)]
pub struct Met<'r, 'a> {
    pub root: &'r OneRoot<'a>,
    pub met: bool,
}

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
    // is pid 0, so a short request from the kernel is refused, not served.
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
/// A link op is held to `within` for a rooted caller by every sender, and
/// refused to pid 0 for itself and to a root the kernel cannot answer.
/// Sender 0 is held to the root of the pid it names for any other op only
/// once the request `met` a link (the place page); pid 0 itself is held by
/// the walk, which lets it remove a link and use none.
pub fn held_by<'r>(
    op: u16,
    payload: &[u8],
    (sender, met): (u32, bool),
    normalize: impl Fn(&str) -> Option<String>,
    root: impl FnOnce() -> &'r CallerRoot,
) -> bool {
    // A link op is never passed for sender 0: the kernel acting for a
    // rooted pid would otherwise make the link that pid is refused.
    let link_op = op == OP_SYMLINK || op == OP_READLINK;
    if sender == 0 && !met && !link_op {
        return true;
    }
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
