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

//! The boot sequence, as an ordered list of stages. The file of each stage carries
//! the argument for why it sits where it does; the ordering constraints are
//! real and none of these lines move without reading them.

use super::init_arch_firmware::init_arch_firmware;
use super::init_arch_framebuffer::init_arch_framebuffer;
use super::init_arch_memory_and_framebuffer::init_arch_memory_and_framebuffer;
use super::init_boot_entropy::init_boot_entropy;
use super::init_core_services::init_core_services;
use super::init_dma_protection::init_dma_protection;
use super::init_extended_state::init_extended_state;
use super::init_runtime::{init_device_routing, init_process_runtime};
use super::init_vm_and_protection::{enforce_cpu_protection, init_vm_and_protection};
use crate::boot::handoff::KernelHandoff;
use crate::sys::boot_log;

pub fn microkernel_init(handoff: &KernelHandoff) {
    crate::sys::bench::mark(b"microkernel_init_start");
    // Ahead of every stage that derives from it. The canary and the allocator
    // seeds read the boot nonce and fall back to a constant when it is unset,
    // so a stage that runs before this one keeps the constant for the boot.
    init_boot_entropy();
    init_arch_memory_and_framebuffer(handoff);
    let cursor_y = handoff.framebuffer.map(|fb| fb.cursor_y).unwrap_or(0);
    boot_log::init_after_fb(cursor_y);
    boot_log::ok("NONOS", "Microkernel init");

    init_arch_firmware(handoff);
    init_core_services(handoff);
    init_vm_and_protection();

    // The choices made in kernel setup, once the directmap reads them and
    // before the first of them acts, the DMA posture just below.
    crate::boot::handoff::read_setup();

    // Immediately after paging, because reaching a remapping unit means
    // mapping its register window, and long before any driver capsule is in
    // a position to ask a device for DMA.
    // The loader's DMA record acted on before any unit is probed, so the
    // bring-up below starts from the stops, blocks and scanout it decided.
    #[cfg(target_arch = "x86_64")]
    crate::arch::x86_64::dma_pass::run_boot_pass();
    init_dma_protection();
    // After the IOMMU: the pass and the bring-up are soft-float and read
    // neither the CPU feature cache nor the xstate record, so they follow
    // paging at once. Before the process runtime and the APs, which use the
    // extended state and mirror it.
    init_extended_state();

    // After the heap, because the AEAD check allocates its output, and before
    // anything verifies a capsule signature. These primitives are what the
    // kernel signs and seals with, and until this ran, nothing on the machine
    // had ever checked them against a published answer.
    let _ = crate::crypto::application::certification::run_selftest();

    // Runs here rather than earlier because seeding the broker walks PCI
    // config space, which needs the paging manager to hand out a register
    // window. On x86_64 the boot path has already done this and the call
    // returns without repeating it.
    crate::kernel_core::init::init_platform_baseline();
    // Measured here because the counter frequency and the IPC secret are both
    // up by now, and nothing else is competing for the machine yet, which is
    // the only point in a boot where a quantile means anything.
    #[cfg(feature = "nonos-bench-micro")]
    crate::sys::microbench::run();
    // The framebuffer is MMIO-mapped only now: mapping it needs the paging
    // manager, which init_unified_vm brings up. Doing it in the early
    // memory/framebuffer step failed to map on real GOP framebuffers because
    // the page-table machinery was not ready yet.
    init_arch_framebuffer(handoff);
    // Only now is the framebuffer window known: registered with the seeded
    // broker any earlier, it was never published and no GPU claim was seen
    // to take the scanout, so the kernel kept drawing where nothing showed.
    crate::hardware::broker::register_boot_framebuffer();
    enforce_cpu_protection(handoff);

    init_device_routing();
    init_process_runtime();

    // Run here rather than earlier: the crypto the suite times needs its keys
    // up, and the counter needs the clock anchored. Nothing after this point
    // depends on the results, so a slow run delays the boot and breaks nothing.
    #[cfg(feature = "nonos-bench-micro")]
    crate::sys::bench::suite::run_all();

    // After the heap, which the SME area of a task comes from, and before any
    // other CPU runs, so the boot CPU is the proof alone.
    #[cfg(all(target_arch = "aarch64", feature = "nonos-proof-sme"))]
    crate::arch::aarch64::fpu::sme_proof::run();
    // After the clock, which bounds it; before any other CPU runs.
    #[cfg(all(target_arch = "aarch64", feature = "nonos-apple-smc-probe"))]
    crate::arch::aarch64::apple::smc_window::probe_and_report();

    super::super::start_secondary::start_secondary_cpus();
    // C3 of ADR 0004 times a page fault on a second CPU behind a searcher,
    // so it waits for the other CPUs.
    #[cfg(all(feature = "nonos-bench-micro", feature = "nonos-staged-load"))]
    crate::sys::bench::suite::run_after_smp();

    boot_log::ok("NONOS", "Core ready");
    crate::sys::bench::mark(b"microkernel_core_ready");
}
