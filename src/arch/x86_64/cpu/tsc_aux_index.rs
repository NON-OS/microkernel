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

//! Which CPU this is, read from its own IA32_TSC_AUX (NKA-2026-164).
//!
//! Every CPU writes its dense index there when it registers, and RDPID or
//! RDTSCP read it back in one instruction. CPUID, the other way to ask, is
//! an unconditional VM exit under hardware virtualization, and the index is
//! asked for on every syscall, timer tick and context switch. The register
//! is privileged to write, per CPU, and never read before this kernel wrote
//! it: the boot CPU turns the read on only after writing its own, and an AP
//! clears it first thing in Rust, so a value firmware left is never taken.

use core::sync::atomic::{AtomicU8, Ordering};

use super::cpuid_core::cpuid;
use super::msr_core::wrmsr;
use super::tsc_aux_word::{decode, encode};

const IA32_TSC_AUX: u32 = 0xC000_0103;

const OFF: u8 = 0;
const BY_RDPID: u8 = 1;
const BY_RDTSCP: u8 = 2;

/// How `index` reads the register; OFF until the boot CPU wrote its own.
static READ: AtomicU8 = AtomicU8::new(OFF);

/// How this CPU reads IA32_TSC_AUX; OFF without RDPID and RDTSCP.
fn reader() -> u8 {
    let rdpid = cpuid(0).0 >= 7 && cpuid(7).2 & (1 << 22) != 0;
    let rdtscp = cpuid(0x8000_0000).0 >= 0x8000_0001 && cpuid(0x8000_0001).3 & (1 << 27) != 0;
    if rdpid {
        BY_RDPID
    } else if rdtscp {
        BY_RDTSCP
    } else {
        OFF
    }
}

/// Writes index 0 on the boot CPU and turns the read on, where the CPU has
/// the register, and names the instruction; None leaves every caller on CPUID.
///
/// # Safety
/// Ring 0, on the boot CPU, once, before any AP is started.
pub unsafe fn enable_on_boot_cpu() -> Option<&'static str> {
    let (how, name) = match reader() {
        BY_RDPID => (BY_RDPID, "RDPID"),
        BY_RDTSCP => (BY_RDTSCP, "RDTSCP"),
        _ => return None,
    };
    let word = encode(0)?;
    // SAFETY: IA32_TSC_AUX exists where RDPID or RDTSCP does (reader), and
    // nothing the kernel relies on reads it but `index`.
    unsafe { wrmsr(IA32_TSC_AUX, word as u64) };
    READ.store(how, Ordering::Release);
    Some(name)
}

/// Clears the register of this CPU, so nothing read before `record` names one.
///
/// # Safety
/// Ring 0, on an AP, first thing in its Rust entry.
pub unsafe fn forget() {
    if reader() != OFF {
        // SAFETY: the register exists (reader); 0 names no CPU.
        unsafe { wrmsr(IA32_TSC_AUX, 0) };
    }
}

/// Writes `index` into the register of this CPU once it is registered as `index`
/// and reads it back. A CPU that does not read back its own index turns the
/// read off for every CPU, which then asks CPUID again.
///
/// # Safety
/// Ring 0, on the CPU whose dense index is `index`, after `forget`.
pub unsafe fn record(index: u32) {
    if READ.load(Ordering::Acquire) == OFF {
        return;
    }
    if let Some(word) = encode(index) {
        // SAFETY: READ is on, so the register exists on this machine.
        unsafe { wrmsr(IA32_TSC_AUX, word as u64) };
    }
    if self::index() != Some(index as usize) {
        READ.store(OFF, Ordering::Release);
        crate::log_warn!("[SMP] CPU {} misread IA32_TSC_AUX: every CPU asks CPUID", index);
    }
}

/// The dense index of this CPU from its register; None while the read is off.
#[inline]
pub fn index() -> Option<usize> {
    let word = match READ.load(Ordering::Acquire) {
        BY_RDPID => rdpid(),
        BY_RDTSCP => super::tsc::rdtscp().1,
        _ => return None,
    };
    decode(word, crate::smp::MAX_CPUS)
}

#[inline]
fn rdpid() -> u32 {
    let value: u64;
    // SAFETY: only reached with READ set to BY_RDPID, which reader chose
    // because CPUID reported RDPID; it reads IA32_TSC_AUX, touching no memory.
    unsafe {
        core::arch::asm!("rdpid {}", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value as u32
}
