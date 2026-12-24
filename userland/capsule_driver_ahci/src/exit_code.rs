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

//! The status the driver leaves with when its bring-up runs out (main.rs):
//! a schedule whose last attempt ended with no ATA disk it can serve on any
//! port is EXIT_EMPTY; any other give-up stays EXIT_GAVE_UP. Earlier
//! attempts are not looked at, and a port with an ATAPI drive or one that
//! failed counts as no disk. Pure, so the host proofs hold it.

use nonos_libc::bringup::{EXIT_EMPTY, EXIT_GAVE_UP};

use crate::error::AhciError;

/// The code to leave with for start's `code`, the last attempt having
/// failed with `last`.
pub fn exit_code(code: i32, last: Option<AhciError>) -> i32 {
    match (code, last) {
        (EXIT_GAVE_UP, Some(AhciError::NoDisk)) => EXIT_EMPTY,
        _ => code,
    }
}
