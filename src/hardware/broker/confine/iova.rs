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

use super::avoid::place_avoiding;
use super::iova_align::{align_up, take_aligned_hole};
use super::iova_holes::take_hole;
use crate::hardware::broker::dma::unit_rule::{grant_unit, FRAME};
use super::table::Capsule;

pub(super) use super::iova_space::IOVA_BASE;

/// Take `length` bytes of the device address space of the capsule: the first hole
/// a freed grant left that fits, else fresh space above the bump pointer.
/// Placement steps over the interrupt window (`iova_space::place`) and every
/// RMRR region and reserved range the capsule holds (`avoid`); holes touch
/// none of them, since no grant does.
pub(super) fn take(c: &mut Capsule, length: u64) -> Option<u64> {
    let unit = grant_unit(crate::memory::iommu::capabilities().page_sizes);
    if unit != FRAME {
        return take_aligned(c, length, unit);
    }
    if let Some(start) = take_hole(&mut c.holes, length) {
        return Some(start);
    }
    let spans = c.reserved_spans();
    let (start, end) = place_avoiding(c.next_iova, length, &spans)?;
    c.next_iova = end;
    Some(start)
}

/// As `take`, with the run starting on a `unit` boundary (dma/unit_rule.rs):
/// an aligned run in a hole, else fresh space, moved past each reserved
/// span and up to the next boundary until both hold. The bytes stepped over
/// below an aligned start are left unused.
fn take_aligned(c: &mut Capsule, length: u64, unit: u64) -> Option<u64> {
    if let Some(start) = take_aligned_hole(&mut c.holes, length, unit) {
        return Some(start);
    }
    let spans = c.reserved_spans();
    let mut at = align_up(c.next_iova, unit)?;
    let mut round = 0;
    while round <= spans.len() + 1 {
        let (start, end) = place_avoiding(at, length, &spans)?;
        if start & (unit - 1) == 0 {
            c.next_iova = end;
            return Some(start);
        }
        at = align_up(start, unit)?;
        round += 1;
    }
    None
}

pub(super) fn give_back(c: &mut Capsule, iova: u64, length: u64) {
    super::iova_holes::give_back(&mut c.next_iova, &mut c.holes, iova, length);
}
