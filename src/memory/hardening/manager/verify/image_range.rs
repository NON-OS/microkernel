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

//! The one comparison read_image_bytes stands on, apart from the image
//! addresses so a host test can run it.

/// Whether `[start, start + n)` lies in `[lo, hi)`. A range whose end
/// overflows lies nowhere.
pub(crate) const fn inside(start: usize, n: usize, lo: usize, hi: usize) -> bool {
    match start.checked_add(n) {
        Some(end) => start >= lo && end <= hi,
        None => false,
    }
}

/// The end of the image read-only part: the highest end among the
/// sections that are not writable, given as (writable, end). Writable
/// sections (data, bss) never count, so a read past rodata into them is
/// refused; with no read-only section the part is empty (0).
pub(crate) fn read_only_end(sections: impl Iterator<Item = (bool, u64)>) -> usize {
    let mut hi: u64 = 0;
    for (rw, end) in sections {
        if !rw && end > hi {
            hi = end;
        }
    }
    hi as usize
}
