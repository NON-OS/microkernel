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

//! How kept facts serialize: keywords, colours, shares, numbers and the
//! four-side shorthand.

use alloc::format;
use alloc::string::String;

use super::{Display, Pos};

pub(super) fn display_name(d: Display) -> &'static str {
    match d {
        Display::None => "none",
        Display::Inline => "inline",
        Display::Block => "block",
        Display::InlineBlock => "inline-block",
        Display::Flex => "flex",
        Display::InlineFlex => "inline-flex",
        Display::Grid => "grid",
        Display::InlineGrid => "inline-grid",
        Display::Table => "table",
        Display::TableRow => "table-row",
        Display::TableCell => "table-cell",
        Display::Contents => "contents",
    }
}

pub(super) fn pos_name(p: Pos) -> &'static str {
    match p {
        Pos::Static => "static",
        Pos::Relative => "relative",
        Pos::Absolute => "absolute",
        Pos::Fixed => "fixed",
        Pos::Sticky => "sticky",
    }
}

/* An ARGB colour as browsers serialize a computed one. */
pub(super) fn rgb(argb: u32) -> String {
    let (a, r, g, b) = (argb >> 24, (argb >> 16) & 0xFF, (argb >> 8) & 0xFF, argb & 0xFF);
    match a {
        255 => format!("rgb({}, {}, {})", r, g, b),
        a => format!("rgba({}, {}, {}, {})", r, g, b, share(a as u8)),
    }
}

/* A share kept in 255ths (opacity, the alpha of a colour), to the two decimals
 * that tell 255ths apart as an author wrote them: 0.5, not 0.498. */
pub(super) fn share(v: u8) -> String {
    let s = format!("{:.2}", v as f32 / 255.0);
    String::from(s.trim_end_matches('0').trim_end_matches('.'))
}

/* A number with at most three decimals and no trailing zeros. */
pub(super) fn trim(v: f32) -> String {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    String::from(s)
}

/* Four sides as their shorthand serializes: as few as say them all. */
pub(super) fn four(v: [i64; 4]) -> String {
    let px = |i: usize| format!("{}px", v[i]);
    match v {
        [t, r, b, l] if t == r && r == b && b == l => px(0),
        [t, r, b, l] if t == b && r == l => format!("{} {}", px(0), px(1)),
        [_, r, _, l] if r == l => format!("{} {} {}", px(0), px(1), px(2)),
        _ => format!("{} {} {} {}", px(0), px(1), px(2), px(3)),
    }
}
