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
//! as opaque colours, and the fade a line arrives with.

/// White at `pct` percent over black.
const fn white(pct: u32) -> u32 {
    let v = pct * 255 / 100;
    0xFF00_0000 | v << 16 | v << 8 | v
}

/// The VERIFIED line.
pub const WHITE: u32 = white(100);
/// Values: hashes, counts, the remedy.
pub const VALUE: u32 = white(92);
/// Labels and times.
pub const LABEL: u32 = white(55);
/// The telemetry row and the hint.
pub const FAINT: u32 = white(35);
/// Registration marks.
pub const REGISTER: u32 = white(25);
/// The zero before its fill reaches it.
pub const GHOST: u32 = white(12);
/// The column hairlines.
pub const HAIRLINE: u32 = white(6);

/// `c` faded toward the black field to `k` / 1024 of its light.
pub fn fade(c: u32, k: u32) -> u32 {
    let k = k.min(1024);
    let ch = |s: u32| ((c >> s & 0xFF) * k / 1024) << s;
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}
