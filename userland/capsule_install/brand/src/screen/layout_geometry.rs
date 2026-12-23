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

//! Place the logo, rail, title, content and keys on the canvas.

use super::rules::{scaled, BODY_LEAST, EM, HINT_LEAST, NARROW, NOTCH, WINDOW_NOTCH};
use super::Layout;

/// Every length scales with the largest 16:9 box the canvas holds; what a
/// taller canvas has to spare goes above the title and under the content. A
/// narrow one, 1024x768, takes the lengths of `NARROW` and gives up space at
/// the right for them: with shorter ones the smallest type does not fit.
pub fn layout(width: u32, height: u32) -> Layout {
    let notch = height.min((width.saturating_mul(9) / 16).max(NARROW));
    let d = |v: u32| scaled(v, notch);
    let em = |px: f32, least: f32| (px * notch as f32 / NOTCH as f32).max(least) * EM;
    let drop = height.saturating_sub(notch) / 3;
    let title_y = d(140) + drop;
    let body_y = d(292) + drop;
    let keys_y = height.saturating_sub(d(88));
    Layout {
        width,
        height,
        notch,
        edge: d(112),
        logo_y: d(64),
        logo_h: d(44),
        rail_y: title_y + d(24),
        rail_step: d(58),
        col_x: d(420),
        col_w: d(820),
        title_y,
        sub_y: d(232) + drop,
        body_y,
        body_end: keys_y.saturating_sub(d(28)),
        reach: d(28),
        row_h: d(56),
        tight_h: d(46),
        pad: d(14),
        line_h: d(34),
        hint_h: d(28),
        gap: d(24),
        hair: d(1).max(1),
        keys_y,
        rail_px: em(26.0, BODY_LEAST),
        title_px: em(68.0, 0.0),
        body_px: em(24.0, BODY_LEAST),
        hint_px: em(20.0, HINT_LEAST),
    }
}

/// The same screens in a window of the desktop: no logo, no rail and no
/// picture, so the column takes the width, under a title a step smaller.
pub fn window_layout(width: u32, height: u32) -> Layout {
    let edge = 36;
    let keys_y = height.saturating_sub(40);
    Layout {
        width,
        height,
        notch: WINDOW_NOTCH,
        edge,
        logo_y: 0,
        logo_h: 0,
        rail_y: 0,
        rail_step: 0,
        col_x: edge,
        col_w: width.saturating_sub(2 * edge),
        title_y: 20,
        sub_y: 62,
        body_y: 98,
        body_end: keys_y.saturating_sub(12),
        reach: 16,
        row_h: 37,
        tight_h: 31,
        pad: 7,
        line_h: 23,
        hint_h: 19,
        gap: 14,
        hair: 1,
        keys_y,
        rail_px: BODY_LEAST * EM,
        title_px: 30.0 * EM,
        body_px: BODY_LEAST * EM,
        hint_px: HINT_LEAST * EM,
    }
}
