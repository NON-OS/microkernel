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

//! `enter`: hands the machine to firmware to shut down or reboot and never
//! returns (ACPI, PSCI or the Apple watchdog), saying why and parking the CPU
//! on failure.

use super::kind::PowerOff;
use super::last_words::Wiped;
use super::prepared::Prepared;
use super::stranded::stranded;

/// The lines a machine that would not power off or reset leaves on serial.
#[cfg(target_arch = "x86_64")]
pub(crate) const NO_S5: &[u8] = b"[POWER] the firmware did not enter S5; this CPU is parked";
#[cfg(target_arch = "x86_64")]
pub(crate) const NO_WAY: &[u8] =
    b"[POWER] the ACPI tables gave no way into S5, or could not be read; this CPU is parked";
#[cfg(target_arch = "x86_64")]
pub(crate) const NO_RESET: &[u8] =
    b"[POWER] no reset register restarted the machine; forcing a triple fault";
#[cfg(target_arch = "aarch64")]
pub(crate) const NO_OFF: &[u8] = b"[POWER] PSCI did not power the machine off; this CPU is parked";

/// Hand the machine to the firmware and never come back.
///
/// Divergent on purpose. A power routine that can return leaves the caller a
/// path that runs on after the machine was supposed to be gone, and the whole
/// point of routing every exit through one place is that no such path exists.
/// Where the firmware call can fail, the fallback is to say so and park the
/// CPU rather than to unwind. `wiped` is what the finished wipe reached.
pub(crate) fn enter(off: PowerOff, way: Prepared, wiped: Wiped) -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        use crate::arch::x86_64::acpi::power::{reboot_from, shutdown_prepared};
        match off {
            PowerOff::Shutdown => match way.off.as_ref() {
                Some(off) => {
                    // It returns only when the machine is still on.
                    let _ = shutdown_prepared(off);
                    stranded(NO_S5, wiped)
                }
                None => stranded(NO_WAY, wiped),
            },
            PowerOff::Reboot => reboot_from(way.fadt, || crate::sys::serial::println(NO_RESET)),
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        let _ = way;
        match off {
            PowerOff::Shutdown => {
                crate::arch::aarch64::psci::system_off();
                stranded(NO_OFF, wiped)
            }
            PowerOff::Reboot => {
                // An Apple machine has no PSCI: its watchdog restarts it. On
                // one without, or if it does not, PSCI says why and parks.
                crate::arch::aarch64::apple::wdt_window::restart();
                crate::arch::aarch64::psci::system_reset()
            }
        }
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = (off, way);
        stranded(b"[POWER] this machine has no way to power off", wiped)
    }
}
