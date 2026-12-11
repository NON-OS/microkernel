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

//! `init_arch_framebuffer`: maps the handoff framebuffer per arch (UEFI GOP
//! or Raspberry Pi firmware on aarch64, none on riscv64), then stops a boot
//! the IOMMU posture refused, now that the panel can show it.

use super::super::framebuffer::init_framebuffer;
use crate::boot::handoff::{ArchSpecificHandoff, KernelHandoff};

// Map the handoff framebuffer once the paging manager is initialized.
pub(super) fn init_arch_framebuffer(handoff: &KernelHandoff) {
    match handoff.arch {
        ArchSpecificHandoff::X86_64 { v1 } => {
            init_framebuffer(v1);
        }
        // The GOP framebuffer of a UEFI loader, from its handoff in x1, when one
        // started the kernel. Else the firmware of a Raspberry Pi drives the
        // display and gives its framebuffer when asked; elsewhere the display
        // comes up later as a virtio-gpu device.
        #[cfg(target_arch = "aarch64")]
        ArchSpecificHandoff::Aarch64 { .. } => {
            let loader = crate::boot::handoff::get_handoff().and_then(|h| h.framebuffer().copied());
            if let Some(fb) = loader.or_else(crate::arch::aarch64::firmware::framebuffer) {
                super::super::framebuffer::init::init_framebuffer_from(&fb);
            }
        }
        // No firmware framebuffer on riscv64: display comes from virtio-gpu.
        #[cfg(target_arch = "riscv64")]
        ArchSpecificHandoff::Riscv64 { .. } => {}
    }
    // The first point the kernel can draw: a boot the IOMMU posture refused
    // stops here, its line on the panel, before any process exists.
    crate::memory::iommu::stop_if_no_iommu_refused();
}
