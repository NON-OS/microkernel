// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `zero_frame`: zeroes a frame the allocator holds through the directmap,
//! leaving a frame outside the directmap untouched.

use super::super::constants::{PAGE_SIZE, PAGE_SIZE_U64};
use super::super::types::Frame;
use crate::memory::layout;
use core::ptr;

/// Zero `frame` through the directmap; a frame outside it is left alone.
/// Only the allocator calls this, on a frame it holds: one it just took, one
/// being freed after its checks, or a frame of a run the stage books own
/// (`phys_zero_held`, which refuses a range outside the directmap first).
pub(super) fn zero_frame(frame: Frame) {
    let pa = frame.addr();
    let dm_base = layout::DIRECTMAP_BASE;
    let dm_size = layout::DIRECTMAP_SIZE;
    if pa >= dm_size {
        return;
    }
    let va = dm_base.wrapping_add(pa);
    if va < dm_base {
        return;
    }
    if va.wrapping_add(PAGE_SIZE_U64) > dm_base.wrapping_add(dm_size) {
        return;
    }
    // SAFETY: the checks above put the whole page inside the directmap,
    // which maps all physical memory writable; the frame is the allocator
    // own (just taken, or being freed after its checks, under the lock), or
    // a frame of a run the stage books claimed and own (staged.rs): a unit
    // its one worker owns under the lock of the books, never lent or mapped
    // to a user, so the data of no other owner is in it.
    unsafe {
        ptr::write_bytes(va as *mut u8, 0, PAGE_SIZE);
    }
}
