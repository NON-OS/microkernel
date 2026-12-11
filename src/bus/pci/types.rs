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

//! The PCI device table: up to `MAX_DEVICES` entries written only by the
//! one-time `SCAN`, read through `devices()`, and the `PciDevice` record
//! of ids, class codes and BARs.

use core::ptr::{addr_of, addr_of_mut};
use spin::Once;

/// Room for every function a laptop or desktop enumerates. VT-d bring-up gives
/// a context entry only to devices listed here and denies the rest, so a
/// device past the end of a short table would lose DMA outright.
pub(super) const MAX_DEVICES: usize = 256;

/// The scan, run once: it alone writes DEVICES, and its result is how many
/// entries it filled. Nothing writes DEVICES after it completes.
pub(super) static SCAN: Once<usize> = Once::new();
static mut DEVICES: [PciDevice; MAX_DEVICES] = [PciDevice::empty(); MAX_DEVICES];

/// Stores `dev` as entry `i`. Only the scan calls it, inside SCAN
/// call_once, so no other access to DEVICES runs meanwhile.
pub(super) fn put(i: usize, dev: PciDevice) {
    if i < MAX_DEVICES {
        // SAFETY: a raw-pointer store to an in-bounds entry; the scan is the
        // only writer and runs before SCAN completes, and no reader looks
        // at DEVICES until it has (devices()), so nothing overlaps it.
        unsafe { (*addr_of_mut!(DEVICES))[i] = dev };
    }
}

/// The devices the scan listed, none before it has run.
pub(super) fn devices() -> &'static [PciDevice] {
    match SCAN.get() {
        // SAFETY: SCAN is complete, so the writes of the scan happen before this
        // read (the Once release and acquire) and none follows; the shared
        // borrow is of entries never written again. `n` <= MAX_DEVICES.
        Some(&n) => unsafe { &(&*addr_of!(DEVICES))[..n.min(MAX_DEVICES)] },
        None => &[],
    }
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct PciDevice {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class: u8,
    pub subclass: u8,
    pub prog_if: u8,
    pub header_type: u8,
    pub bar0: u32,
    pub bar1: u32,
    pub bar2: u32,
    pub bar3: u32,
    pub bar4: u32,
    pub bar5: u32,
    pub irq_line: u8,
    pub irq_pin: u8,
}

impl PciDevice {
    pub const fn empty() -> Self {
        Self {
            bus: 0,
            device: 0,
            function: 0,
            vendor_id: 0xFFFF,
            device_id: 0xFFFF,
            class: 0,
            subclass: 0,
            prog_if: 0,
            header_type: 0,
            bar0: 0,
            bar1: 0,
            bar2: 0,
            bar3: 0,
            bar4: 0,
            bar5: 0,
            irq_line: 0,
            irq_pin: 0,
        }
    }
    pub fn is_valid(&self) -> bool {
        self.vendor_id != 0xFFFF
    }
}
