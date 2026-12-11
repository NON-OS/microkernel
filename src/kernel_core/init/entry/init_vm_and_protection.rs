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

//! Paging, then the ring-0 restrictions that only mean something once paging
//! is settled.

use super::fatal::fatal;
use crate::boot::handoff::{ArchSpecificHandoff, KernelHandoff};
use crate::memory::mmu;

pub(super) fn init_vm_and_protection() {
    // VM/paging must be ready before any process creator runs: the process
    // tables come after this, and init is created once in `microkernel_main`.
    if let Err(e) = crate::memory::unified::init_unified_vm() {
        fatal("memory: init_unified_vm failed", e);
    }
    super::init_heap_region::init_heap_region();

    // Here rather than earlier: CR0.WP starts enforcing read-only kernel
    // mappings, so the tables have to be the ones the kernel will keep. SMAP
    // is safe on this design because the kernel reaches user memory only
    // through the directmap, whose leaves the bootloader builds without the
    // user bit, so a supervisor access to a user page never happens. A part
    // without execute-never is fatal: that same directmap is built NX, and
    // with EFER.NXE clear the whole window stays executable.
    #[cfg(target_arch = "x86_64")]
    if mmu::init_mmu().is_err() {
        fatal("memory: init_mmu failed", "no execute-never support");
    }
    #[cfg(target_arch = "x86_64")]
    match mmu::protection_flags() {
        Ok(flags) => mmu::report_protection(flags),
        Err(_) => fatal("memory: protection flags unreadable", "mmu not initialised"),
    }
    #[cfg(target_arch = "aarch64")]
    report_el1_protection();
    arm_stack_guards();
    super::report_sections::report_kernel_sections();
}

/// Apply the x86 CPU floor after the panel is ready to show a refusal.
pub(super) fn enforce_cpu_protection(handoff: &KernelHandoff) {
    if !matches!(handoff.arch, ArchSpecificHandoff::X86_64 { .. }) {
        return;
    }
    let Ok(flags) = mmu::protection_flags() else {
        fatal("CPU protection", "MMU protection flags unavailable");
    };
    let release = cfg!(any(
        feature = "nonos-release",
        all(feature = "nonos-production", not(feature = "nonos-dev-attest"))
    ));
    if let Some(reason) = flags.release_boot_refusal(release) {
        fatal("CPU protection", reason);
    }
    if !flags.umip_enabled {
        crate::sys::boot_log::error("CPU protection: UMIP unavailable");
    }
}

/// Take the guard page under each of the boot the fault of CPU stacks out of the
/// address space. Not fatal on a short count: the machine has been running on
/// these stacks unguarded since GDT setup, so failing to arm leaves it exactly
/// where it already was, and saying so is worth more than halting.
#[cfg(target_arch = "x86_64")]
fn arm_stack_guards() {
    use crate::arch::x86_64::gdt;
    let armed = gdt::arm_bsp_guards();
    let want = gdt::guards_per_cpu();
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[STACK-GUARD] bsp armed ").dec(armed as u64).str(b"/").dec(want as u64);
    if armed != want {
        l.str(b" WARNING overflow can still reach the next stack");
    }
    l.end();
}

#[cfg(not(target_arch = "x86_64"))]
fn arm_stack_guards() {}

/*
 * aarch64 has no control-register switch for what init_mmu turns on for x86_64:
 * execute-never and read-only are PXN, UXN and AP[2] in every descriptor the
 * encoder writes. PAN, the SMAP counterpart, is set on every CPU that has it
 * (arch::aarch64::security::pan), so the line says on, or absent where the CPU
 * has none, as the [HARDEN] line does.
 */
#[cfg(target_arch = "aarch64")]
fn report_el1_protection() {
    use crate::arch::aarch64::cpu::{has_feature, CpuFeature};
    let pan: &[u8] = if has_feature(CpuFeature::Pan) { b"on" } else { b"absent" };
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[CPU-PROT] aarch64 pxn=descriptor uxn=descriptor ro=descriptor pan=").str(pan).end();
}
