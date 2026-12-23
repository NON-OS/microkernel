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

//! Whether a request may reach the paths it names: the guard's decision,
//! pure so the host proofs walk every case.

use alloc::string::String;

use super::guard::{guarded, touches};
use super::owned::{holds_owned, tree_of, Tree};
use super::paths::named;
use super::scope::{scope, Scope};
use crate::protocol::{OP_OPEN, OP_RENAME, OP_SYMLINK, OP_TRUNCATE};

/// Whether a request `op` with payload `rest` (past the caller pid) is
/// served. An op scope.rs does not know is not. Every path it names is
/// normalized as its handler will; a copy or removal, which can act on a
/// whole subtree, is also held off the root and any tree above a guarded
/// one. `foreign` says whether the caller holds ForeignExec, and is asked
/// only when a guarded path is named.
pub fn reaches(
    op: u16,
    rest: &[u8],
    normalize: impl Fn(&str) -> Option<String>,
    foreign: impl FnOnce() -> bool,
) -> bool {
    let Some(scope) = scope(op) else { return false };
    let whole = scope == Scope::Subtree;
    let near = |raw: &&[u8]| {
        let path = core::str::from_utf8(raw).ok().and_then(&normalize);
        path.is_some_and(|p| if whole { touches(&p) } else { guarded(&p) })
    };
    !named(op, rest).iter().flatten().any(near) || foreign()
}

/// Whether a request `op` with payload `rest` (past the caller pid) names no
/// path in an owned tree (owned.rs) that its caller does not own. `may` says
/// whether the caller owns a tree; it is asked only for a tree a path falls
/// in. The kernel's own client (caller 0) is let through before this is
/// asked.
///
/// A copy, removal or rename is also held off any path that holds an owned
/// tree, on either side, so a tree can be neither carried away whole nor
/// made by moving a directory into place. An open or truncate of such a path
/// is held off too: it could only make or cut a file where a directory must
/// stand, and on /data that survives a reboot. Making the parent as a
/// directory stays open to all, since several capsules make /nonos for trees
/// of their own.
pub fn owned_reaches(
    op: u16,
    rest: &[u8],
    normalize: impl Fn(&str) -> Option<String>,
    may: impl Fn(&Tree) -> bool,
) -> bool {
    let Some(scope) = scope(op) else { return false };
    let whole = scope == Scope::Subtree || op == OP_RENAME;
    let as_file = op == OP_OPEN || op == OP_TRUNCATE || op == OP_SYMLINK;
    let refused = |raw: &&[u8]| {
        // A path that does not normalize is refused here, not left to its
        // handler: a handler that folded `..` its own way would reach a tree
        // through a spelling this never matched.
        let Some(path) = core::str::from_utf8(raw).ok().and_then(&normalize) else {
            return true;
        };
        if (whole || as_file) && holds_owned(&path) {
            return true;
        }
        tree_of(&path).is_some_and(|tree| !may(tree))
    };
    !named(op, rest).iter().flatten().any(refused)
}

/// The caller a request acts for: its sender, or for the kernel's own client
/// (sender 0) the pid it names, as `split_caller` reads it.
pub fn caller_of(sender_pid: u32, named: u32) -> u32 {
    if sender_pid == 0 {
        named
    } else {
        sender_pid
    }
}

/// The file root of the caller of a request with `payload` (caller pid
/// first) from `sender`: `root_of` asked for the pid `caller_of` names. None
/// for pid 0, whom no root holds, and for a caller `root_of` has none for.
pub fn caller_root_with(
    payload: &[u8],
    sender: u32,
    root_of: impl FnOnce(u32) -> Option<String>,
) -> Option<String> {
    let named = payload.first_chunk::<4>().map_or(sender, |pid| u32::from_le_bytes(*pid));
    match caller_of(sender, named) {
        0 => None,
        caller => root_of(caller),
    }
}
