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

//! Which refusals of an identify mean a part with no name, and which are
//! the error they are. Pure, for the host proofs.

use crate::error::BlkError;

const ENODEV: i32 = -19;
const EINVAL: i32 = -22;

/// No device to name (ENODEV), or an op a driver built before identify
/// does not know (EINVAL): a part with no name. Any other answer is the
/// error it is.
pub fn unnamed<I>(e: BlkError) -> Result<Option<I>, BlkError> {
    match e {
        BlkError::Status(ENODEV | EINVAL) => Ok(None),
        other => Err(other),
    }
}
