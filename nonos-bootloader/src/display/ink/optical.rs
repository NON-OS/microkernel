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

//! The scale of the ledger type: the screen height against 1080 lines, half
//! as large again for a large look, and the optical step whose faces were
//! cut nearest that scale.

use crate::display::gop::get_dimensions;

/// The optical steps in 1/1000 of the 1080 line size.
const STEPS: [u32; 7] = [710, 830, 1000, 1170, 1330, 1600, 2000];

/// The scale of the screen against 1080 lines, in 1/1000; half as large
/// again when the look asks for large text.
pub fn scale() -> u32 {
    let s = get_dimensions().1 * 1000 / 1080;
    if crate::display::look::large() {
        s * 3 / 2
    } else {
        s
    }
}

/// A length given at 1080 lines, at the size of this screen.
pub fn at(px: u32) -> u32 {
    (px * scale() + 500) / 1000
}

pub(super) fn step() -> usize {
    let s = scale();
    (0..STEPS.len()).min_by_key(|&i| STEPS[i].abs_diff(s)).unwrap_or(2)
}
