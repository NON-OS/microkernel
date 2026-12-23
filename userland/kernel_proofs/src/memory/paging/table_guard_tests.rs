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

//! The direct-map entry of a pool block: the walk finds the entry that
//! maps an address, and only a present 2 MiB leaf of exactly the block is
//! made read-only or writable, every other bit kept.

use super::table_copy_mem::*;
use super::table_guard::{find, guarded};

fn read(m: &Mem) -> impl Fn(u64, usize) -> Option<u64> + '_ {
    |t, i| m.t.get(&t).map(|t| t[i])
}

#[test]
fn the_walk_stops_at_the_entry_that_maps_the_address() {
    let m = loader();
    assert_eq!(find(0x1000, DIRECT + (1 << 30) + 0x1234, &read(&m)), Some((0x2000, 1, 3)));
    assert_eq!(find(0x1000, 0xFFFF_FFFF_8020_0000, &read(&m)), Some((0x4000, 1, 2)));
    assert_eq!(find(0x1000, 0xFFFF_FFFF_8000_3000, &read(&m)), Some((0x5000, 3, 1)));
    assert_eq!(find(0x1000, 0xFFFF_FFFF_8000_4000, &read(&m)), Some((0x5000, 4, 1)));
    assert_eq!(find(0x1000, 0x40_0000, &read(&m)), Some((0x1000, 0, 4)), "absent at the root");
    assert_eq!(find(0x7000, 0, &read(&m)), None, "a table that cannot be read");
}

#[test]
fn only_a_2_mib_leaf_of_the_block_is_guarded() {
    let leaf = 0x4060_0000 | P | RW | PS | G | NX;
    assert_eq!(guarded(leaf, 2, 0x4060_0000, true), Some(leaf & !RW));
    assert_eq!(guarded(leaf & !RW, 2, 0x4060_0000, false), Some(leaf));
    assert_eq!(guarded(leaf, 2, 0x4080_0000, true), None, "another block");
    assert_eq!(guarded(leaf, 3, 0x4060_0000, true), None, "a 1 GiB leaf");
    assert_eq!(guarded(leaf & !PS, 2, 0x4060_0000, true), None, "a table of 4 KiB leaves");
    assert_eq!(guarded(leaf & !P, 2, 0x4060_0000, true), None, "absent");
    assert_eq!(guarded(0x4060_0000 | P | RW, 1, 0x4060_0000, true), None, "a 4 KiB leaf");
}
