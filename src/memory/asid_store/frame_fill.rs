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

//! `fill_frame`: zeroes a frame not yet handed out and copies bytes into it
//! at an offset, refusing a copy that runs past the frame.

use super::error::StoreError;
use super::pieces::PAGE;
use super::window::window;
use crate::memory::addr::PhysAddr;

/// Zero the frame at `frame` and copy `src` into it at `offset`. Refused,
/// with nothing written, when `src` would run past the end of the frame.
/// For a frame the caller owns and has not handed to anyone yet.
pub fn fill_frame(frame: PhysAddr, offset: usize, src: &[u8]) -> Result<(), StoreError> {
    let whole = window(frame, 0, PAGE as usize)?;
    let dst = window(frame, offset, src.len())?;
    /*
     * SAFETY: both pointers come from `window`, which bounded them to the
     * one frame at `frame`; `src` is a kernel slice, not that frame.
     */
    unsafe {
        core::ptr::write_bytes(whole, 0, PAGE as usize);
        core::ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len());
    }
    Ok(())
}
