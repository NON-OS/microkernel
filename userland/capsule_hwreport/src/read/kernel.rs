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

//! The three byte-buffer reads under AttestRead: the measured ACPI tables,
//! the boot census and the tail of the boot log. A negative answer is the
//! the errno of kernel, passed on for the caller to name.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{mk_acpi_measured, mk_boot_census, mk_log_tail};

/// Room for 512 measured tables; the kernel refuses a buffer too small for
/// all of them rather than cut the list.
const ACPI_ROOM: usize = 512 * nonos_libc::ACPI_MEASURED_LEN;
const CENSUS_ROOM: usize = 16 * 1024;
const LOG_ROOM: usize = 64 * 1024;

fn read(room: usize, call: impl FnOnce(&mut [u8]) -> i64) -> Result<Vec<u8>, i64> {
    let mut buf = vec![0u8; room];
    let rc = call(&mut buf);
    let n = usize::try_from(rc).map_err(|_| rc)?;
    buf.truncate(n.min(room));
    Ok(buf)
}

pub fn acpi() -> Result<Vec<u8>, i64> {
    read(ACPI_ROOM, mk_acpi_measured)
}

pub fn census() -> Result<Vec<u8>, i64> {
    read(CENSUS_ROOM, mk_boot_census)
}

pub fn log_tail() -> Result<Vec<u8>, i64> {
    read(LOG_ROOM, mk_log_tail)
}
