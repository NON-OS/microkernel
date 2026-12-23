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

// Every layout size the restyle uses, in logical pixels: `metrics()` reads
// each once at the display scale. Nothing here is sized below ttf::MIN_UI_PX
// (14), which clamps both draw and measure. The opening size of the window
// and place stay logical, as the manifest declares them.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::band;

pub const WIN_W: u32 = 1280;
pub const WIN_H: u32 = 720;
pub const WIN_X: u32 = 96;
pub const WIN_Y: u32 = 52;

const RAIL_W: u32 = 224;
const NAV_TOP: u32 = 34;
const NAV_H: u32 = 52;
const NAV_X: u32 = 40;

const FOOT_H: u32 = 58;
const FOOT_PAD: u32 = 40;
const FOOT_GAP: u32 = 28;
const KEY_GAP: u32 = 8;
const NAME_UP: u32 = 70;
const NAME_STEP: u32 = 26;

// One arrow key; a wheel notch is three (scroll_wheel.rs). Scroll is in
// pixels, so a step is a size, not a row count: see state.rs.
const SCROLL_STEP: u32 = 40;

const NAV_PX: f32 = 25.0;
const BODY_PX: f32 = 18.0;

/// The window the sizes are drawn for. In a larger one they grow with it.
const BASE_W: f32 = 1360.0;
const BASE_H: f32 = 800.0;

/// How much larger a `w` by `h` window sets its type and its rail, so a big
/// window reads from further away and does not fill with empty ground.
pub fn zoom(w: u32, h: u32) -> f32 {
    let base = scale().font(1.0);
    let fit = (w as f32 / (BASE_W * base)).min(h as f32 / (BASE_H * base));
    fit.max(1.0)
}

/// The rail and the foot of the window, which grow with it.
pub struct Frame {
    pub rail_w: u32,
    pub nav_top: u32,
    pub nav_h: u32,
    pub nav_x: u32,
    pub nav_px: f32,
    pub foot_h: u32,
    pub foot_pad: u32,
    pub foot_gap: u32,
    pub key_gap: u32,
    pub foot_px: f32,
    /// The system and its version, above the foot: the first, and the step.
    pub name_up: u32,
    pub name_step: u32,
}

pub fn frame(w: u32, h: u32) -> Frame {
    let z = scale().font(1.0) * zoom(w, h);
    let px = |v: u32| (v as f32 * z + 0.5) as u32;
    let fit = |v: u32, size: f32, air: u32| band(px(v), size, 1, px(air));
    let (nav_px, foot_px) = (NAV_PX * z, BODY_PX * z);
    Frame {
        rail_w: px(RAIL_W),
        nav_top: px(NAV_TOP),
        nav_h: fit(NAV_H, nav_px, 8),
        nav_x: px(NAV_X),
        nav_px,
        foot_h: fit(FOOT_H, foot_px, 4),
        foot_pad: px(FOOT_PAD),
        foot_gap: px(FOOT_GAP),
        key_gap: px(KEY_GAP),
        foot_px,
        name_up: px(NAME_UP),
        name_step: fit(NAME_STEP, foot_px, 2),
    }
}

/// How far one arrow key scrolls a page, in drawing pixels.
pub fn scroll_step() -> u32 {
    scale().px(SCROLL_STEP)
}
