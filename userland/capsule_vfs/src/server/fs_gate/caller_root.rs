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
use super::rooted::within;
use crate::protocol::{OP_READLINK, OP_SYMLINK};
// The kernel answer, apart from the pure rule it feeds.
#[path = "kernel_root.rs"]
mod kernel;
pub use kernel::kernel_root;

pub use crate::store::CallerRoot;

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
/// root `root_of` answers (rooted.rs). Only an unrooted caller makes or
/// reads a link, by every sender, until the rooted rule of the store and
/// the walk stands; for any other op sender 0 is held to no root here.
pub fn held_by(
    op: u16,
    payload: &[u8],
    sender: u32,
    normalize: impl Fn(&str) -> Option<String>,
    root_of: impl Fn(u32) -> Result<Option<String>, Unanswered>,
) -> bool {
    // Asked before sender 0 is passed: the kernel acting for a rooted pid
    // would otherwise make the link that pid is refused.
    if op == OP_SYMLINK || op == OP_READLINK {
        return match caller_root(payload, sender, &root_of) {
            CallerRoot::Unrooted => true,
            CallerRoot::Rooted(_) | CallerRoot::Kernel | CallerRoot::Unknown => false,
        };
    }
    if sender == 0 {
        return true;
    }
    match root_of(sender) {
        Ok(None) => true,
        Ok(Some(root)) => within(op, payload.get(4..).unwrap_or(&[]), &root, normalize),
        Err(Unanswered) => false,
    }
}

/// The root a link handler hands the store while the gate is shut to
/// rooted callers: `Unrooted` as asked, any other root `Unknown`, which the
/// store refuses. The handler asks the kernel again after the gate, so a
/// pid that ended and was reused in between makes no rooted link.
pub fn shut_to_rooted(root: CallerRoot) -> CallerRoot {
    match root {
        CallerRoot::Unrooted => CallerRoot::Unrooted,
        CallerRoot::Rooted(_) | CallerRoot::Kernel | CallerRoot::Unknown => CallerRoot::Unknown,
    }
}
