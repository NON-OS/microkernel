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

//! The result of a policy push as the answer of the admin call: 0, or EINVAL.

use crate::sys::policy::PolicyPushError;

use super::super::errno::{E_INVAL, E_OK};

pub(super) fn map_err(result: Result<(), PolicyPushError>) -> i64 {
    match result {
        Ok(()) => E_OK,
        Err(_) => E_INVAL,
    }
}
