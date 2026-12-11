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

//! Every pass over the memory, slice by slice, the segment of each lane in turn.

use super::block::Block;
use super::index::{Position, Shape, SLICES};
use super::memory::Memory;
use super::segment::fill_segment;
use super::wipe::wipe;

/// What runs after every segment. A trait, not a closure, so the fill stays
/// inside what the extraction translates; derive.rs adapts those of the caller.
pub(super) trait Between {
    fn between(&mut self);
}

/*
 * Within a slice no lane references the segment another lane is filling,
 * so filling the lanes one after another gives what parallel lanes
 * give.
 */
pub(super) fn fill_all<B: Between>(shape: &Shape, mem: &mut Memory, after: &mut B) {
    let mut scratch: Block = [0u64; 128];
    let mut pass = 0;
    while pass < shape.passes {
        let mut slice = 0;
        while slice < SLICES {
            let mut lane = 0;
            while lane < shape.lanes {
                let at = Position { pass, lane, slice, index: 0 };
                fill_segment(shape, mem, at, &mut scratch);
                after.between();
                lane += 1;
            }
            slice += 1;
        }
        pass += 1;
    }
    wipe(&mut scratch);
}
