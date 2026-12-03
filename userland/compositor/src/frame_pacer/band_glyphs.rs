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
//! A band mark drawn: its glyph (band_glyph_art.rs, and the raw network
//! mark here) in the mark's colour from the palette here, on or dim, inside
//! the damaged rectangle only.

use super::band_meet::meet;
use crate::state::damage::Rect;
use crate::sw_blitter::{fill_rect, Surface};

pub use super::band_glyph_art::{Glyph, CAMERA, LOCK, MICROPHONE, SCREEN, SIDE};

/// Whether the glyph's pixel (x, y) is set.
pub fn set(g: &Glyph, x: u32, y: u32) -> bool {
    x < SIDE && y < SIDE && g[y as usize] >> (SIDE - 1 - x) & 1 == 1
}

/// Draw `g` at (x, y) in `argb`, inside `clip`.
pub fn draw_glyph(dst: Surface, g: &Glyph, (x, y): (u32, u32), argb: u32, clip: Rect) {
    for gy in 0..SIDE {
        for gx in (0..SIDE).filter(|gx| set(g, *gx, gy)) {
            let px = Rect { x: x + gx, y: y + gy, width: 1, height: 1 };
            if let Some(r) = meet(px, clip) {
                fill_rect(dst, r, argb);
            }
        }
    }
}

/// The shell's palette tokens (capsule_desktop_shell render/palette.rs), so
/// the band and the bar it sits in are one colour set.
pub const CAMERA_ON: u32 = 0xFF35_D6A0; // POSITIVE
pub const MICROPHONE_ON: u32 = 0xFFE8_B75C; // WARN
pub const RAW_NET_ON: u32 = 0xFFE4_574F; // NEGATIVE
pub const MARK_OFF: u32 = 0xFF4C_5D68; // TEXT_MUTED
pub const SCREEN_ON: u32 = 0xFF22_C3F0; // ACCENT
pub const TRUSTED_ON: u32 = 0xFFE6_F1F6; // TEXT

/// Raw network access: two arrows, out over in.
pub const RAW_NET: Glyph = [
    0b0000000100,
    0b0000000110,
    0b1111111111,
    0b0000000110,
    0b0000000100,
    0b0010000000,
    0b0110000000,
    0b1111111111,
    0b0110000000,
    0b0010000000,
];
