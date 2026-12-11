// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Where program header `index` sits in the image. Pure, so boot_proofs
//! checks it by path.
//!
//! The walk added e_phoff, a u64 from the file, to `index * size` in plain
//! arithmetic, and the package of the loader builds without overflow checks:
//! e_phoff = 2^64 - 56 put the first header 56 bytes before the image and
//! passed the bound test (NKA-2026-156). Every step here is checked.

use core::ops::Range;

/// The bytes of header `index` of `size` bytes each, starting at `phoff`,
/// in an image of `len` bytes; None when any step overflows or the header
/// does not lie wholly inside the image.
pub fn ph_slot(phoff: u64, index: usize, size: usize, len: usize) -> Option<Range<usize>> {
    let start = usize::try_from(phoff).ok()?.checked_add(index.checked_mul(size)?)?;
    let end = start.checked_add(size)?;
    if end > len {
        return None;
    }
    Some(start..end)
}
