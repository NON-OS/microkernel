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

//! Every sequence of four operations over a six-page range with three
//! table slots and two owners: allocations of one to three pages at one,
//! two and four page alignment, and frees of ids 0 to 4 by either owner,
//! with the card clear working or faulting. After each step the real
//! allocator agrees with the reference, and every unheld page reads zero.

mod vram_model;

use nonos_amdgpu::vram::PAGE;
use vram_model::step::{Op, World};

const DEPTH: usize = 4;

fn ops() -> Vec<Op> {
    let mut ops = Vec::new();
    for owner in 0..2 {
        for pages in 1..=3 {
            for align in [1, 2, 4] {
                ops.push(Op::Alloc { owner, size: pages * PAGE, align: align * PAGE });
            }
        }
        for id in 0..=4 {
            for fail in [false, true] {
                ops.push(Op::Free { owner, id, fail });
            }
        }
    }
    ops
}

fn walk(world: &World<3>, ops: &[Op], depth: usize, count: &mut u64) {
    if depth == DEPTH {
        return;
    }
    for &op in ops {
        let mut next = world.clone();
        next.apply(op);
        *count += 1;
        walk(&next, ops, depth + 1, count);
    }
}

#[test]
fn every_four_step_sequence_keeps_the_rules() {
    // A base three pages in, so two and four page alignment are of the
    // absolute offset, not of the distance from the base.
    let start = World::<3>::new(3 * PAGE, 6);
    let ops = ops();
    let mut count = 0;
    walk(&start, &ops, 0, &mut count);
    let n = ops.len() as u64;
    assert_eq!(count, n + n * n + n * n * n + n * n * n * n);
}
