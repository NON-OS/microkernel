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

//! `map_range`: maps a page-aligned IOVA range to physical memory in a
//! domain while VT-d is enforcing, checking every page is unmapped before
//! writing any leaf.

use super::domain_root::domain_root;
use super::leaves::leaves;
use super::validate_range::validate_range;
use crate::arch::x86_64::iommu::globals::state::STATE;
use crate::arch::x86_64::iommu::globals::{is_enforcing, page_levels};
use crate::arch::x86_64::iommu::tables::sl_pte::is_present;
use crate::arch::x86_64::iommu::tables::view::Frame;
use crate::arch::x86_64::iommu::tables::walk::walk_create;
use crate::arch::x86_64::iommu::types::{DomainId, IommuPageFlags, VtdError, PAGE_SIZE_4K};

pub fn map_range(
    domain: DomainId,
    iova: u64,
    phys: u64,
    size: usize,
    flags: IommuPageFlags,
) -> Result<(), VtdError> {
    // Not `is_present`: tables no unit walks would report a false isolation.
    if !is_enforcing() {
        return Err(VtdError::NotEnforcing);
    }
    let pages = validate_range(iova, size)?;
    if phys & (PAGE_SIZE_4K as u64 - 1) != 0 {
        return Err(VtdError::AddressMisaligned);
    }
    if !flags.read && !flags.write {
        return Err(VtdError::NoPermissionsRequested);
    }
    let levels = page_levels().ok_or(VtdError::DepthUnknown)?;
    let state = STATE.lock();
    let root = domain_root(&state, domain)?;
    let top = 1u64 << (12 + 9 * levels as u32);
    iova.checked_add(size as u64).filter(|&end| end <= top).ok_or(VtdError::RangeOutOfBounds)?;
    // Checked whole first, so a rejected request leaves no partial mapping.
    for page in 0..pages {
        let slot = walk_create(root, iova + (page * PAGE_SIZE_4K) as u64, levels)?;
        if is_present(Frame::at(slot.table_phys)?.read(slot.index)?) {
            return Err(VtdError::RangeAlreadyMapped);
        }
    }
    // From the first leaf on, a failure is taken back first (leaves.rs).
    leaves((root, levels), domain, iova, phys, pages, flags)
}
