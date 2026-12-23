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

//! `init_framebuffer` and `init_framebuffer_from`: validate the handed-over
//! frame, program PAT for write combining, map it through the MMIO window,
//! record the physical window and adopt it as `KernelFramebuffer`.

use super::frame::frame;
use super::log::log_handoff_fb;
use super::marker::paint_mapped_marker;
use super::report::{log_mapped, log_refused};
use super::state::{KernelFramebuffer, FRAMEBUFFER, FRAME_PHYS};
use super::window::{keep, PhysWindow};
use crate::boot::handoff::{BootHandoffV1, FramebufferInfo};
use crate::memory::addr::PhysAddr;

pub(crate) fn init_framebuffer(handoff: &BootHandoffV1) {
    let Some(fb) = handoff.framebuffer() else {
        return super::no_fb::no_framebuffer(handoff);
    };
    init_framebuffer_from(fb);
}

/// Map and adopt a framebuffer however it was found: the handoff of a loader, or
/// the firmware of a Raspberry Pi asked through its mailbox.
pub(crate) fn init_framebuffer_from(fb: &FramebufferInfo) {
    log_handoff_fb(fb.ptr, fb.stride, fb.pixel_format);
    let f = match frame(fb.ptr, fb.size, fb.width, fb.height, fb.stride) {
        Ok(f) => f,
        Err(r) => return log_refused(r.says()),
    };
    // Before the mapping, which takes write-combining from it, and before
    // start_secondary_cpus, whose APs copy the table of the boot CPU.
    #[cfg(target_arch = "x86_64")]
    // SAFETY: the boot CPU, with no AP started yet.
    let wc = unsafe { crate::arch::x86_64::pat::program_boot() };
    #[cfg(not(target_arch = "x86_64"))]
    let wc = false;
    let Ok(base_va) = crate::memory::mmio::map_framebuffer(PhysAddr::new(f.base), f.map_len) else {
        return log_refused(b"the MMIO window would not take it");
    };
    keep(PhysWindow {
        page: f.base,
        len: f.map_len as u64,
        offset: f.offset as u32,
        format: fb.pixel_format,
    });
    let packing = super::packing::Packing::of(fb.pixel_format);
    let kfb = *FRAMEBUFFER.call_once(|| KernelFramebuffer {
        width: fb.width,
        height: fb.height,
        stride: fb.stride,
        base_va,
        offset: f.offset,
        packing,
        physical_mm: fb.physical_mm(),
    });
    if let Some(len) = kfb.frame_len() {
        FRAME_PHYS.call_once(|| (fb.ptr, len as u64));
    }
    log_mapped(kfb.width, kfb.height, kfb.stride, packing, wc, kfb.hidpi_scale());
    // The marker writes a BGRX word; on another packing it would show in
    // the wrong color (red on the XRGB2101010 panel of a Mac), so it is
    // painted only where it reads as the green it means, and only in a build
    // that shows its milestones.
    if crate::boot::entry_marker::MILESTONES && packing.pack(0x00_D060) == 0xFF00_D060 {
        paint_mapped_marker(base_va, f.offset, fb.stride, fb.width);
    }
    // The boot log takes the panel from the panel console here, where it can
    // first draw, so no line between the two is lost.
    crate::sys::boot_log::take_screen();
}
