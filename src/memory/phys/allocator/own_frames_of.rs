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

//! The frame arithmetic of own_frames.rs, over a translation it is given,
//! so a host test runs the code the kernel runs.

extern crate alloc;
use alloc::vec::Vec;

const PAGE: u64 = 0x1000;

/// The frames, sorted and once each, of every page of the bitmap
/// `[bitmap, bitmap + bytes)` and of the image `[image.0, image.1)`, as
/// `translate` gives them. None when a bitmap page does not translate; an
/// image page that does not is not backed, and is skipped.
pub(crate) fn frames_in(
    bitmap: u64,
    bytes: u64,
    image: (u64, u64),
    translate: &dyn Fn(u64) -> Option<u64>,
) -> Option<Vec<u64>> {
    let end = bitmap.checked_add(bytes)?;
    let mut out = Vec::new();
    let mut va = bitmap & !(PAGE - 1);
    while va < end {
        out.push(translate(va)? & !(PAGE - 1));
        va += PAGE;
    }
    let mut va = image.0 & !(PAGE - 1);
    while va < image.1 {
        if let Some(pa) = translate(va) {
            out.push(pa & !(PAGE - 1));
        }
        va += PAGE;
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}
