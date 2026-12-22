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
//! A JSON tree as the script's values: arrays and objects shared and
//! mutable, as every script array and object is.

use alloc::rc::Rc;
use core::cell::RefCell;

use super::json_tree::Json;
use crate::browser::js::value::Value;

pub(super) fn json_value(j: Json) -> Value {
    match j {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(b),
        Json::Num(n) => Value::Num(n),
        Json::Str(s) => Value::Str(Rc::new(s)),
        Json::Array(items) => {
            Value::Array(Rc::new(RefCell::new(items.into_iter().map(json_value).collect())))
        }
        Json::Object(map) => Value::Object(Rc::new(RefCell::new(
            map.into_iter().map(|(k, v)| (k, json_value(v))).collect(),
        ))),
    }
}
