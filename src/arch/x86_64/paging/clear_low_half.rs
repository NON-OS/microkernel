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

//! `clear_low_half`: zeroes every low-half PML4 slot of the live tables,
//! dropping the identity maps of the loader (framebuffer windows included),
//! reloads CR3, and marks the boot identity map gone.

use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};

use super::boot_identity::mark_boot_identity_gone;
use super::read_cr3::read_cr3;
use super::write_cr3::write_cr3;
use crate::memory::paging::entry_store::store;

const PML4_INDEX_LOW_IDENTITY: usize = 0;
// First kernel-half PML4 slot: everything below is the low half.
const PML4_INDEX_KERNEL_HALF: usize = 256;
const PML4_PHYS_MASK: u64 = 0x000F_FFFF_FFFF_F000;

// Drop the low-4 GiB identity map of the bootloader. We only call this
// once we know:
//   - kernel text is in the upper half (PML4[511]), so RIP stays
//     valid after the flush;
//   - the boot stack is reached through the directmap, so RSP
//     stays valid too.
// The bootloader also identity-maps a framebuffer that sits past its
// low window (a 64 bit BAR, often above 512 GiB on AMD and NVIDIA cards
// with resizable BAR), in whichever low-half slot covers it, so every
// low-half slot is cleared, not PML4[0] alone; the kernel reaches the
// framebuffer through its own MMIO mapping by then.
// After this returns, no part of the kernel address space points
// into the low half. User CR3s, which clone [256..512], can't inherit
// a low-half mapping by accident.
pub fn clear_low_half() -> Result<(), &'static str> {
    let cr3 = read_cr3();
    let pml4_phys = cr3 & PML4_PHYS_MASK;
    if pml4_phys >= DIRECTMAP_SIZE {
        return Err("clear_low_half: PML4 phys outside directmap window");
    }
    let pml4_virt = DIRECTMAP_BASE + pml4_phys;
    // SAFETY: the live PML4 is in the directmap (checked above), its 512
    // u64 entries aligned; only the low-half slots are cleared, which hold
    // the boot identity map the kernel no longer runs through (text, stack
    // and directmap are all in the upper half), and reloading CR3 with its
    // own value drops their cached translations.
    unsafe {
        let pml4 = pml4_virt as *mut u64;
        for idx in PML4_INDEX_LOW_IDENTITY..PML4_INDEX_KERNEL_HALF {
            store(&mut *pml4.add(idx), 0);
        }
        write_cr3(cr3);
    }
    mark_boot_identity_gone();
    Ok(())
}
