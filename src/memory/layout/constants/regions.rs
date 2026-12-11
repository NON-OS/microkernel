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

//! Canonical kernel virtual layout.
//!
//! The directmap lives at PML4[256] (0xFFFF_8000_0000_0000), the
//! lowest canonical kernel-half address. A 256-GiB linear window
//! fits inside PML4[256] 512-GiB span, covers any production RAM
//! target, and never overflows when a u64 phys is added to the
//! base (the prior 0xFFFF_FFFF_B000_0000 base wrapped for any phys
//! >= 0x5000_0000, silently producing low-half addresses).
//!
//! Heap (PML4[510]) and the KVM ad-hoc window (also PML4[510]) keep
//! their existing bases so call sites that hardcode them stay
//! valid.

pub const DIRECTMAP_BASE: u64 = 0xFFFF_8000_0000_0000;
#[cfg(not(target_arch = "aarch64"))]
pub const DIRECTMAP_SIZE: u64 = 0x0000_0040_0000_0000;
// Apple M3 and later start RAM at 1 TiB, past PML4[256] 512 GiB, so the
// aarch64 window runs over the level 0 entries from 256 up: 64 TiB, the
// first 128 of them, which ends well short of the heap at 510. What is
// mapped inside it is still only RAM (mmu::direct_map).
#[cfg(target_arch = "aarch64")]
pub const DIRECTMAP_SIZE: u64 = 0x0000_4000_0000_0000;

// The aarch64 kernel stack window (src/arch/aarch64/mmu/stack_window.rs):
// one level 0 entry of its own, below those of the heap, where no slide reaches.
pub const KSTACK_WINDOW_BASE: u64 = 0xFFFF_FE80_0000_0000;
pub const KSTACK_WINDOW_SIZE: u64 = 0x0000_0080_0000_0000;

pub const KHEAP_BASE: u64 = 0xFFFF_FF00_0000_0000;
pub const KHEAP_SIZE: u64 = 0x0000_0000_1000_0000;
pub const KVM_BASE: u64 = 0xFFFF_FF10_0000_0000;
pub const KVM_SIZE: u64 = 0x0000_0000_2000_0000;

// The stack window sits between the direct map and the heap, and the slide
// only ever moves the heap and what follows it up.
const _: () = assert!(DIRECTMAP_BASE + DIRECTMAP_SIZE <= KSTACK_WINDOW_BASE);
const _: () = assert!(KSTACK_WINDOW_BASE + KSTACK_WINDOW_SIZE <= KHEAP_BASE);
