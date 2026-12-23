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

//! The fields of a send form: a name over a framed line, cyan and thicker
//! while it takes the keyboard, with a word at its right end; and the
//! amount box, the figure large and the coins to choose at its right.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{BORDER, CYAN, DIM, GROUND, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, text, width};
use crate::wallet::look::shapes::{fill, frame};
use crate::wallet::screen::hits::{self, Press};

/// `name` over a line holding `value` (or `hint`, greyed, while empty), the
/// press `press`; the y under it.
pub fn field(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, f: &Field, press: Press) -> u32 {
    plain(fb, x, y, Kind::Label, f.name);
    let top = y + line(Kind::Label) + px(8);
    let r = Rect::new(x, top, w, line(Kind::Field) + px(34));
    frame(fb, r, if f.focused { 2 } else { 1 }, if f.focused { CYAN } else { BORDER });
    let ty = top + (r.h - line(Kind::Field)) / 2;
    let (shown, ink) = if f.value.is_empty() { (f.hint, DIM) } else { (f.value, TEXT) };
    text(fb, x + px(20), ty, Kind::Field, shown, ink);
    if !f.tag.is_empty() {
        right(fb, x + w - px(20), ty, Kind::Label, f.tag, TEXT);
    }
    hits::put(press, r);
    top + r.h
}

pub struct Field<'a> {
    pub name: &'a str,
    pub value: &'a str,
    pub hint: &'a str,
    pub tag: &'a str,
    pub focused: bool,
}

#[derive(Clone, Copy)]
pub struct AmountBox<'a> {
    pub value: &'a str,
    pub focused: bool,
    pub coins: &'a [&'a str],
    pub picked: u8,
}

/// The amount box: the figure large (or 0 greyed), and the coins, the one
/// picked filled, each a press of `Press::Asset`; the y under it.
pub fn amount(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, a: &AmountBox, press: Press) -> u32 {
    let AmountBox { value, focused, coins, picked } = *a;
    plain(fb, x, y, Kind::Label, "Amount");
    let top = y + line(Kind::Label) + px(8);
    let r = Rect::new(x, top, w, line(Kind::Amount) + px(36));
    frame(fb, r, if focused { 2 } else { 1 }, if focused { CYAN } else { BORDER });
    let (shown, ink) = if value.is_empty() { ("0", DIM) } else { (value, TEXT) };
    text(fb, x + px(20), top + px(18), Kind::Amount, shown, ink);
    hits::put(press, Rect::new(x, top, w / 2, r.h));
    /* The coins sit at the right end, left to right as Tab reaches them. */
    let wide = |coin: &str| width(Kind::Label, coin) + px(34);
    let mut cx = (x + w - px(20)).saturating_sub(coins.iter().map(|c| wide(c)).sum::<u32>());
    let chip_h = px(44).max(line(Kind::Label) + px(18));
    for (i, coin) in coins.iter().enumerate() {
        let chip = Rect::new(cx, top + (r.h - chip_h) / 2, wide(coin), chip_h);
        let words = if i as u8 == picked {
            fill(fb, chip, TEXT);
            GROUND
        } else {
            DIM
        };
        text(fb, cx + px(17), chip.y + (chip.h - line(Kind::Label)) / 2, Kind::Label, coin, words);
        hits::put(Press::Asset(i as u8), chip);
        cx += chip.w;
    }
    top + r.h
}
