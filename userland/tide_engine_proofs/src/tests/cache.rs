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
//! The fields of a deterministic cache leaf give the bytes of the cache, and the L2
//! size the engine reads is one a core can have.

use tide_engine::kernels::{described, l2_bytes};

/// EBX as CPUID packs it: ways, partitions and line bytes, each less one.
fn ebx(ways: u32, partitions: u32, line: u32) -> u32 {
    (ways - 1) << 22 | (partitions - 1) << 12 | (line - 1)
}

#[test]
fn leaf_fields_give_the_cache_bytes() {
    // Sapphire Rapids' L2: 16 ways of 2048 sets of 64-byte lines.
    assert_eq!(described(ebx(16, 1, 64), 2047), 2 << 20);
    // The L2 of Zen 4: 8 ways of 2048 sets of 64-byte lines.
    assert_eq!(described(ebx(8, 1, 64), 2047), 1 << 20);
    // The client L2 of Skylake: 4 ways of 1024 sets.
    assert_eq!(described(ebx(4, 1, 64), 1023), 256 << 10);
}

#[test]
fn the_l2_read_is_a_core_sized_cache() {
    let l2 = l2_bytes();
    assert!((128 << 10..=64 << 20).contains(&l2), "{l2} bytes");
    assert_eq!(l2, l2_bytes(), "read once and kept");
}
