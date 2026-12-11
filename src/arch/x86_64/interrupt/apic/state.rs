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

//! Local APIC globals (init, x2APIC and TSC deadline flags, MMIO base,
//! cached id, TPR) and the MSR helpers `rdmsr`, `wrmsr`, the range-checked
//! `x2apic_write`, and `cpuid`.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use x86_64::registers::model_specific::Msr;

pub static INITIALIZED: AtomicBool = AtomicBool::new(false);
pub static X2APIC_MODE: AtomicBool = AtomicBool::new(false);
pub static TSC_DEADLINE_MODE: AtomicBool = AtomicBool::new(false);
pub static MMIO_BASE: AtomicU64 = AtomicU64::new(0);
pub static CACHED_ID: AtomicU32 = AtomicU32::new(0);
pub static CURRENT_TPR: AtomicU8 = AtomicU8::new(0);

/// Reads MSR `msr`; for the MSRs of the APIC (IA32_APIC_BASE, the x2APIC
/// range, TSC_DEADLINE, POWER_CTL), present where this module uses them.
#[inline(always)]
pub fn rdmsr(msr: u32) -> u64 {
    // SAFETY: RDMSR at ring 0 changes no state; the module reads only MSRs
    // the CPU reported (x2APIC in x2APIC mode, TSC_DEADLINE when CPUID has
    // it). An absent one raises #GP, a fault and not undefined behaviour.
    unsafe { Msr::new(msr).read() }
}

/// Writes `val` to MSR `msr`.
///
/// # Safety
/// `msr` is one of the local APIC registers (or POWER_CTL / TSC_DEADLINE)
/// and the write leaves the APIC in a state the kernel interrupt handling
/// expects: an unmasked LVT names a vector with a gate, an IPI goes only to
/// a CPU ready for it.
#[inline(always)]
pub unsafe fn wrmsr(msr: u32, val: u64) {
    // SAFETY: WRMSR at ring 0 of an APIC MSR (this fn contract); what the
    // value does is the caller to answer for.
    unsafe { Msr::new(msr).write(val) }
}

/// Writes `val` to an x2APIC register, MSRs 0x800..=0x8FF; any other
/// number is ignored. As the MMIO register of the xAPIC path writes, it only
/// programs the local APIC of this CPU.
#[inline(always)]
pub fn x2apic_write(msr: u32, val: u64) {
    if (0x800..=0x8FF).contains(&msr) {
        // SAFETY: an x2APIC register (range checked): the write programs the
        // local APIC, never paging, segments or memory types. Outside
        // x2APIC mode it raises #GP, a fault and not undefined behaviour.
        unsafe { wrmsr(msr, val) }
    }
}

#[inline(always)]
pub fn cpuid(leaf: u32, sub: u32) -> (u32, u32, u32, u32) {
    let r = core::arch::x86_64::__cpuid_count(leaf, sub);
    (r.eax, r.ebx, r.ecx, r.edx)
}

pub fn has_xapic() -> bool {
    let (_, _, _, edx) = cpuid(1, 0);
    (edx & (1 << 9)) != 0
}

pub fn has_x2apic() -> bool {
    let (_, _, ecx, _) = cpuid(1, 0);
    (ecx & (1 << 21)) != 0
}

pub fn has_tsc_deadline() -> bool {
    let (_, _, ecx, _) = cpuid(1, 0);
    (ecx & (1 << 24)) != 0
}

#[inline]
pub fn is_initialized() -> bool {
    INITIALIZED.load(Ordering::Acquire)
}

#[inline]
pub fn is_x2apic() -> bool {
    X2APIC_MODE.load(Ordering::Acquire)
}

#[inline]
pub fn supports_tsc_deadline() -> bool {
    TSC_DEADLINE_MODE.load(Ordering::Acquire)
}
