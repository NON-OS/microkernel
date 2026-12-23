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

//! No page is both written and run, beside the loader itself: the code and the
//! constants of the kernel cannot be written through the directmap or the low
//! window, and that window runs nothing but the loader, which leaves through it.

use uefi::table::boot::BootServices;

use super::constants::{DIRECTMAP_BASE, IDENTITY_LOW_BYTES, PTE_RW};
use super::fb_window::within_window;
use super::frame::alloc_pt_frame;
use super::narrow::{narrow, Narrow};
use super::seg_flags::pte_flags_from_pf;
use super::table::PageTable;
use crate::loader::image::KernelImage;

/// `own` is the image of the loader, base and size. One outside the low window
/// is left for the check of leaving.rs to refuse.
pub fn hold_wx(
    bs: &BootServices,
    pml4: PageTable,
    image: &KernelImage,
    own: (u64, u64),
) -> Result<(), &'static str> {
    let mut frame = || alloc_pt_frame(bs);
    for seg in image.segments() {
        if pte_flags_from_pf(seg.flags)? & PTE_RW == 0 {
            let low = within_window(seg.phys, seg.size);
            for (virt, len) in [(DIRECTMAP_BASE + seg.phys, seg.size), (seg.phys, low)] {
                // SAFETY: `pml4` is the root the loader is building with
                // frames of alloc_pt_frame, and the CPU does not use it yet.
                unsafe { narrow(pml4, virt, len, Narrow::ReadOnly, &mut frame)? };
            }
        }
    }
    if own.0.saturating_add(own.1) <= IDENTITY_LOW_BYTES {
        // SAFETY: the same root, built by the loader and not yet used by the CPU.
        unsafe { narrow(pml4, own.0, own.1, Narrow::Runs, &mut frame)? };
    }
    Ok(())
}
