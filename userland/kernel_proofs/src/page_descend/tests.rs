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

use std::collections::HashMap;

use super::descend::{last_table, Stop, Tables, ENTRIES};
use crate::arch::paging::descriptor;

/// Page tables as a map from physical address to table. Reading any other
/// address is the walk taking a frame that is not a table for one, and
/// fails the test.
struct Mem {
    tables: HashMap<u64, [u64; ENTRIES]>,
    next: u64,
    frames: usize,
}

impl Mem {
    fn new(frames: usize) -> Mem {
        let mut tables = HashMap::new();
        tables.insert(ROOT, [0; ENTRIES]);
        Mem { tables, next: 0x10_0000, frames }
    }
}

// SAFETY: every table lives in the map under its own address, `table`
// borrows it through `&mut self`, and `fresh` inserts a zeroed one at an
// address no table has.
unsafe impl Tables for Mem {
    fn table(&mut self, pa: u64) -> &mut [u64; ENTRIES] {
        self.tables.get_mut(&pa).unwrap_or_else(|| panic!("{pa:#x} read as a table"))
    }

    fn fresh(&mut self) -> Option<u64> {
        if self.frames == 0 {
            return None;
        }
        self.frames -= 1;
        self.next += 0x1000;
        self.tables.insert(self.next, [0; ENTRIES]);
        Some(self.next)
    }
}

const ROOT: u64 = 0x1000;
const VA: u64 = 0x0000_4020_0060_3000;
use descriptor::flags::{HUGE, PRESENT};

fn idx(level: u32) -> usize {
    ((VA >> (12 + 9 * (level - 1))) & 0x1FF) as usize
}

#[test]
fn grows_three_tables_then_finds_them() {
    let mut m = Mem::new(3);
    let l1 = last_table(&mut m, ROOT, VA, true).unwrap();
    assert_eq!(m.frames, 0);
    assert_eq!(last_table(&mut m, ROOT, VA, false), Ok(l1));
    assert_eq!(last_table(&mut m, ROOT, VA, true), Ok(l1));
}

#[test]
fn absent_levels_are_named_without_grow() {
    let mut m = Mem::new(3);
    assert_eq!(last_table(&mut m, ROOT, VA, false), Err(Stop::Absent(4)));
    assert_eq!(m.tables.len(), 1);
}

#[test]
fn no_frame_is_refused() {
    let mut m = Mem::new(1);
    assert_eq!(last_table(&mut m, ROOT, VA, true), Err(Stop::NoFrame));
}

/// A 2 MiB block at level 2 and a 1 GiB block at level 3: the walk stops
/// there and writes nothing, growing or not. Without the block check it
/// reads the frame of the block (0x4000_0000) as a table and panics.
#[test]
fn a_block_stops_the_walk() {
    for level in [2u32, 3] {
        let mut m = Mem::new(3);
        let mut at = ROOT;
        for l in (level + 1..=4).rev() {
            let t = m.fresh().unwrap();
            m.table(at)[idx(l)] = descriptor::table(t, true);
            at = t;
        }
        m.table(at)[idx(level)] = descriptor::leaf(0x4000_0000, PRESENT | HUGE);
        let before = m.tables.clone();
        for grow in [false, true] {
            assert_eq!(last_table(&mut m, ROOT, VA, grow), Err(Stop::Block(level as u8)));
        }
        assert_eq!(m.tables, before);
    }
}
