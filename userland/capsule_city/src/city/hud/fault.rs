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
//! The fault line: what went wrong last, in ember over the time slider,
//! with how many there have been, until it is old.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;

use super::style::*;
use crate::city::fault::Fault;

pub fn paint(fb: &mut PaintBuffer, fault: Fault, count: u32) {
    let text = match count {
        1 => format!("{}: {}.", fault.what(), fault.why()),
        n => format!("{}: {}. ({n} so far)", fault.what(), fault.why()),
    };
    let w = fb.measure_ttf(&text, SMALL).max(0) as u32 + PAD * 2;
    // Just over the time slider, which sits over the keys.
    let y = fb.height.saturating_sub(MARGIN + super::slider::HEIGHT + 22 + 8 + 28);
    glass(fb, MARGIN, y, w, 28);
    fb.text_ttf((MARGIN + PAD) as i32, y as i32 + 7, &text, EMBER, SMALL);
}
