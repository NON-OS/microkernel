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
//! returns (ACPI, PSCI or the Apple watchdog), parking the CPU on failure.

use super::kind::PowerOff;
use super::prepared::Prepared;

/// Hand the machine to the firmware and never come back.
///
/// Divergent on purpose. A power routine that can return leaves the caller a
/// path that runs on after the machine was supposed to be gone, and the whole
/// point of routing every exit through one place is that no such path exists.
/// Where the firmware call can fail, the fallback is to park the CPU rather
/// than to unwind.
pub(crate) fn enter(off: PowerOff, way: Prepared) -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        use crate::arch::x86_64::acpi::power::{reboot_from, shutdown_prepared};
        match off {
            PowerOff::Shutdown => {
                if let Some(off) = way.off {
                    let _ = shutdown_prepared(&off);
                }
                crate::arch::halt_loop()
            }
            PowerOff::Reboot => reboot_from(way.fadt),
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        let _ = way;
        match off {
            PowerOff::Shutdown => crate::arch::aarch64::psci::system_off(),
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
        crate::arch::halt_loop()
    }
}
