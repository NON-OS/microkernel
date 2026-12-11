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

//! MkAcpiPower: the battery and AC word, for MkBatteryStatus.

use super::acpi::{ok, Errno, POWER};
use nonos_libc::syscall_raw;

/// The battery and AC word MkAcpiPower takes (power_report.rs layout).
pub fn power_report(word: u64) -> Result<(), Errno> {
    // SAFETY: POWER reads every argument as a number (ids, flags, ports, firmware addresses), none
    // as an address in this process.
    ok(unsafe { syscall_raw(POWER, [word, 0, 0, 0, 0, 0]) }).map(|_| ())
}
