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

use uefi::prelude::*;

use super::cleanup::secure_cleanup_before_jump;
use super::dma_facts::dma_facts;
use super::fb_probe;
use super::gather::gather_system_info;
use super::handoff_init::init_boothandoff;
use super::own_image::own;
use super::settle_kernel::{require_checked_kernel, settle_kernel};
use super::stop_devices::stop_devices;
use super::validate::{halt_map_overflow, validate_and_jump, JumpAddresses};
use super::way_out::require_way_out;
use crate::arch::x86_64::serial::com1_marker;
use crate::entropy::Seed;
use crate::firmware::FirmwareHandoff;
use crate::handoff::jump::{copy_memory_map, finalize_mmap, settle_delay};
use crate::handoff::prepare::allocate_handoff_resources;
use crate::handoff::prepare::fatal_handoff;
use crate::handoff::types::{BootHandoffV1, CryptoHandoff, InstallHandoff};
use crate::loader::KernelImage;
use crate::paging::{build_kernel_pml4, phys_to_directmap_virt, switch_to_kernel_pml4};

pub fn exit_and_jump(
    st: SystemTable<Boot>,
    kernel: &KernelImage,
    cmdline: Option<&str>,
    crypto: CryptoHandoff,
    firmware: FirmwareHandoff,
    seed: &mut Seed,
    tpm_measured: bool,
    install: InstallHandoff,
) -> ! {
    let bs = st.boot_services();
    let allocs = allocate_handoff_resources(&st, cmdline);
    let params =
        gather_system_info(&st, bs, kernel, &crypto, firmware, tpm_measured, &allocs, install);
    let bh_ptr = allocs.boothandoff_addr as *mut BootHandoffV1;
    // SAFETY: `boothandoff_addr` is the page allocate_handoff_resources took
    // for it (4 KiB, at least size_of::<BootHandoffV1>()), identity mapped
    // while boot services run, and nothing else refers to it yet.
    unsafe { init_boothandoff(bh_ptr, &params, seed) };

    let dma = dma_facts(bs, &params);

    // Build the kernel paging contract while UEFI Boot Services
    // can still hand us page-table frames. The new PML4 carries
    // a low identity range over [0, IDENTITY_LOW_BYTES) (so
    // bootloader text/data, the loaded kernel ELF, the handoff
    // struct, the boot stack, the memory map area, and the
    // framebuffer all stay reachable through the CR3 swap: the
    // window is sized to reach firmware image loads above 4 GiB)
    // plus a 256-GiB linear directmap at
    // PML4[256] (the `phys_to_virt` window the kernel asserts
    // on first VM init).
    com1_marker(b"PT0");
    let fb = &params.fb_info;
    let fb_frame = (fb.ptr != 0).then(|| (fb.ptr, fb.stride as u64 * fb.height as u64));
    let own = own(bs);
    let new_pml4 = match build_kernel_pml4(bs, kernel, fb_frame, own) {
        Ok(p) => p,
        Err(e) => fatal_handoff(&st, e),
    };
    com1_marker(b"PT1");
    if kernel.is_upper_half() {
        com1_marker(b"KTXT");
    }

    // Pass stack and handoff as directmap virts, not phys. The
    // identity-low window survives the CR3 swap but the kernel
    // tears it down after the directmap probe; after that, only
    // PML4[256..511] is reachable. Directmap virts work in both
    // worlds.
    let stack_va = match phys_to_directmap_virt(allocs.stack_top as u64) {
        Ok(v) => v,
        Err(e) => fatal_handoff(&st, e),
    };
    let handoff_va = match phys_to_directmap_virt(allocs.boothandoff_addr) {
        Ok(v) => v,
        Err(e) => fatal_handoff(&st, e),
    };

    // Read now: after the CR3 write only what the new tables map is there.
    let to =
        JumpAddresses { entry: kernel.entry_point as u64, stack: stack_va, handoff: handoff_va };
    require_way_out(&st, new_pml4, own, &to);
    require_checked_kernel(&st, kernel);

    fb_probe::latch();
    fb_probe::dot(0);
    crate::display::scenes::forget();
    crate::display::gop::shutdown_for_exit();
    secure_cleanup_before_jump();
    settle_delay();
    com1_marker(b"EBS0");
    fb_probe::dot(1);
    let (_runtime_st, final_mmap) = st.exit_boot_services();
    com1_marker(b"EBS1");
    fb_probe::dot(2);
    // Boot services are gone, so a map that does not fit cannot be retried:
    // the boot stops here rather than run on a map cut short.
    let copied = copy_memory_map(allocs.mmap_addr, allocs.mmap_capacity, &final_mmap);
    let Ok((mmap_ptr, entry_size, entry_count)) = copied else {
        com1_marker(b"MMAPX");
        halt_map_overflow()
    };
    // SAFETY: `bh_ptr` is the page init_boothandoff filled, still mapped by
    // the tables of the firmware, and nothing borrows it here.
    unsafe { finalize_mmap(bh_ptr, mmap_ptr, entry_size, entry_count) };
    com1_marker(b"MMAP1");
    // SAFETY: the page init_boothandoff filled, still mapped by the tables of
    // the firmware, and `finalize_mmap` above kept no reference to it.
    unsafe { stop_devices(bh_ptr, &dma, &final_mmap) };
    com1_marker(b"DMA1");
    settle_kernel(kernel);
    com1_marker(b"KSAME");

    // Switch CR3 to the bootloader-built PML4 immediately before
    // transferring control. After this write, only mappings
    // present in the new PML4 are reachable; the identity-mapped
    // low region keeps the bootloader running code valid
    // through these last instructions.
    fb_probe::dot(3);
    // SAFETY: `new_pml4` is the table build_kernel_pml4 made. That it keeps
    // the whole image of the loader and its stack in place was checked by
    // require_way_out, and boot services were exited above.
    unsafe { switch_to_kernel_pml4(new_pml4) };
    com1_marker(b"CR3OK");
    fb_probe::dot(4);

    fb_probe::dot(5);
    validate_and_jump(to)
}
