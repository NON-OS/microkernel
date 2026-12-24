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

//! The display scale every logical size is taken through.

use core::sync::atomic::{AtomicU32, Ordering};

/// Drawing pixels per logical pixel, in quarters: 4 is one to one.
static QUARTERS: AtomicU32 = AtomicU32::new(4);

/// Latch the display scale, in quarters of a pixel. Every size below is a
/// logical size taken through `px` or `scaled`, so the desktop's type and its
/// bars, icons and menus grow together, by the same rule first-boot setup and
/// the installer use. Set once from the surface geometry before the first
/// frame. The toolkit's scale is latched with it, so the shared widgets drawn
/// on the shell's layers size by the same rule.
pub fn set_scale(quarters: u32) {
    QUARTERS.store(quarters.max(4), Ordering::Relaxed);
    nonos_toolkit::design::scale::set_scale(quarters);
}

/// `v` logical pixels on the canvas, to the nearest pixel.
pub fn px(v: u32) -> u32 {
    v.saturating_mul(QUARTERS.load(Ordering::Relaxed)).saturating_add(2) / 4
}

/// Whole drawing pixels per logical pixel, for the glyphs drawn in whole
/// pixels (the status icons, the menu marks): 1 up to a scale of 1.5, 2 from
/// 2. A glyph's metrics use this too, so the room kept for it is the room it
/// takes.
pub fn scale() -> u32 {
    (QUARTERS.load(Ordering::Relaxed) / 4).max(1)
}

/// Whole drawing pixels per logical pixel for the status icons, which sit in a
/// line of type: the display scale grown by the chosen text size, held to
/// whole pixels by the rule of `scale`, so at the larger sizes the icons
/// grow with the words beside them. The room kept for an icon is taken
/// through this too.
pub fn glyph_scale() -> u32 {
    use nonos_toolkit::font::ttf::text_scale::{scale as text, ONE};
    let quarters = u64::from(QUARTERS.load(Ordering::Relaxed)) * u64::from(text()) / u64::from(ONE);
    u32::try_from(quarters / 4).unwrap_or(u32::MAX).max(1)
}

/// Convert a logical point size to device pixels. Draw and measure both route
/// through here, so they cannot disagree about how large a glyph is.
pub fn scaled(px: f32) -> f32 {
    px * QUARTERS.load(Ordering::Relaxed) as f32 / 4.0
}

/// `px` as the bold face is drawn and measured: scaled, held to the readable
/// floor and grown by the chosen text size, as the regular face's draw and
/// measure do inside the toolkit (ttf::readable_px_for). The bold face takes a
/// caller's size as it is, so without this the focused app's title and the
/// wordmark stayed the usual size while every other title grew.
pub fn bold_px(px: f32) -> f32 {
    nonos_toolkit::font::ttf::readable_px_for(scaled(px), false)
}
