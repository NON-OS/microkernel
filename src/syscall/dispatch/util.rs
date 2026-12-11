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

//! Syscall dispatch helpers: `errno` builds a negative `SyscallResult`,
//! `require_capability` and `has_capability` test the current process
//! capability token for a grant.

use crate::capabilities::{Capability, CapabilityToken};
use crate::syscall::SyscallResult;

#[inline]
pub fn errno(e: i32) -> SyscallResult {
    SyscallResult { value: -(e as i64), capability_consumed: false, audit_required: true }
}

#[inline]
pub fn require_capability(cap: Capability) -> Result<CapabilityToken, SyscallResult> {
    let Some(proc) = crate::process::current_process() else {
        return Err(errno(1));
    };
    let token = proc.capability_token();
    if !token.is_valid() || !token.grants(cap) {
        return Err(errno(1));
    }
    Ok(token)
}

#[inline]
pub fn has_capability(cap: Capability) -> bool {
    crate::process::current_process()
        .map(|p| {
            let tok = p.capability_token();
            tok.is_valid() && tok.grants(cap)
        })
        .unwrap_or(false)
}
