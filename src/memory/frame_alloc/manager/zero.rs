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

//! `zero_frame`: clears the frame of a caller through the directmap, returning
//! false with nothing written for a frame outside it.

use super::super::constants::FRAME_SIZE;
use crate::memory::addr::PhysAddr;
use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};

/// Zero the frame at `addr` through the directmap. False, with nothing
/// written, for a frame outside it: the caller must not use that frame as
/// zeroed.
///
/// # Safety
/// The frame is that of the caller: allocated to it and used by nothing else, so
/// the data of no other owner is cleared.
#[must_use]
pub unsafe fn zero_frame(addr: PhysAddr) -> bool {
    let pa = addr.as_u64();
    if pa.checked_add(FRAME_SIZE).map_or(true, |end| end > DIRECTMAP_SIZE) {
        return false;
    }
    let va = DIRECTMAP_BASE + pa;
    // SAFETY: the checks above put the whole frame inside the directmap,
    // mapped writable, and the frame is the caller (this function
    // contract).
    unsafe {
        core::ptr::write_bytes(va as *mut u8, 0, FRAME_SIZE as usize);
    }
    true
}
