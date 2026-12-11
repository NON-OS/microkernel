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

//! `push_i8_arg`: reads one signed byte from user memory and applies it to
//! a policy field, returning EFAULT on a bad pointer.

use crate::sys::policy::{push_i8, PolicyField};
use crate::usercopy::{copy_from_user, validate_user_read};

use super::super::errno::E_FAULT;
use super::map_err::map_err;

pub(super) fn push_i8_arg(field: PolicyField, value_ptr: u64) -> i64 {
    let mut buf = [0u8; 1];
    if value_ptr == 0 || validate_user_read(value_ptr, 1).is_err() {
        return E_FAULT;
    }
    if copy_from_user(value_ptr, &mut buf).is_err() {
        return E_FAULT;
    }
    map_err(push_i8(field, buf[0] as i8))
}
