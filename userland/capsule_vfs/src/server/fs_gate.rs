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

//! Who vfs answers.
//!
//! The store holds every file the person keeps and the packages the next
//! boot trusts. FileSystem is the bit the kernel grants for it, and vfs
//! served any process that found its port, so the bit decided nothing. vfs
//! now answers the kernel-internal client, which arrives as sender pid 0,
//! and otherwise only a sender the kernel says holds FileSystem. The kernel
//! is asked on every request: a cached verdict would outlive the holder
//! exit and follow its pid to whatever process is handed that pid next.

mod caller_root;
pub(super) mod guard;
mod owned;
mod paths;
pub(super) use paths::named;
mod reach;
mod read_only;
mod root_ask;
mod rooted;
mod rule;
pub(super) mod run_start;
mod scope;
mod tool_tree;

pub(super) use {caller_root::shut_to_rooted, caller_root::OneRoot, root_ask::request_root};

use alloc::vec::Vec;

use nonos_libc::{mk_cap_check, slice::service::service_lookup_into};

use super::handlers::path::normalize;
use crate::protocol::{encode_response, Request, EACCES, ENOENT, EROFS};

/// FileSystem, as abi/caps.toml numbers it.
pub const CAP_FILE_SYSTEM: u64 = 1 << 6;
/// ForeignExec, which only capsule_linux holds (guard.rs).
pub const CAP_FOREIGN_EXEC: u64 = 1 << 32;

/// The reply that refuses `req`, or None when its sender is served.
pub fn refusal(req: &Request<'_>, sender_pid: u32, root: &OneRoot<'_>) -> Option<Vec<u8>> {
    if rule::allows(sender_pid, |pid| mk_cap_check(pid, CAP_FILE_SYSTEM))
        && reaches(req, sender_pid)
        && root_ask::held(req, sender_pid, root)
    {
        return None;
    }
    Some(encode_response(req.op, req.flags, req.request_id, EACCES, &[]))
}

/// Whether the paths `req` names are its caller to reach (guard.rs). The
/// caller is the sender, or for the kernel client the pid it sends
/// for, as `split_caller` reads it; the kernel itself (0) reaches all.
fn reaches(req: &Request<'_>, sender_pid: u32) -> bool {
    // A payload too short for a caller pid names no path, and its handler
    // refuses it; the gate still asks, so an op it does not know is refused.
    let (pid, rest) = match req.payload.split_first_chunk::<4>() {
        Some((pid, rest)) => (u32::from_le_bytes(*pid), rest),
        None => (sender_pid, &[][..]),
    };
    let caller = if sender_pid == 0 { pid } else { sender_pid };
    reach::reaches(req.op, rest, normalize, || {
        caller == 0 || mk_cap_check(caller, CAP_FOREIGN_EXEC)
    })
}

/// The reply that refuses `req` because it names a path in a tree another
/// capsule owns (owned.rs), or None when it names none or its caller owns
/// it. ENOENT, the answer a missing path gets, so a refusal does not tell a
/// stranger that the wallet, the lock record or the store of the shield exists.
pub fn owned_refusal(req: &Request<'_>, sender_pid: u32) -> Option<Vec<u8>> {
    let (named, rest) = match req.payload.split_first_chunk::<4>() {
        Some((pid, rest)) => (u32::from_le_bytes(*pid), rest),
        None => (sender_pid, &[][..]),
    };
    let caller = reach::caller_of(sender_pid, named);
    if caller == 0
        || reach::owned_reaches(req.op, rest, normalize, |tree| {
            owned::owns(tree, caller, service_owner)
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

/// The pid and port the registry holds `name` under, asked now and kept
/// nowhere, so an owner that ended is not followed to the next holder of its pid.
fn service_owner(name: &[u8]) -> Option<(u32, u32)> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    (rc == 0 && pid != 0).then_some((pid, port))
}
