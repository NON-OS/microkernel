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

use uefi::table::boot::BootServices;

use crate::loader::image::KernelImage;

use super::constants::{PTE_NX, PTE_RW};
use super::frame::alloc_pt_frame;
use super::hold_wx::hold_wx;
use super::map_directmap::map_directmap;
use super::map_framebuffer::map_framebuffer_identity;
use super::map_identity::map_identity_low;
use super::map_kernel_text::map_kernel_text;
use super::map_own::{map_own, Own};
use super::table::PageTable;
use super::verify::verify_kernel_pml4;

// Build the kernel paging contract that NØNOS hands off to the
// kernel: a fresh PML4 with low identity over [0,
// IDENTITY_LOW_BYTES) (so bootloader text/data, handoff struct,
// stack, mmap area, and framebuffer stay reachable across the CR3
// swap even when firmware loads the image > 4 GiB), a 256 GiB
// linear directmap
// rooted at PML4[256] (the kernel's `phys_to_virt` window), and
// per-PT_LOAD phys -> virt mappings rooted at PML4[511] for the
// upper-half kernel image.
//
// `fb` is the handoff framebuffer as (phys base, frame bytes); a frame
// above the low window gets its own identity mapping (map_framebuffer).
//
// `own` is the image of the loader and its stack, mapped where they lie past
// the low window (map_own); under an upper-half kernel the image is the one
// part of the low half that runs (hold_wx).
//
// Returns the new PML4's physical address. Caller switches CR3 to
// this value via `switch_to_kernel_pml4` after ExitBootServices has
// been called and the memory map is finalized.
pub fn build_kernel_pml4(
    bs: &BootServices,
    image: &KernelImage,
    fb: Option<(u64, u64)>,
    own: Own,
) -> Result<u64, &'static str> {
    let pml4_phys = alloc_pt_frame(bs)?;
    let pml4 = PageTable::from_phys(pml4_phys);

    let low = if image.is_upper_half() { PTE_RW | PTE_NX } else { PTE_RW };
    map_identity_low(bs, pml4, low)?;
    if let Some((base, len)) = fb {
        map_framebuffer_identity(bs, pml4, base, len)?;
    }
    map_own(bs, pml4, own)?;
    map_directmap(bs, pml4)?;
    map_kernel_text(bs, pml4, image)?;
    if image.is_upper_half() {
        hold_wx(bs, pml4, image, own.image)?;
    }
    verify_kernel_pml4(pml4, image.is_upper_half())?;

    Ok(pml4_phys)
}
