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

//! What the copy form check (copy_form.rs) makes of each of its two cases,
//! each line naming the case it is about. Pure, so std_pal_proofs holds it.
//! std answers a refused MkProcSpawn with the errno as the raw OS error
//! (nonos-std sys/process/nonos/calls.rs), so EACCES is told from EPERM,
//! which is PermissionDenied too, by its number alone.

use std::io::Error;
use std::process::ExitStatus;

/// EACCES, the errno MkProcSpawn answers a program not admitted.
pub const EACCES: i32 = 13;

/// Whether `e` is the EACCES of MkProcSpawn.
pub fn is_eacces(e: &Error) -> bool {
    e.raw_os_error() == Some(EACCES)
}

/// The exact copy, which must run and exit 0 before the flipped one is tried.
pub fn exact(ran: Result<ExitStatus, Error>) -> Result<(), String> {
    match ran {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("the exact copy exited {s}; the flipped copy was not tried")),
        Err(e) => Err(format!("the exact copy was refused: {e}; the flipped copy was not tried")),
    }
}

/// The copy with byte `at` flipped, tried after the exact copy ran: it must
/// be refused EACCES.
pub fn flipped(at: usize, ran: Result<ExitStatus, Error>) -> Result<String, String> {
    let case = format!("the exact copy ran; the copy with byte {at} flipped");
    match ran {
        Err(e) if is_eacces(&e) => Ok(format!("{case} was refused EACCES")),
        Err(e) => Err(format!("{case} was refused, but not EACCES: {e}")),
        Ok(s) => Err(format!("{case} ran and exited {s}")),
    }
}
