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

//! `policy_push`: the admin policy push syscall; handles a bump event by id,
//! or decodes the field and value kind and dispatches to the bool, i8 or
//! string push.

use crate::sys::policy::{bump, PolicyField};
use crate::syscall::microkernel::narrow::u32_arg;

use super::super::errno::E_INVAL;
use super::bool_arg::push_bool_arg;
use super::i8_arg::push_i8_arg;
use super::kinds::{KIND_BOOL, KIND_BUMP, KIND_I8, KIND_STR};
use super::string_arg::push_string_arg;

pub(in crate::syscall::dispatch::router::admin) fn policy_push(
    field_id: u64,
    kind: u64,
    value_ptr: u64,
    value_len: u64,
) -> i64 {
    // A bump names an event, not a kept field, and carries no value.
    if u32_arg(kind) == Some(KIND_BUMP) {
        return match u32_arg(field_id) {
            Some(id) => super::map_err::map_err(bump::bump(id)),
            None => E_INVAL,
        };
    }
    let field = match u32_arg(field_id).and_then(PolicyField::from_u32) {
        Some(f) => f,
        None => return E_INVAL,
    };
    match u32_arg(kind) {
        Some(KIND_BOOL) => push_bool_arg(field, value_ptr),
        Some(KIND_I8) => push_i8_arg(field, value_ptr),
        Some(KIND_STR) => push_string_arg(field, value_ptr, value_len as usize),
        _ => E_INVAL,
    }
}
