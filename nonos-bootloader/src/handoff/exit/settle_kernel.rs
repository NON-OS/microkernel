// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The kernel in memory is the one that was checked: asked last thing before
//! boot services end, when a refusal can still be read, and again when they
//! have ended and no device the firmware used writes memory.

use uefi::prelude::*;

use crate::handoff::prepare::fatal_handoff;
use crate::loader::KernelImage;

pub fn require_checked_kernel(st: &SystemTable<Boot>, kernel: &KernelImage) {
    // SAFETY: boot services run, and with them the mapping the image was
    // loaded under.
    if !unsafe { kernel.is_what_was_checked() } {
        fatal_handoff(st, "The kernel in memory is not the one that was checked");
    }
}

/// After boot services: stop the devices, then ask once more. POST code E5.
pub fn settle_kernel(kernel: &KernelImage) {
    stop_devices();
    // SAFETY: ExitBootServices leaves the mapping of the firmware in force,
    // and the CR3 write comes after this.
    if !unsafe { kernel.is_what_was_checked() } {
        crate::arch::cpu::post_byte(b'5');
        crate::arch::cpu::halt_with_code(0xE5)
    }
}

#[cfg(target_arch = "x86_64")]
fn stop_devices() {
    use crate::arch::x86_64::cpu::{pci_config_read, pci_config_write};
    use crate::arch::x86_64::serial::com1_marker;
    let mut read = |at: u32| pci_config_read(at).unwrap_or(!0);
    if super::bus_masters::bus_masters_off(&mut read, &mut pci_config_write) != 0 {
        com1_marker(b"BME!");
    }
}

/// The host bridge of an Arm board has no window known here; the kernel stops
/// its devices in the boot pass.
#[cfg(target_arch = "aarch64")]
fn stop_devices() {}
