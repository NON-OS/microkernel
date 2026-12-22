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

//! The fixed part of the SLIT: the header and the number of localities,
//! with the distances that mean local and unreachable.

use crate::arch::x86_64::acpi::tables::sdt::SdtHeader;
use core::mem;

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct Slit {
    pub header: SdtHeader,
    pub locality_count: u64,
}

impl Slit {
    pub const LOCAL_DISTANCE: u8 = 10;
    pub const UNREACHABLE: u8 = 255;

    /// The distance from locality `from` to `to`, read from the matrix that
    /// follows the header; none past the matrix or the length of the table.
    ///
    /// # Safety
    /// `self` is the SLIT in mapped firmware memory, `header.length` bytes
    /// of it mapped, not a copy.
    pub unsafe fn distance(&self, from: usize, to: usize) -> Option<u8> {
        let count = self.locality_count as usize;
        if from >= count || to >= count {
            return None;
        }
        let at = from.checked_mul(count)?.checked_add(to)?;
        let end = mem::size_of::<Self>().checked_add(at)?;
        if end >= self.header.length as usize {
            return None;
        }
        // SAFETY: the byte at `end` lies inside the table `header.length`
        // bytes (checked), mapped behind `self` per the contract of this fn.
        unsafe {
            let matrix = (self as *const Self as *const u8).add(mem::size_of::<Self>());
            Some(*matrix.add(from * count + to))
        }
    }

    /// # Safety
    /// As distance.
    pub unsafe fn is_valid(&self) -> bool {
        let count = self.locality_count as usize;
        if count == 0 {
            return false;
        }
        for i in 0..count {
            // SAFETY: the contract of this fn, passed on.
            if unsafe { self.distance(i, i) } != Some(Self::LOCAL_DISTANCE) {
                return false;
            }
        }
        true
    }
}
