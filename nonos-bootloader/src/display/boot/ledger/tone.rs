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

//! The tones of the ledger: white at a few opacities over the black field,
//! as opaque colours, the high contrast set when the look asks for it, and
//! the fade a line arrives with.

use crate::display::look::contrast;
use nonos_brand_spec::grid::frame::{white, HAIRLINE_PERCENT, MARK_PERCENT, TELEMETRY_PERCENT};
use nonos_brand_spec::palette::{high_contrast as hc, BAD};

/// The VERIFIED line.
pub fn whole() -> u32 {
    white(100)
}

/// Values: hashes, counts, the remedy.
pub fn value() -> u32 {
    if contrast() {
        hc::TEXT
    } else {
        white(92)
    }
}

/// Labels and times.
pub fn label() -> u32 {
    if contrast() {
        hc::TEXT_2
    } else {
        white(55)
    }
}

/// The telemetry row and the hint.
pub fn faint() -> u32 {
    if contrast() {
        hc::TEXT_3
    } else {
        white(TELEMETRY_PERCENT)
    }
}

/// Registration marks.
pub fn register() -> u32 {
    white(MARK_PERCENT)
}

/// The zero before its fill reaches it.
pub fn ghost() -> u32 {
    white(if contrast() { 35 } else { 12 })
}

/// The column hairlines.
pub fn hairline() -> u32 {
    white(HAIRLINE_PERCENT)
}

/// A refusal.
pub fn bad() -> u32 {
    if contrast() {
        hc::BAD
    } else {
        BAD
    }
}

/// `c` faded toward the black field to `k` / 1024 of its light.
pub fn fade(c: u32, k: u32) -> u32 {
    let k = k.min(1024);
    let ch = |s: u32| ((c >> s & 0xFF) * k / 1024) << s;
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}
