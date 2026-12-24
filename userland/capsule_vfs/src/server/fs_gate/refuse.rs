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

//! The four gates of a request, over what the kernel and the registry
//! answer (`Asks`), apart from the calls that ask them (live.rs), so the
//! host proofs run these gates as vfs ships them.

use alloc::vec::Vec;

use super::caller_root::OneRoot;
use super::{normalize, owned, reach, read_only, root_ask, rule};
use crate::protocol::{encode_response, Request, EACCES, ENOENT, EROFS};

/// FileSystem, as abi/caps.toml numbers it.
pub const CAP_FILE_SYSTEM: u64 = 1 << 6;
/// ForeignExec, which only capsule_linux holds (guard.rs).
pub const CAP_FOREIGN_EXEC: u64 = 1 << 32;

/// What the gates ask beside the request: whether the kernel says `pid`
/// holds `cap`, and the pid and port the registry holds `name` under. Each
/// is asked at the need and its answer kept nowhere.
pub trait Asks {
    fn holds(&self, pid: u32, cap: u64) -> bool;
    fn owner(&self, name: &[u8]) -> Option<(u32, u32)>;
}

/// The reply that refuses `req`, or None when its sender is served.
pub fn refusal(
    req: &Request<'_>,
    sender_pid: u32,
    root: &OneRoot<'_>,
    asks: &impl Asks,
) -> Option<Vec<u8>> {
    if rule::allows(sender_pid, |pid| asks.holds(pid, CAP_FILE_SYSTEM))
        && reaches(req, sender_pid, asks)
        && root_ask::held(req, sender_pid, root)
    {
        return None;
    }
    Some(encode_response(req.op, req.flags, req.request_id, EACCES, &[]))
}

/// Whether the paths `req` names are its caller to reach (guard.rs). The
/// caller is the sender, or for the kernel client the pid it sends
/// for, as `split_caller` reads it; the kernel itself (0) reaches all.
fn reaches(req: &Request<'_>, sender_pid: u32, asks: &impl Asks) -> bool {
    // A payload too short for a caller pid names no path, and its handler
    // refuses it; the gate still asks, so an op it does not know is refused.
    let (pid, rest) = match req.payload.split_first_chunk::<4>() {
        Some((pid, rest)) => (u32::from_le_bytes(*pid), rest),
        None => (sender_pid, &[][..]),
    };
    let caller = if sender_pid == 0 { pid } else { sender_pid };
    reach::reaches(req.op, rest, normalize, || caller == 0 || asks.holds(caller, CAP_FOREIGN_EXEC))
}

/// The reply that refuses `req` because it names a path in a tree another
/// capsule owns (owned.rs), or None when it names none or its caller owns
/// it. ENOENT, the answer a missing path gets, so a refusal does not tell a
/// stranger that the wallet, the lock record or the store of the shield exists.
pub fn owned_refusal(req: &Request<'_>, sender_pid: u32, asks: &impl Asks) -> Option<Vec<u8>> {
    let (named, rest) = match req.payload.split_first_chunk::<4>() {
        Some((pid, rest)) => (u32::from_le_bytes(*pid), rest),
        None => (sender_pid, &[][..]),
    };
    let caller = reach::caller_of(sender_pid, named);
    if caller == 0
        || reach::owned_reaches(req.op, rest, normalize, |tree| {
            owned::owns(tree, caller, |name| asks.owner(name))
        })
    {
        return None;
    }
    Some(encode_response(req.op, req.flags, req.request_id, ENOENT, &[]))
}

/// The reply that refuses `req` because it names a path in a tool tree its
/// caller is not rooted in, or outside that root (tool_tree.rs), or None.
/// ENOENT, as for an owned tree: a run is not told to a stranger.
pub fn tool_refusal(req: &Request<'_>, sender_pid: u32, root: &OneRoot<'_>) -> Option<Vec<u8>> {
    if root_ask::tool_held(req, sender_pid, root) {
        return None;
    }
    Some(encode_response(req.op, req.flags, req.request_id, ENOENT, &[]))
}

/// EROFS for a request that writes under `/toolchains` (read_only.rs).
pub fn read_only_refusal(req: &Request<'_>) -> Option<Vec<u8>> {
    let rest = req.payload.get(4..).unwrap_or(&[]);
    read_only::writes(req.op, rest, normalize)
        .then(|| encode_response(req.op, req.flags, req.request_id, EROFS, &[]))
}
