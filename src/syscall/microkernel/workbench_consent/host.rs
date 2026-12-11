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

//! The host a credential ask names, read from the caller and normalised.

use super::super::errnos::{ERRNO_FAULT, ERRNO_INVAL};
use crate::security::workbench::rule::host::{normal_host, MAX_HOST};

/// The host named at `ptr`, normalised into `out` (rule::host); its length.
pub(super) fn host_named(ptr: u64, len: u64, out: &mut [u8; MAX_HOST]) -> Result<usize, i64> {
    if ptr == 0 || len == 0 || len > MAX_HOST as u64 {
        return Err(ERRNO_INVAL);
    }
    let len = len as usize;
    let mut raw = [0u8; MAX_HOST];
    if crate::usercopy::validate_user_read(ptr, len).is_err()
        || crate::usercopy::copy_from_user(ptr, &mut raw[..len]).is_err()
    {
        return Err(ERRNO_FAULT);
    }
    normal_host(&raw[..len], out).ok_or(ERRNO_INVAL)
}
