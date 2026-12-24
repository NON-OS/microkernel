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

//! The bytes of physical memory through the directmap, as one slice. The
//! address is a frame the caller owns, never one a program gave.

use super::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};

/// The `len` bytes at physical `start`, or `None` when they do not lie
/// whole inside the directmap.
///
/// # Safety
///
/// For all of `'a` the caller holds the frames of [start, start + len), and
/// nothing else reads or writes them.
pub(crate) unsafe fn bytes_mut<'a>(start: u64, len: u64) -> Option<&'a mut [u8]> {
    if start.checked_add(len).is_none_or(|end| end > DIRECTMAP_SIZE) {
        return None;
    }
    let at = usize::try_from(DIRECTMAP_BASE.checked_add(start)?).ok()?;
    let len = usize::try_from(len).ok()?;
    // SAFETY: the bytes lie inside the directmap, which maps all physical
    // memory writable, and are the caller's alone for `'a`.
    Some(unsafe { core::slice::from_raw_parts_mut(at as *mut u8, len) })
}
