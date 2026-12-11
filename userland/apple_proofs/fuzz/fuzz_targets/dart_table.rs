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

//! One DART address space under any sequence of maps, unmaps and
//! translations, against a plain map of what should be mapped: the tables
//! always say exactly what the map says, a refused mapping changes nothing,
//! running out of tables never loses an earlier mapping, and taking the
//! space apart frees every table it made, each once.

#![no_main]

use std::collections::HashMap;

use apple_proofs::dart::geometry::{from_params, ENTRIES, PAGE};
use apple_proofs::dart::pte::Access;
use apple_proofs::dart::table::{Space, Tables};
use libfuzzer_sys::fuzz_target;

struct Model {
    tables: HashMap<u64, Vec<u64>>,
    left: usize,
}

impl Tables for Model {
    fn alloc(&mut self) -> Option<u64> {
        self.left = self.left.checked_sub(1)?;
        let pa = 0x100_0000_0000 + self.tables.len() as u64 * PAGE;
        self.tables.insert(pa, vec![0; ENTRIES]);
        Some(pa)
    }

    fn read(&self, table: u64, index: usize) -> u64 {
        self.tables[&table][index]
    }

    fn write(&mut self, table: u64, index: usize, entry: u64) {
        self.tables.get_mut(&table).unwrap()[index] = entry;
    }

    fn free(&mut self, table: u64) {
        assert!(!self.tables[&table].is_empty(), "a table freed twice");
        self.tables.insert(table, Vec::new());
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&head, ops)) = data.split_first() else { return };
    let ias = if head & 1 == 0 { 36 } else { 42 };
    let g = from_params((42 << 24) | (ias << 16), 16).unwrap();
    let mut m = Model { tables: HashMap::new(), left: 1 + usize::from(head >> 1) % 24 };
    let Some(s) = Space::new(g, &mut m) else { return };
    let mut want: HashMap<u64, (u64, Access)> = HashMap::new();
    for op in ops.chunks_exact(9) {
        // Device addresses in a small set of pages, near zero and near the top.
        let slot = u64::from(op[1] & 0x3f);
        let iova = if op[1] & 0x40 == 0 { slot * PAGE } else { g.iova_end() - (slot + 1) * PAGE };
        let iova = iova + if op[1] & 0x80 != 0 { u64::from(op[2]) } else { 0 };
        let pa = u64::from_le_bytes(op[1..9].try_into().unwrap()) & 0x3ff_ffff_c000;
        let a = Access { read: op[0] & 2 != 0, write: op[0] & 4 != 0, cached: op[0] & 8 != 0 };
        match op[0] % 3 {
            0 => {
                if s.map(&mut m, iova, pa, a).is_ok() {
                    assert!(want.insert(iova, (pa, a)).is_none(), "mapped twice");
                }
            }
            1 => {
                let stale = s.unmap(&mut m, iova);
                assert_eq!(stale.as_ref().map(|t| t.iova), want.remove(&iova).map(|_| iova));
            }
            _ => {
                let page = iova & !(PAGE - 1);
                let got = s.translate(&mut m, iova);
                assert_eq!(got, want.get(&page).map(|&(p, a)| (p | (iova % PAGE), a)));
            }
        }
    }
    for (&iova, &(pa, a)) in &want {
        assert_eq!(s.translate(&mut m, iova), Some((pa, a)));
    }
    s.free_tables(&mut m);
    assert!(m.tables.values().all(Vec::is_empty), "a table no walk reaches, never freed");
});
