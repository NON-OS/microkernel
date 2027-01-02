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

//! Which blocks of the identity map are cut finer for the Apple range bounds
//! (split.rs). Pure, so the host tests hold it (userland/apple_stage1_proofs).

use crate::mmu::{ENTRIES, GIB, SLOTS};

pub const BLOCK: u64 = 2 << 20;
/// The end of the map.
const REACH: u64 = (SLOTS * ENTRIES) as u64 * GIB;
/// Level 3 tables: enough for the bounds the M5 shows in three blocks.
pub const FINE: usize = 6;

/// The gigabyte made 2 MiB blocks, and the blocks of it made pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub gib: u64,
    pub blocks: [u64; FINE],
    pub count: usize,
    /// Bounds still inside a block of the map, which the core may not take.
    pub left: usize,
}

/// The plan for the bounds `cuts`, zeros and those past the map skipped: the
/// gigabyte of the first, and each 2 MiB block a bound of that gigabyte falls
/// inside, while there are tables. None when there is no bound. They come in
/// pairs, and the second of a pair is the last page of its range: as the first
/// page of a block it ends the range inside it.
pub fn plan(cuts: &[u64]) -> Option<Plan> {
    let mapped = || cuts.iter().copied().enumerate().filter(|(_, c)| (1..REACH).contains(c));
    let gib = mapped().next()?.1 & !(GIB - 1);
    let mut p = Plan { gib, blocks: [0; FINE], count: 0, left: 0 };
    for (i, cut) in mapped() {
        let (block, last) = (cut & !(BLOCK - 1), i % 2 == 1);
        if cut & !(GIB - 1) != gib {
            p.left += usize::from(last || cut % GIB != 0);
        } else if cut == block && !last || p.blocks[..p.count].contains(&block) {
            continue;
        } else if p.count == FINE {
            p.left += 1;
        } else {
            p.blocks[p.count] = block;
            p.count += 1;
        }
    }
    Some(p)
}
