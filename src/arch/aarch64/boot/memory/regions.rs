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

//! A memory region page-aligned bounds, aligned inward at both ends.

use super::PAGE_SIZE;
use crate::arch::aarch64::boot::info::MemoryRegion;

/// Page-aligned `[start, end)` for a region, or `None` if nothing is left of
/// it once both ends are aligned inward.
pub(super) fn bounds(region: &MemoryRegion) -> Option<(u64, u64)> {
    let start = region.base.checked_add(PAGE_SIZE - 1)? & !(PAGE_SIZE - 1);
    let end = region.base.checked_add(region.size)? & !(PAGE_SIZE - 1);
    (end > start).then_some((start, end))
}
