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

//! A setting the kernel is told of holds only once the kernel took it: one
//! it refused goes back to what it was, and the caller is told so.

use nonos_policy_proto::Field;

use crate::store::{get_bool, get_i8, get_str, set_bool, set_i8, set_str, STRING_CAP};

use super::{on_bool_set, on_i8_set, on_string_set};

/// What became of a new value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    /// The store holds it, and the kernel took it or is not told of it.
    Held,
    /// The store refused it; nothing changed.
    Invalid,
    /// The kernel refused it; the store holds the earlier value again.
    Refused,
}

pub fn bool_value(field: Field, value: bool) -> Settled {
    let was = get_bool::get(field);
    if !set_bool::set(field, value) {
        return Settled::Invalid;
    }
    if on_bool_set(field, value) {
        return Settled::Held;
    }
    if let Some(was) = was {
        set_bool::put_back(field, was);
    }
    Settled::Refused
}

pub fn i8_value(field: Field, value: i8) -> Settled {
    let was = get_i8::get(field);
    if !set_i8::set(field, value) {
        return Settled::Invalid;
    }
    if on_i8_set(field, value) {
        return Settled::Held;
    }
    if let Some(was) = was {
        let _ = set_i8::set(field, was);
    }
    Settled::Refused
}

pub fn str_value(field: Field, value: &[u8]) -> Settled {
    let mut was = [0u8; STRING_CAP];
    let was_len = get_str::get(field, &mut was);
    if !set_str::set(field, value) {
        return Settled::Invalid;
    }
    if on_string_set(field, value) {
        return Settled::Held;
    }
    if let Some(n) = was_len {
        let _ = set_str::set(field, &was[..n]);
    }
    Settled::Refused
}
