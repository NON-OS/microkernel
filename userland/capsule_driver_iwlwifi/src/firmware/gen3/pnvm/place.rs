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

//! A parsed section laid out in DMA memory, and the peripheral scratch
//! pointed at it. Only the region given is written.

use super::super::plan::PAGE;
use super::super::prph_scratch::layout::{OFF_PNVM_BASE, OFF_PNVM_SIZE};
use super::super::region::{put64, zero, Region};
use super::{Pnvm, DESC_LEN};

/// The bytes a section needs in DMA memory: the descriptor array's page, then
/// each chunk in its own page-aligned block.
pub fn area_len(p: &Pnvm<'_>) -> usize {
    PAGE + p.chunks.iter().map(|c| round_page(c.len())).sum::<usize>()
}

pub(super) fn round_page(n: usize) -> usize {
    (n + PAGE - 1) & !(PAGE - 1)
}

/// Where a laid-out PNVM is: the descriptor array's device address and the
/// chunks' total size, the two values `pnvm_cfg` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub desc: u64,
    pub size: u32,
}

/// Copy `p` into `region` from `off` (page-aligned, `area_len(p)` bytes free):
/// the descriptor array first, each chunk after it in its own page, and the
/// array filled with the chunks' device addresses. `None` if the area does not
/// fit or a write is refused.
pub fn lay_out<R: Region + ?Sized>(region: &R, off: usize, p: &Pnvm<'_>) -> Option<Placed> {
    if !off.is_multiple_of(PAGE) || off.checked_add(area_len(p))? > region.len() {
        return None;
    }
    if !zero(region, off, DESC_LEN) {
        return None;
    }
    let mut at = off + PAGE;
    let mut size: u32 = 0;
    for (i, chunk) in p.chunks.iter().enumerate() {
        if !region.write(at, chunk) || !put64(region, off + i * 8, region.dev() + at as u64) {
            return None;
        }
        size = size.checked_add(u32::try_from(chunk.len()).ok()?)?;
        at += round_page(chunk.len());
    }
    Some(Placed { desc: region.dev() + off as u64, size })
}

/// Point the peripheral scratch at `placed` (`iwl_pcie_set_pnvm_segments`).
pub fn point_scratch<R: Region + ?Sized>(region: &R, scratch_off: usize, placed: Placed) -> bool {
    put64(region, scratch_off + OFF_PNVM_BASE, placed.desc)
        && region.write(scratch_off + OFF_PNVM_SIZE, &placed.size.to_le_bytes())
}
