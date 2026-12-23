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

//! The allowlisted platform devices found in the device tree at boot, their
//! publication to the broker, and the trigger mode of the line of each one.

// Pre-MMU safe: no atomic swap while the boot CPU runs untranslated.
use crate::arch::aarch64::boot_cell::BootOnce as Once;

use crate::arch::aarch64::interrupt_controller::lines;
use crate::arch::fdt::find::platform::{self, PlatformDevice, PlatformIrq, MAX_PLATFORM};
use crate::arch::fdt::{Fdt, FdtError};
use crate::hardware::broker::described;

use super::described::described_from;

static FOUND: Once<([PlatformDevice; MAX_PLATFORM], usize)> = Once::new();

/// Keep the allowlisted devices of the tree; boot calls this once.
pub fn describe(fdt: &Fdt) -> Result<(), FdtError> {
    let mut all = [PlatformDevice::EMPTY; MAX_PLATFORM];
    let n = platform::find(fdt, &mut all)?;
    FOUND.call_once(|| (all, n));
    Ok(())
}

/// Publish them to the broker; returns how many it took.
pub fn publish() -> usize {
    let Some((all, n)) = FOUND.get() else {
        return 0;
    };
    all[..*n].iter().filter_map(described_from).filter_map(|d| described::register(&d)).count()
}

/// Whether `line` is the interrupt of a platform device, and if so its trigger. The
/// bind path configures the line from this, never from the capsule.
pub fn trigger(line: u32) -> Option<bool> {
    let (all, n) = FOUND.get()?;
    let named = |irq: &PlatformIrq| lines::line_of(irq.source) == Some(line);
    all[..*n].iter().find_map(|p| p.irq.filter(named)).map(|irq| irq.edge)
}
