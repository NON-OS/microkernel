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

//! The sizes of the Proofs screens. They follow the window: enlarged, the
//! same lines are set larger, so a big screen reads from further away and
//! does not fill with empty ground.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::{line_height, measure};
use nonos_toolkit::widgets::Rect;

use super::super::metrics::{frame, zoom};

/// The longest line, in logical pixels: past it an eye loses the line.
const LINE_W: f32 = 1180.0;
/// Under this height a window sets its lines closer, so more of them show.
const LOW: f32 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub pad: u32,
    /// Above the title.
    pub top: u32,
    /// The most a line of the page is wide.
    pub line_w: u32,
    pub gap: u32,
    pub row_h: u32,
    /// The band a caption over a group of lines takes.
    pub caption_h: u32,
    /// The square before a line.
    pub mark: u32,
    /// The Ø over the board.
    pub sign_h: u32,
    pub hair: u32,
    pub title: f32,
    pub lead: f32,
    pub label: f32,
    pub value: f32,
    pub lead_h: u32,
    pub value_h: u32,
}

impl Sizes {
    pub fn of(w: u32, h: u32) -> Self {
        let base = scale().font(1.0);
        let z = base * zoom(w, h);
        let low = (h as f32) < LOW * z;
        let (top, row, step) = if low { (18.0, 46.0, 25.0) } else { (32.0, 52.0, 28.0) };
        let px = |v: f32| (v * z + 0.5) as u32;
        // Heights from the top of a letter to its foot, as the painter takes
        // them: an em is four fifths of one.
        let (title, lead) = if low { (48.0 * z, 18.0 * z) } else { (57.0 * z, 20.0 * z) };
        let (label, value) = (26.0 * z, 20.0 * z);
        let line = |size: f32| line_height(size).max(1) as u32;
        Sizes {
            pad: px(40.0),
            top: px(top),
            line_w: px(LINE_W),
            gap: px(16.0),
            row_h: px(row).max(line(label) + px(10.0)),
            caption_h: px(52.0).max(line(value) + px(20.0)),
            mark: px(13.0),
            sign_h: px(if low { 100.0 } else { 124.0 }),
            hair: scale().hair(),
            title,
            lead,
            label,
            value,
            lead_h: px(step).max(line(lead)),
            value_h: px(26.0).max(line(value)),
        }
    }
}

/// Everything right of the rail and above the foot, no wider than a line may
/// be with its margins.
pub fn pane(w: u32, h: u32, s: &Sizes) -> Rect {
    let f = frame(w, h);
    let room = w.saturating_sub(f.rail_w);
    let h = h.saturating_sub(f.foot_h);
    Rect { x: f.rail_w, y: 0, w: room.min(s.line_w + s.pad * 2), h }
}

/// The width of a line of text in the body face.
pub fn wide(s: &str, px: f32) -> u32 {
    measure(s, px, false).max(0) as u32
}
