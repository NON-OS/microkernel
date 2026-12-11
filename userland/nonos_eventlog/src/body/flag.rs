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
//! A yes-or-no field: one byte, 0 or 1, nothing else.

use crate::error::LogError;

pub fn decode_flag(v: u8) -> Result<bool, LogError> {
    match v {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(LogError::BadValue),
    }
}
