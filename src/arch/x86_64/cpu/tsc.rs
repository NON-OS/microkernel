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

//! Time stamp counter reads: `rdtsc`, `rdtsc_serialized` behind an
//! `lfence`, and `rdtscp` with the `IA32_TSC_AUX` value.

use core::arch::asm;

#[inline]
pub fn rdtsc() -> u64 {
    let low: u32;
    let high: u32;

    // SAFETY: RDTSC reads the time-stamp counter and touches no memory; the kernel never sets
    // CR4.TSD, so it does not fault.
    unsafe {
        asm!(
            "rdtsc",
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }

    ((high as u64) << 32) | (low as u64)
}

#[inline]
pub fn rdtsc_serialized() -> u64 {
    let low: u32;
    let high: u32;

    // SAFETY: as rdtsc, after an LFENCE that only orders it behind earlier instructions.
    unsafe {
        asm!(
            "lfence",
            "rdtsc",
            out("eax") low,
            out("edx") high,
            options(nomem, nostack)
        );
    }

    ((high as u64) << 32) | (low as u64)
}

#[inline]
pub fn rdtscp() -> (u64, u32) {
    let low: u32;
    let high: u32;
    let aux: u32;

    // SAFETY: RDTSCP reads the counter and IA32_TSC_AUX and touches no memory. Without RDTSCP it
    // raises #UD, a fault and not undefined behaviour; callers check CPUID first.
    unsafe {
        asm!(
            "rdtscp",
            out("eax") low,
            out("edx") high,
            out("ecx") aux,
            options(nomem, nostack, preserves_flags)
        );
    }

    (((high as u64) << 32) | (low as u64), aux)
}
