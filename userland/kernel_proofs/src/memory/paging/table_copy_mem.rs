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

//! A fake memory of page tables for the copy tests, and a loader tree in it.

use super::table_copy::Tables;
use std::collections::HashMap;

pub const ADDR: u64 = 0x000F_FFFF_FFFF_F000;
pub const P: u64 = 1;
pub const RW: u64 = 2;
pub const PS: u64 = 1 << 7;
pub const G: u64 = 1 << 8;
pub const PAT_L: u64 = 1 << 12;
pub const NX: u64 = 1 << 63;
pub const DIRECT: u64 = 0xFFFF_8000_0000_0000;

pub struct Mem {
    pub t: HashMap<u64, [u64; 512]>,
    pub next: u64,
    pub left: usize,
}

impl Tables for Mem {
    fn entry(&self, table: u64, i: usize) -> Option<u64> {
        self.t.get(&table).map(|t| t[i])
    }
    fn fresh(&mut self) -> Option<u64> {
        self.left = self.left.checked_sub(1)?;
        self.next += 0x1000;
        self.t.insert(self.next, [0; 512]);
        Some(self.next)
    }
    fn set(&mut self, table: u64, i: usize, value: u64) {
        self.t.get_mut(&table).expect("a fresh table")[i] = value;
    }
}

/// Root 0x1000: PML4[256] -> PDPT 0x2000 with two 1 GiB leaves; PML4[511]
/// -> 0x3000 -> PD 0x4000 -> PT 0x5000 with one 4 KiB leaf and a 2 MiB
/// leaf beside it; PML4[510] names the root.
pub fn loader() -> Mem {
    let mut t = HashMap::new();
    let mut put = |at: u64, i: usize, v: u64| t.entry(at).or_insert([0; 512])[i] = v;
    put(0x1000, 256, 0x2000 | P | RW);
    put(0x2000, 0, P | RW | PS | G | NX);
    put(0x2000, 1, (1 << 30) | P | RW | PS | G | PAT_L | NX);
    put(0x1000, 511, 0x3000 | P | RW);
    put(0x3000, 510, 0x4000 | P | RW);
    put(0x4000, 0, 0x5000 | P | RW);
    put(0x4000, 1, 0x20_0000 | P | PS | G);
    put(0x5000, 3, 0x9000 | P | G);
    put(0x1000, 510, 0x1000 | P | RW);
    for f in [0x2000, 0x3000, 0x4000, 0x5000] {
        t.entry(f).or_insert([0; 512]);
    }
    Mem { t, next: 0x10_0000, left: usize::MAX }
}

/// The memory and rights `va` reaches from `root`.
pub fn reach(m: &Mem, root: u64, va: u64) -> Option<(u64, u64)> {
    let mut table = root;
    for level in (1..=4u32).rev() {
        let e = m.entry(table, (va >> (12 + 9 * (level - 1)) & 511) as usize)?;
        if e & P == 0 {
            return None;
        }
        let size = 1u64 << (12 + 9 * (level - 1));
        if level == 1 || level < 4 && e & PS != 0 {
            let pat = if level == 1 { e & PS != 0 } else { e & PAT_L != 0 };
            let at = e & ADDR & !(size - 1) & !PAT_L;
            return Some((at + (va & (size - 1)), e & (RW | G | NX) | pat as u64));
        }
        table = e & ADDR;
    }
    None
}

pub fn direct(va: u64) -> bool {
    (DIRECT..DIRECT + (256 << 30)).contains(&va)
}
