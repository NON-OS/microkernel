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

//! What the clock and the battery syscall ask of ACPI, on every target.

/// From the clock's paced work: the kernel's poll of the fixed power button.
pub(crate) fn acpi_power_button_tick(ticks: u64) {
    #[cfg(target_arch = "x86_64")]
    super::super::x86_64::acpi::power_button::poll(ticks);
    #[cfg(not(target_arch = "x86_64"))]
    let _ = ticks;
}

/// What the ACPI tables declare for the boot census: battery, AC adapter,
/// lid, and how many thermal zones. None without ACPI tables.
pub(crate) fn acpi_declared() -> Option<(bool, bool, bool, u16)> {
    #[cfg(target_arch = "x86_64")]
    return super::super::x86_64::acpi::parser::with_data(|d| {
        let p = d.power_devices;
        (p.battery, p.ac_adapter, p.lid, d.thermal_zones)
    });
    #[cfg(not(target_arch = "x86_64"))]
    None
}

/// Whether the kernel read a DSDT: what `acpi_declared` says of the battery,
/// adapter, lid and zones comes from it. True where there is no ACPI.
pub(crate) fn acpi_dsdt_read() -> bool {
    #[cfg(target_arch = "x86_64")]
    return super::super::x86_64::acpi::aml::tables::dsdt_read();
    #[cfg(not(target_arch = "x86_64"))]
    true
}

/// Whether the ACPI tables declare a battery, None where they say nothing or
/// there are none: the kernel's own scan, beside the capsule's report.
pub(crate) fn acpi_tables_declare_battery() -> Option<bool> {
    #[cfg(target_arch = "x86_64")]
    return super::super::x86_64::acpi::parser::with_data(|d| d.power_devices.battery);
    #[cfg(not(target_arch = "x86_64"))]
    None
}
