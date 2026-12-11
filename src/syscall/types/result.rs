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

//! `SyscallResult`: a call value, or its errno, with whether it is
//! audited.

pub struct SyscallResult {
    pub value: i64,
    pub capability_consumed: bool,
    pub audit_required: bool,
}

impl SyscallResult {
    #[inline]
    pub const fn success(value: i64) -> Self {
        Self { value, capability_consumed: false, audit_required: false }
    }

    #[inline]
    pub const fn success_audited(value: i64) -> Self {
        Self { value, capability_consumed: false, audit_required: true }
    }

    #[inline]
    pub const fn error(errno: i32) -> Self {
        Self { value: -(errno as i64), capability_consumed: false, audit_required: true }
    }

    #[inline]
    pub fn is_error(&self) -> bool {
        self.value < 0
    }

    #[inline]
    pub fn errno(&self) -> Option<i32> {
        if self.value < 0 {
            Some((-self.value) as i32)
        } else {
            None
        }
    }
}

#[inline(always)]
pub fn errno(e: i32) -> SyscallResult {
    SyscallResult::error(e)
}
