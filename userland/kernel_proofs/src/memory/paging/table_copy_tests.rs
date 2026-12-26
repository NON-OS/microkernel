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

//! The copy of a page-table tree into fresh tables: every address maps to
//! the same memory with the same rights in the new tree, no old table is
//! named by it, a 1 GiB leaf the split takes becomes 2 MiB leaves, a table
//! named twice is copied once, and a copy short of a frame gives back all
//! it took.

use super::table_copy::copy;
use super::table_copy_mem::*;

const SAMPLES: [u64; 6] = [
    DIRECT,
    DIRECT + 0x2345_6789,
    DIRECT + (1 << 30) + 0x3F_F123,
    0xFFFF_FFFF_8000_3000,
    0xFFFF_FFFF_8020_0040,
    0xFFFF_FFFF_8000_4000,
];

#[test]
fn every_address_reaches_the_same_memory_with_the_same_rights() {
    let mut m = loader();
    let c = copy(0x1000, &mut m, &direct).expect("enough frames");
    for va in SAMPLES {
        assert_eq!(reach(&m, c.root, va), reach(&m, 0x1000, va), "{va:#x}");
    }
    assert!(reach(&m, 0x1000, SAMPLES[3]).is_some() && reach(&m, 0x1000, SAMPLES[5]).is_none());
}

#[test]
fn the_new_tree_names_no_old_table_and_names_its_own_root() {
    let mut m = loader();
    let c = copy(0x1000, &mut m, &direct).expect("enough frames");
    assert_eq!(c.old, [0x1000, 0x2000, 0x3000, 0x4000, 0x5000]);
    for &f in &c.fresh {
        for e in m.t[&f] {
            assert!(e & P == 0 || !c.old.contains(&(e & ADDR)) || e & PS != 0, "{e:#x}");
        }
    }
    assert_eq!(m.t[&c.root][510] & ADDR, c.root, "the recursive slot");
    assert_eq!(c.fresh.len(), 5 + 2, "five tables and two split leaves");
}

#[test]
fn a_split_leaf_becomes_2_mib_leaves_with_its_flags() {
    let mut m = loader();
    let c = copy(0x1000, &mut m, &direct).expect("enough frames");
    let pdpt = m.t[&c.root][256] & ADDR;
    let link = m.t[&pdpt][1];
    assert_eq!(link & (PS | PAT_L | G), 0, "the link names a table");
    let pd = m.t[&(link & ADDR)];
    for (j, e) in pd.iter().enumerate() {
        assert_eq!(*e, ((1 << 30) + ((j as u64) << 21)) | P | RW | PS | G | PAT_L | NX);
    }
}

#[test]
fn a_leaf_the_split_does_not_take_stays_whole() {
    let mut m = loader();
    let c = copy(0x1000, &mut m, &|_| false).expect("enough frames");
    let pdpt = m.t[&c.root][256] & ADDR;
    assert_eq!(m.t[&pdpt][1], m.t[&0x2000][1]);
    assert_eq!(c.fresh.len(), 5);
}

#[test]
fn a_copy_short_of_a_frame_gives_back_what_it_took() {
    for left in 0..7 {
        let mut m = loader();
        m.left = left;
        let taken = copy(0x1000, &mut m, &direct).err().expect("too few frames");
        assert_eq!(taken.len(), left, "{left}");
    }
}
