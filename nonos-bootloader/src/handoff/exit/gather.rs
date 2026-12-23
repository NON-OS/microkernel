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

use super::handoff_init::HandoffInitParams;
use crate::firmware::FirmwareHandoff;
use crate::handoff::config::{get_acpi_rsdp, get_framebuffer_info, get_smbios_entry};
use crate::handoff::prepare::{
    build_handoff_flags, detect_cpu_security_features, estimate_tsc_frequency, fatal_handoff,
    HandoffAllocations,
};
use crate::handoff::timing::get_uefi_time_epoch;
use crate::handoff::types::{CryptoHandoff, InstallHandoff};
use crate::loader::KernelImage;
use crate::paging::where_kernel_reads;
use uefi::prelude::*;
use uefi::table::boot::BootServices;

/// Collect all system info needed for kernel handoff before ExitBootServices.
pub fn gather_system_info(
    st: &SystemTable<Boot>,
    bs: &BootServices,
    kernel: &KernelImage,
    crypto: &CryptoHandoff,
    mut firmware: FirmwareHandoff,
    tpm_measured: bool,
    allocs: &HandoffAllocations,
    mut install: InstallHandoff,
) -> HandoffInitParams {
    let fb_info = get_framebuffer_info(bs);
    // Paint the framebuffer the kernel will inherit onto the splash: on a
    // machine with no serial console, a photo of this line is the only way
    // to see what place and layout the firmware actually handed over.
    crate::display::log_panel::log_ok(
        alloc::format!(
            "fb {} stride {} fmt {}",
            crate::display::gop::fb_place(fb_info.ptr),
            fb_info.stride,
            fb_info.pixel_format
        )
        .as_bytes(),
    );
    let (smep, smap, umip) = detect_cpu_security_features();
    if install.dma_consent {
        crate::display::log_panel::log_ok(if crate::boot_entry::EMULATION_CONSENT {
            b"no DMA protection: allowed by this development emulation build"
        } else {
            b"no DMA protection: allowed by a person at this machine"
        });
    }
    /* The pool of the firmware may lie anywhere; the kernel reads up to the
     * end of its linear map. */
    let left = install.regions_mut().map(|m| (&mut m.base, m.size));
    let blobs = firmware.entries.iter_mut().map(|f| (&mut f.ptr, u64::from(f.size)));
    for (base, size) in left.chain(blobs) {
        // SAFETY: a region is loader data this boot wrote and a firmware blob
        // is part of the image of the loader, each `size` bytes long.
        match unsafe { where_kernel_reads(bs, *base, size) } {
            Some(at) => *base = at,
            None => fatal_handoff(st, "Not enough memory for the files the kernel is left"),
        }
    }
    let acpi_rsdp = get_acpi_rsdp(st);
    HandoffInitParams {
        fb_info,
        acpi_rsdp,
        smbios_entry: get_smbios_entry(st),
        unix_epoch_ms: get_uefi_time_epoch(st),
        tsc_hz: estimate_tsc_frequency(bs),
        handoff_flags: build_handoff_flags(
            fb_info.ptr != 0,
            acpi_rsdp != 0,
            crypto,
            tpm_measured,
            smep,
            smap,
            umip,
            install.dma_consent,
            crate::entropy::seed_from_firmware(),
            cfg!(target_arch = "x86_64") && kernel.is_upper_half(),
        ),
        entry_point: kernel.entry_point as u64,
        cmdline_addr: allocs.cmdline_addr,
        crypto: *crypto,
        firmware,
        modules_addr: allocs.modules_addr,
        install,
    }
}
