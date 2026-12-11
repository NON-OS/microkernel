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

//! `window`: the directmap pointer to bytes at an offset in one frame,
//! refused when the frame is unaligned or outside the directmap or the
//! bytes would leave the frame.

use super::error::StoreError;
use super::pieces::PAGE;
use crate::memory::addr::PhysAddr;
use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};

/// The directmap address of `len` bytes at `offset` in `frame`. Refused
/// when the bytes would leave the frame, or the frame is not a page-aligned
/// frame inside the directmap: the returned pointer then reaches `len`
/// bytes of that one frame and nothing else.
pub(super) fn window(frame: PhysAddr, offset: usize, len: usize) -> Result<*mut u8, StoreError> {
    let base = frame.as_u64();
    if !base.is_multiple_of(PAGE) {
        return Err(StoreError::BadFrame);
    }
    match base.checked_add(PAGE) {
        Some(end) if end <= DIRECTMAP_SIZE => {}
        _ => return Err(StoreError::BadFrame),
    }
    match offset.checked_add(len) {
        Some(end) if end as u64 <= PAGE => {}
        _ => return Err(StoreError::CrossesPage),
    }
    Ok((DIRECTMAP_BASE + base + offset as u64) as *mut u8)
}
