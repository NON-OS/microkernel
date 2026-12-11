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

//! `MkCap*` syscall handlers. Mutate `pcb.caps_bits` through
//! `process::caps`; there is no separate per-pid capability table.
//! The contract layer has already verified the caller token; this
//! layer enforces the additional caller-must-hold-Admin policy and
//! the subset rule.

use super::super::errnos::ERRNO_PERM;
use super::decide::{decide, CapCall, RevokeFacts};
use super::revoke_target;
use crate::capabilities::Capability;
use crate::process::caps;
use crate::process::caps_envelope;
use crate::process::current_pid;

#[inline]
fn admin_bit() -> u64 {
    Capability::Admin.bit()
}

pub fn sys_cap_grant(target_pid: u32, caps_mask: u64) -> i64 {
    let caller = match current_pid() {
        Some(p) => p,
        None => return ERRNO_PERM,
    };
    /*
     * The grant never takes a process past its own manifest: the target
     * envelope is the bound, not whatever the caller holds.
     */
    let call = CapCall::Grant {
        caller_held: caps::bits(caller),
        target_envelope: caps_envelope::envelope(target_pid),
        mask: caps_mask,
    };
    let Some(change) = decide(call, admin_bit()) else {
        return ERRNO_PERM;
    };
    if caps::carry_out(target_pid, change).is_none() {
        return ERRNO_PERM;
    }
    0
}

pub fn sys_cap_revoke(target_pid: u32, caps_mask: u64) -> i64 {
    let caller = match current_pid() {
        Some(p) => p,
        None => return ERRNO_PERM,
    };
    let held = match caps::bits(caller) {
        Some(b) => b,
        None => return ERRNO_PERM,
    };
    let (Some(caller_group), Some(target_group)) =
        (revoke_target::group_of(caller), revoke_target::group_of(target_pid))
    else {
        return ERRNO_PERM;
    };
    let Some(parent) = revoke_target::parent_of(target_group) else {
        return ERRNO_PERM;
    };
    /*
     * A process may drop its own bits; reaching another needs Admin and
     * being init or its parent, and a protected service answers to init only.
     */
    let facts = RevokeFacts {
        caller_held: held,
        same_process: caller_group == target_group,
        caller_is_init: caller_group == revoke_target::INIT,
        caller_is_parent: caller_group == parent,
        target_protected: revoke_target::protected(target_group),
    };
    let Some(change) = decide(CapCall::Revoke { facts, mask: caps_mask }, admin_bit()) else {
        return ERRNO_PERM;
    };
    if caps::carry_out(target_pid, change).is_none() {
        return ERRNO_PERM;
    }
    0
}

/// Whether `target_pid` holds every bit of `caps_mask`, answered only to a
/// caller `check_gate` admits; ERRNO_PERM to any other.
pub fn sys_cap_check(target_pid: u32, caps_mask: u64) -> i64 {
    let Some(caller) = current_pid() else {
        return ERRNO_PERM;
    };
    let group = |p| crate::process::with_process(p, |pcb| pcb.thread_group_id());
    let facts = super::check_gate::Facts {
        same_group: group(caller).is_some() && group(caller) == group(target_pid),
        heard_from: super::heard_table::heard(caller, target_pid),
        unredacted: super::super::procstat_redact::sees_all(),
    };
    if !super::check_gate::may_check(&facts) {
        return ERRNO_PERM;
    }
    if caps::has(target_pid, caps_mask) {
        1
    } else {
        0
    }
}
