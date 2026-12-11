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
//! The L2 cache size of a core: what the host declares (`declare_l2`, on
//! aarch64 from what Linux reports, since EL0 cannot read the cache size
//! registers), else read once from the CPU where it says, on x86-64
//! The deterministic cache leaves of CPUID (4 on Intel, 0x8000001D on AMD).
//! Where neither says, 2 MiB is assumed.

use core::sync::atomic::{AtomicUsize, Ordering};

/// The size assumed where the CPU does not say.
const ASSUMED: usize = 2 << 20;

/// The size found, once looked up; 0 before.
static L2: AtomicUsize = AtomicUsize::new(0);

/// Records the L2 size the host read for this machine; 0 is ignored.
pub fn declare_l2(bytes: usize) {
    if bytes != 0 {
        L2.store(bytes, Ordering::Relaxed);
    }
}

/// Bytes in the L2 cache of one core.
pub fn l2_bytes() -> usize {
    match L2.load(Ordering::Relaxed) {
        0 => {
            let found = read().unwrap_or(ASSUMED);
            L2.store(found, Ordering::Relaxed);
            found
        }
        known => known,
    }
}

/// The bytes a deterministic cache leaf EBX and ECX describe: ways times
/// partitions times line bytes times sets, each stored less one.
pub fn described(ebx: u32, ecx: u32) -> usize {
    let ways = (ebx >> 22) as usize + 1;
    let partitions = ((ebx >> 12) & 0x3ff) as usize + 1;
    let line = (ebx & 0xfff) as usize + 1;
    ways * partitions * line * (ecx as usize + 1)
}

#[cfg(target_arch = "x86_64")]
fn read() -> Option<usize> {
    use core::arch::x86_64::__cpuid;
    let intel = __cpuid(0).eax >= 4;
    let amd = __cpuid(0x8000_0000).eax >= 0x8000_001D;
    let from = |leaf: u32| level_two(leaf);
    intel.then(|| from(4)).flatten().or_else(|| amd.then(|| from(0x8000_001D)).flatten())
}

/// The L2 data or unified cache among the subleaves of a deterministic cache leaf.
#[cfg(target_arch = "x86_64")]
fn level_two(leaf: u32) -> Option<usize> {
    for sub in 0..16 {
        let r = core::arch::x86_64::__cpuid_count(leaf, sub);
        let kind = r.eax & 0x1f;
        if kind == 0 {
            return None;
        }
        let level = (r.eax >> 5) & 7;
        if level == 2 && (kind == 1 || kind == 3) {
            return Some(described(r.ebx, r.ecx));
        }
    }
    None
}

#[cfg(not(target_arch = "x86_64"))]
fn read() -> Option<usize> {
    None
}
