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

//! The PPTT parser: a table it reads passed the header check, its nodes and
//! caches are in table order, every parent and next level names one the
//! table holds, no chain of either comes back round, and every cache field
//! and node identity is the one at its offset.

use crate::arch::aarch64::acpi::pptt::{pptt as parse, Pptt};

/// Parse `t` as a PPTT and hold what comes back to the table.
pub fn pptt(t: &[u8]) -> Option<Pptt> {
    let p = parse(t).ok()?;
    let len = super::header(b"PPTT", t).len() as u32;
    let nodes: alloc::vec::Vec<u32> = p.nodes.iter().map(|n| n.offset).collect();
    let caches: alloc::vec::Vec<u32> = p.caches.iter().map(|c| c.offset).collect();
    for offsets in [&nodes, &caches] {
        assert!(offsets.windows(2).all(|w| w[0] < w[1]), "structures out of table order");
        assert!(offsets.iter().all(|o| (36..len).contains(o)), "a structure outside the table");
    }
    for n in &p.nodes {
        let (mut at, mut steps) = (n.parent, 0);
        while let Some(o) = at {
            let i = nodes.binary_search(&o).expect("a parent that is no node");
            steps += 1;
            assert!(steps <= nodes.len(), "a chain of parents that loops");
            at = p.nodes[i].parent;
        }
    }
    let raw = &t[..len as usize];
    let u32_at = |at: usize| u32::from_le_bytes(raw[at..at + 4].try_into().unwrap());
    for c in &p.caches {
        let o = c.offset as usize;
        let got = (c.size, c.sets, c.ways, c.line);
        let line = u16::from_le_bytes([raw[o + 22], raw[o + 23]]);
        assert_eq!(
            got,
            (u32_at(o + 12), u32_at(o + 16), raw[o + 20], line),
            "a cache read from elsewhere"
        );
    }
    for n in &p.nodes {
        let o = n.offset as usize;
        let id = (u32_at(o + 4) & 2 != 0).then(|| u32_at(o + 12));
        assert_eq!((n.flags, n.acpi_id), (u32_at(o + 4), id), "a node read from elsewhere");
    }
    for c in &p.caches {
        let (mut at, mut steps) = (c.next_level, 0);
        while let Some(o) = at {
            let i = caches.binary_search(&o).expect("a next level that is no cache");
            steps += 1;
            assert!(steps <= caches.len(), "a chain of cache levels that loops");
            at = p.caches[i].next_level;
        }
    }
    Some(p)
}
