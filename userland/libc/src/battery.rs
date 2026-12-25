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

use crate::syscall::{call_raw, N_MK_BATTERY_STATUS};

/// Battery charge 0..=100, `-19` (ENODEV) when the firmware declares no
/// battery, or another negative errno when a battery exists but its charge
/// cannot be read.
pub extern "C" fn mk_battery_status() -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_BATTERY_STATUS, [0; 6]) }
}

/// The whole battery report of the ACPI capsule while it is fresh (MkBatteryStatus
/// form 1): bits 0-7 the charge (0xFF unknown), 8 present, 9 charging, 10
/// discharging, 11 AC online, 12 AC known. Without a fresh report, the same
/// errnos as `mk_battery_status`.
pub extern "C" fn mk_battery_state() -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_BATTERY_STATUS, [1, 0, 0, 0, 0, 0]) }
}

/// Whether the battery is low now, by the ACPI capsule's fresh report
/// (`battery_low`). One call; not low when there is no fresh report.
pub fn on_low_battery() -> bool {
    crate::battery_low::battery_low(mk_battery_state())
}
