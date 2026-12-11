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

//! `MkCapGrant` and `MkCapRevoke` decided in one place, from the facts the
//! handlers read: refused, or the change `process::caps` applies to the
//! the thread group of the target. No lock, atomic or allocation, so the extraction
//! proves the decision and the set it leads to together.

use super::grant_rule::{grant_decision, may_revoke, revoke_decision};
use crate::process::caps::rule::Change;

/// What `sys_cap_revoke` reads about the caller and the target.
#[derive(Clone, Copy)]
pub(crate) struct RevokeFacts {
    pub caller_held: u64,
    pub same_process: bool,
    pub caller_is_init: bool,
    pub caller_is_parent: bool,
    pub target_protected: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum CapCall {
    /// Grant `mask`, with the caller word and the envelope of the target, either
    /// missing when its process is.
    Grant { caller_held: Option<u64>, target_envelope: Option<u64>, mask: u64 },
    /// Revoke `mask`.
    Revoke { facts: RevokeFacts, mask: u64 },
}

/// The change to apply, or none when the call is refused. `admin` is the
/// The bit of Admin capability.
pub(crate) const fn decide(call: CapCall, admin: u64) -> Option<Change> {
    match call {
        CapCall::Grant { caller_held, target_envelope, mask } => {
            if grant_decision(caller_held, target_envelope, admin, mask) {
                Some(Change::Grant(mask))
            } else {
                None
            }
        }
        CapCall::Revoke { facts, mask } => {
            if revoke_decision(
                facts.same_process,
                may_revoke(facts.caller_held, admin),
                facts.caller_is_init,
                facts.caller_is_parent,
                facts.target_protected,
            ) {
                Some(Change::Revoke(mask))
            } else {
                None
            }
        }
    }
}
