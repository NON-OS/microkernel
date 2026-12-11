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

//! `MmioManager` lookups: `find_region` by address, `validate_access`, which
//! admits an access only wholly inside a mapped region and aligned to its
//! width, and the `regions` iterator.

use super::super::super::error::{MmioError, MmioResult};
use super::super::super::types::{fit, Fit, MmioRegion};
use super::types::MmioManager;
use crate::memory::addr::VirtAddr;

impl MmioManager {
    pub fn find_region(&self, va: VirtAddr) -> Option<&MmioRegion> {
        self.regions.values().find(|r| r.contains(va))
    }

    /// The address of an access of `access_size` bytes at `va + offset`,
    /// once it is known to lie wholly in the mapped region holding `va` and
    /// to be aligned to its width.
    pub fn validate_access(
        &self,
        va: VirtAddr,
        offset: usize,
        access_size: usize,
    ) -> MmioResult<u64> {
        let region = self.find_region(va).ok_or(MmioError::InvalidBaseAddress)?;
        let at = va.as_u64().checked_add(offset as u64).ok_or(MmioError::Overflow)?;
        match fit(region.va.as_u64(), region.size as u64, at, access_size as u64) {
            Fit::Inside => Ok(at),
            Fit::Outside => Err(MmioError::AccessOutOfBounds),
            Fit::Misaligned => Err(MmioError::Misaligned),
        }
    }

    pub fn regions(&self) -> impl Iterator<Item = &MmioRegion> {
        self.regions.values()
    }
}
