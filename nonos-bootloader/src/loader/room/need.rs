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
//! What the system takes once the kernel runs, set against the memory a
//! machine has left when this loader is done with it. Pure, for the host
//! proofs (boot_proofs); tools/nonos_dev_image/kernel_fit.py reads these
//! figures to count the least memory an image starts in, so the two say
//! the same.

/// The services the kernel starts, up to the desktop with a Terminal open,
/// and the display pool. On the test image at b58f0897c9, booted on 8 GiB
/// (row group main), free memory fell from 6641 MiB as the kernel took the
/// allocator to 5611 MiB as Tide sized its heap: 1030 MiB, of which 256 MiB
/// is the heap's second region, counted apart below since it grows with
/// memory.
pub const SYSTEM_MIB: u64 = 774;

/// The kernel heap's second region, an eighth of memory between these two
/// (src/memory/heap/constants.rs, manager/sizing.rs).
pub const HEAP_MIN_MIB: u64 = 32;
pub const HEAP_MAX_MIB: u64 = 256;

/// The second region the kernel carves on a machine of `ram_mib`.
pub const fn heap_mib(ram_mib: u64) -> u64 {
    let eighth = ram_mib / 8;
    if eighth < HEAP_MIN_MIB {
        HEAP_MIN_MIB
    } else if eighth > HEAP_MAX_MIB {
        HEAP_MAX_MIB
    } else {
        eighth
    }
}

/// What the system takes once the kernel runs on a machine of `ram_mib`.
pub const fn need_mib(ram_mib: u64) -> u64 {
    SYSTEM_MIB + heap_mib(ram_mib)
}

/// None when the `free_mib` left on a machine of `ram_mib` holds what the
/// system takes; else the least memory it starts in, with what is held now
/// held there too, and the larger heap that memory makes.
pub fn least_mib(ram_mib: u64, free_mib: u64) -> Option<u64> {
    if free_mib >= need_mib(ram_mib) {
        return None;
    }
    let held = ram_mib.saturating_sub(free_mib);
    let mut least = ram_mib + 1;
    while least - held < need_mib(least) {
        least += 1;
    }
    Some(least)
}
