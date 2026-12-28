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

//! The steal record of each CPU: one page the kernel owns for the boot, a
//! 64-byte record per CPU named to KVM by that CPU, and its count read
//! back. Under any other hypervisor, or with no feature, nothing is named
//! and the count reads as none.

use core::sync::atomic::{fence, AtomicBool, Ordering};

use spin::Once;

use super::steal_rule::{
    area_of, features_leaf, msr_value, offers, read, MSR_STEAL_TIME, STEAL_AT, TRIES, VERSION_AT,
};
use crate::arch::x86_64::cpu::{cpuid, wrmsr};
use crate::memory::frame_alloc::manager::allocate_frame;
use crate::memory::unified::phys_to_virt;
use crate::smp::MAX_CPUS;

/// The page, its physical and direct-map address; none when no frame was had.
static PAGE: Once<Option<(u64, u64)>> = Once::new();
static NAMED: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];

fn page() -> Option<(u64, u64)> {
    *PAGE.call_once(|| {
        let phys = allocate_frame()?;
        let virt = phys_to_virt(phys)?.as_u64();
        // SAFETY: a frame just allocated for these records, mapped in the
        // direct map for the life of the kernel.
        unsafe { core::ptr::write_bytes(virt as *mut u8, 0, 4096) };
        Some((phys.as_u64(), virt))
    })
}

/// Names the record of this CPU to KVM, when KVM offers one. Once per CPU,
/// from that CPU; whether it is named.
pub fn register_this_cpu() -> bool {
    let cpu = crate::smp::cpu_id();
    let Some(off) = area_of(cpu) else { return false };
    let Some(leaf) = features_leaf(&super::probe::read()) else { return false };
    if !offers(cpuid(leaf).0) {
        return false;
    }
    let Some((phys, _)) = page() else { return false };
    let Some(value) = msr_value(phys + off as u64) else { return false };
    // SAFETY: KVM offers this MSR (checked above), and the record it names is
    // a page the kernel owns and never gives back.
    unsafe { wrmsr(MSR_STEAL_TIME, value) };
    NAMED[cpu].store(true, Ordering::Release);
    true
}

/// The time KVM held `cpu` from running while it could run, in
/// nanoseconds since its record was named; none when it has none.
pub fn stolen_ns(cpu: usize) -> Option<u64> {
    if cpu >= MAX_CPUS || !NAMED[cpu].load(Ordering::Acquire) {
        return None;
    }
    let (_, virt) = (*PAGE.get()?)?;
    let at = virt as usize + area_of(cpu)?;
    read(
        || {
            // SAFETY: inside the page above; KVM writes the record, so the
            // reads are volatile and fenced as the version protocol asks.
            unsafe {
                let before = core::ptr::read_volatile((at + VERSION_AT) as *const u32);
                fence(Ordering::Acquire);
                let steal = core::ptr::read_volatile((at + STEAL_AT) as *const u64);
                fence(Ordering::Acquire);
                let after = core::ptr::read_volatile((at + VERSION_AT) as *const u32);
                (before, steal, after)
            }
        },
        TRIES,
    )
}
