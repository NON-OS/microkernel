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

//! A row of chips to pick one of: each a name, the one picked filled, each
//! its own press, left to right as Tab reaches them.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{BORDER, DIM, GROUND, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, px, text, width};
use crate::wallet::look::shapes::{fill, frame};
use crate::wallet::screen::hits::{self, Press};

/// A chip's height.
pub fn chip_h() -> u32 {
    px(44).max(line(Kind::Label) + px(18))
}

/// How wide the chips of `names` are together.
pub fn chips_w(names: &[&str]) -> u32 {
    names.iter().map(|n| width(Kind::Label, n) + px(34)).sum()
}

/// The chips from `x`, their top at `y`, `framed` drawing a border round
/// the row; the press of chip i is `press(i)`.
pub fn chips(
    fb: &mut PaintBuffer,
    x: u32,
    y: u32,
    names: &[&str],
    picked: Option<u8>,
    framed: bool,
    press: fn(u8) -> Press,
) {
    let h = chip_h();
    if framed {
        frame(fb, Rect::new(x, y, chips_w(names), h), 1, BORDER);
    }
    let mut cx = x;
    for (i, name) in names.iter().enumerate() {
        let chip = Rect::new(cx, y, width(Kind::Label, name) + px(34), h);
        let words = if Some(i as u8) == picked {
            fill(fb, chip, TEXT);
            GROUND
        } else {
            DIM
        };
        text(fb, cx + px(17), y + (h - line(Kind::Label)) / 2, Kind::Label, name, words);
        hits::put(press(i as u8), chip);
        cx += chip.w;
    }
}
