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

//! The answer of `MkConsentBand`: 0 when nothing changed or the call was
//! refused, else the kind in the high half (1 show, 2 clear) and the top
//! row of the strip in the low half.

/// The tallest strip the kernel paints: 76 rows at twice the font size.
pub const ROWS_MAX: u32 = 152;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nothing new; also every refusal, so a driver the kernel does not
    /// hand the strip to shows nothing.
    Unchanged,
    /// The buffer holds the strip for rows `top` to the bottom.
    Show { top: u32 },
    /// The ask ended: rows `top` down show the picture again.
    Clear { top: u32 },
}

/// What answer `r` asks on a screen `height` rows tall. A top row outside
/// the screen, or a strip taller than `ROWS_MAX`, is read as no answer.
pub fn answer(r: i64, height: u32) -> Answer {
    let Ok(top) = u32::try_from(r & 0xffff_ffff) else { return Answer::Unchanged };
    if r <= 0 || top >= height || height - top > ROWS_MAX {
        return Answer::Unchanged;
    }
    match r >> 32 {
        1 => Answer::Show { top },
        2 => Answer::Clear { top },
        _ => Answer::Unchanged,
    }
}
