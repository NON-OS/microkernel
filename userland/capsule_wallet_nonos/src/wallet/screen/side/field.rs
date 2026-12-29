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
//! amount box, the figure large and the coins to choose at its right. In a
//! field too narrow for its words, as in half a screen, a long value keeps
//! its start and end with a mark between, clear of the word at the right;
//! and the coins go under an amount box that has no room for them beside
//! the figure.

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::chips::{chip_h, chips, chips_w};
use crate::wallet::look::ink::{BORDER, CYAN, DIM, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, text, width};
use crate::wallet::look::shapes::frame;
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
    let tag_w = if f.tag.is_empty() { 0 } else { width(Kind::Label, f.tag) + px(16) };
    let room = w.saturating_sub(px(40) + tag_w);
    text(fb, x + px(20), ty, Kind::Field, &middle(shown, room), ink);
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
    /* The coins sit at the right end, left to right as Tab reaches them;
     * under the box where the figure leaves them no room beside it. */
    let beside = width(Kind::Amount, shown) + px(56) + chips_w(coins) <= w;
    let press_w = if beside { w / 2 } else { w };
    hits::put(press, Rect::new(x, top, press_w, r.h));
    if beside {
        let cx = (x + w - px(20)).saturating_sub(chips_w(coins));
        chips(fb, cx, top + (r.h - chip_h()) / 2, coins, Some(picked), false, Press::Asset);
        return top + r.h;
    }
    let below = top + r.h + px(12);
    chips(fb, x, below, coins, Some(picked), false, Press::Asset);
    below + chip_h()
}

/// `s` whole where it fits `room` in the field's face; else its start and
/// end, as much of each as fits, a mark between.
pub fn middle(s: &str, room: u32) -> String {
    if width(Kind::Field, s) <= room {
        return String::from(s);
    }
    let chars: alloc::vec::Vec<char> = s.chars().collect();
    let mut keep = chars.len() / 2;
    loop {
        let head: String = chars[..keep].iter().collect();
        let tail: String = chars[chars.len() - keep..].iter().collect();
        let both = alloc::format!("{head}\u{2026}{tail}");
        if keep == 0 || width(Kind::Field, &both) <= room {
            return both;
        }
        keep -= 1;
    }
}
