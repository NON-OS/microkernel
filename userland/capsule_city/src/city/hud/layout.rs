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
//! Where the panels at the top centre go. The replay banner sits at the top
//! while a recording is replayed; the street and spectate captions start
//! below it then, so neither covers the other at any frame size.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::spacing::SPACE;

use super::style::{margin, pad, px, small};

/// The replay banner height, and the captions' widths, logical.
const BANNER_H: u32 = 30;
const STREET_W: u32 = 400;
const SPECTATE_W: u32 = 340;

/// The height of the replay banner at the scale of the display.
pub fn banner_h() -> u32 {
    px(BANNER_H)
}

/// A rectangle: x, y, width, height.
pub type Rect = (u32, u32, u32, u32);

/// Where a panel at the top centre starts.
pub fn top_centre(replaying: bool) -> u32 {
    if replaying {
        margin() + banner_h() + px(SPACE[2] as u32)
    } else {
        margin()
    }
}

pub fn banner_text(name: &str) -> alloc::string::String {
    let short = name.get(..8).unwrap_or(name);
    alloc::format!("Replaying log {short}   Esc returns to the live city")
}

pub fn banner(fb: &PaintBuffer, name: &str) -> Rect {
    let w = fb.measure_ttf(&banner_text(name), small()).max(0) as u32 + pad() * 2;
    ((fb.width.saturating_sub(w)) / 2, margin(), w, banner_h())
}

/// The street caption, taller when it shows what the hand of the owner can do.
pub fn street(width: u32, replaying: bool, hand: bool) -> Rect {
    let (w, h) = (px(STREET_W), px(if hand { 88 } else { 64 }));
    ((width.saturating_sub(w)) / 2, top_centre(replaying), w, h)
}

pub fn spectate(width: u32, replaying: bool) -> Rect {
    let w = px(SPECTATE_W);
    ((width.saturating_sub(w)) / 2, top_centre(replaying), w, px(64))
}
