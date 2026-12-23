// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The page tables of a loader about to leave UEFI, in the memory of a test.

use std::collections::HashMap;

use crate::paging::constants::*;
use crate::paging::leaving::{Leaving, Stays};

pub const ROOT: u64 = 0x1000;
pub const KERNEL: u64 = 0xFFFF_FFFF_8000_0000;

pub struct Tables(pub HashMap<u64, [u64; 512]>);

impl Tables {
    pub fn read(&self, table: u64, index: usize) -> u64 {
        self.0.get(&table).map_or(0, |t| t[index])
    }

    /// One leaf of `1 << shift` bytes, with the tables above it made.
    pub fn map(&mut self, virt: u64, phys: u64, shift: u32, flags: u64) {
        let mut table = ROOT;
        for level in [39u32, 30, 21, 12] {
            let index = (virt >> level) as usize & 511;
            let next = 0x1000 * (self.0.len() as u64 + 1);
            let entries = self.0.entry(table).or_insert([0; 512]);
            if level == shift {
                let large = if shift == 12 { 0 } else { PTE_PS };
                entries[index] = phys | flags | large | PTE_P;
                return;
            }
            if entries[index] == 0 {
                entries[index] = next | PTE_P | PTE_RW;
                self.0.insert(next, [0; 512]);
            }
            table = self.0[&table][index] & ADDR_MASK_4K;
        }
    }

    /// The identity window, the directmap and one page of kernel text.
    pub fn of_the_loader() -> Self {
        let mut t = Self(HashMap::from([(ROOT, [0; 512])]));
        for g in 0..IDENTITY_LOW_BYTES / HUGE_1G {
            t.map(g * HUGE_1G, g * HUGE_1G, 30, PTE_RW);
        }
        for g in 0..DIRECTMAP_SIZE / HUGE_1G {
            t.map(DIRECTMAP_BASE + g * HUGE_1G, g * HUGE_1G, 30, PTE_RW | PTE_NX);
        }
        t.map(KERNEL, 0x20_0000, 12, 0);
        t.map(KERNEL + 0x1000, 0x20_1000, 12, PTE_RW | PTE_NX);
        t
    }

    pub fn check(&self, l: &Leaving) -> Result<(), Stays> {
        l.check(&|t, i| self.read(t, i), ROOT)
    }
}

pub fn leaving() -> Leaving {
    Leaving {
        five_level: false,
        image: (0x1_4000_0000, 0xF0_0000),
        stack: 0x7E00_0000,
        entry: KERNEL + 0x40,
        kernel_stack: DIRECTMAP_BASE + 0x5000_0000,
        handoff: DIRECTMAP_BASE + 0x4000_0000,
    }
}
