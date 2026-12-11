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

//! Bringing the interrupt controller up, on the boot CPU and on each CPU
//! after it.

use super::apple_aic;
use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::gic;

/// The AIC when the device tree named one instead of a GIC, else the GIC.
pub fn bring_up(boot_info: &BootInfo) -> Result<(), &'static str> {
    if let Some(aic) = &boot_info.aic {
        return apple_aic::bring_up(aic);
    }
    // SAFETY: the windows are the ones the device tree names, which the boot
    // path recorded in BootInfo and maps in the boot device window.
    unsafe { gic::init_gic(
        boot_info.gic_version,
        boot_info.gic_dist_base,
        boot_info.gic_cpu_base,
        boot_info.gic_redist_base,
    ) }
    .map(|_| ())
}

pub fn bring_up_cpu() -> Result<(), &'static str> {
    if apple_aic::active() {
        return apple_aic::bring_up_cpu();
    }
    gic::init_gic_cpu()
}
