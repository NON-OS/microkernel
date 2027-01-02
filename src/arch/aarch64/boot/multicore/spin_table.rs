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

//! Releasing a CPU that firmware parked on a spin table, as the Raspberry
//! Pi 4 does: no PSCI, just a 64-bit location per CPU that it polls with
//! WFE until a non-zero entry address appears (Devicetree Specification
//! v0.4, 5.4.2).
//!
//! The parked CPU reads with its MMU and caches off, so everything it will
//! read, the release word and its record, is written to the point of
//! coherency first (Arm ARM, DDI 0487, DC CVAC and the cache-disabled
//! behaviour of data accesses), and SEV follows a DSB so the wake cannot
//! overtake the write it announces.

use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::mmu::pointer::ram;
use crate::arch::cache_flush::flush_and_fence;

/// Write `entry` to the release word at `release` and wake the parked CPUs.
///
/// The word has to be RAM the kernel maps, and 8-byte aligned, or the tree
/// is wrong and the write would land on something else.
pub(super) fn release(info: &BootInfo, release: u64, entry: u64) -> Result<(), &'static [u8]> {
    let in_ram = info.memory_map().iter().any(|r| release >= r.base && release - r.base < r.size);
    if !release.is_multiple_of(8) || !in_ram {
        return Err(b"cpu-release-addr is not aligned RAM");
    }
    let word = ram::<u64>(release).ok_or(&b"cpu-release-addr is past the direct map"[..])?;
    // SAFETY: the address is aligned RAM inside the direct map of the kernel, and
    // firmware gave this word to the parked CPU, so no Rust object lives there.
    unsafe { core::ptr::write_volatile(word, entry) };
    flush_and_fence(word as u64, 8);
    // SAFETY: SEV only signals the event register of every CPU.
    unsafe { core::arch::asm!("sev", options(nomem, nostack, preserves_flags)) };
    Ok(())
}
