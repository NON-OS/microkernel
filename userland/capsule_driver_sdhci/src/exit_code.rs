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
//! a schedule whose last attempt found no card behind the embedded host it
//! asked first (`EmmcError::NoCard`) is EXIT_EMPTY, a controller with
//! nothing behind it to serve, as an AHCI host with no disk is; any other
//! give-up stays EXIT_GAVE_UP. The boot disk walk and the census read the
//! first as empty and the second as a failure. Pure, so the host proofs
//! hold it.

use nonos_libc::bringup::{EXIT_EMPTY, EXIT_GAVE_UP};

use crate::emmc::error::EmmcError;

/// The code to leave with for the `code` of start, the last attempt having
/// failed first with `last`.
pub fn exit_code(code: i32, last: Option<EmmcError>) -> i32 {
    match (code, last) {
        (EXIT_GAVE_UP, Some(EmmcError::NoCard)) => EXIT_EMPTY,
        _ => code,
    }
}
