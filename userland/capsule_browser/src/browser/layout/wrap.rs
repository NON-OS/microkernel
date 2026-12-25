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

use alloc::string::String;
use alloc::vec::Vec;

use crate::browser::layout::doc::Span;

pub const MARGIN: u32 = 16;
/// The colour a run takes when its page names none, and a link's: the
/// painter gives each the theme's own (paint/doc_paint.rs).
pub const FG: u32 = 0xFFE6_EDF3;
pub const LINK: u32 = 0xFF4C_9AFF;

pub struct Cursor {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub advance: u32,
}

/// `w` in pieces that each fit a whole line of `cur` at `scale`: the word
/// itself when it fits, else cut after the last hyphen, slash or dot that
/// still fits, or after the last character that does. A word wider than
/// the page, such as a long host name at the largest text size, then
/// wraps over lines instead of running past the page's edge.
pub fn pieces<'a>(cur: &Cursor, w: &'a str, scale: u32, bold: bool) -> Vec<&'a str> {
    let em = super::px_for(scale);
    let space_w = nonos_app_skeleton::measure_ttf(" ", em).max(1) as u32;
    let room = cur.width.saturating_sub(MARGIN * 2).saturating_sub(space_w + u32::from(bold));
    let fits = |s: &str| nonos_app_skeleton::measure_ttf(s, em).max(0) as u32 <= room;
    let mut out = Vec::new();
    let mut rest = w;
    while !rest.is_empty() && !fits(rest) {
        let (mut last, mut soft) = (0, 0);
        for (i, c) in rest.char_indices() {
            let end = i + c.len_utf8();
            if !fits(&rest[..end]) {
                break;
            }
            last = end;
            if matches!(c, '-' | '/' | '.') && end < rest.len() {
                soft = end;
            }
        }
        /* At least one character a piece, so a page too narrow for any
         * still ends. */
        let cut =
            if soft > 0 { soft } else { last.max(rest.chars().next().map_or(1, char::len_utf8)) };
        out.push(&rest[..cut]);
        rest = &rest[cut..];
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

pub fn word(
    cur: &mut Cursor,
    w: &str,
    href: Option<String>,
    scale: u32,
    bold: bool,
    req_color: u32,
    bg: u32,
) -> (Span, bool) {
    let em = super::px_for(scale);
    let text_w = nonos_app_skeleton::measure_ttf(w, em).max(0) as u32;
    let space_w = nonos_app_skeleton::measure_ttf(" ", em).max(1) as u32;
    let px = text_w + space_w + if bold { 1 } else { 0 };
    let wrapped = if cur.x + px > cur.width.saturating_sub(MARGIN) {
        cur.y += scale * 8 + 12;
        cur.x = MARGIN;
        true
    } else {
        false
    };
    let color = if href.is_some() {
        LINK
    } else if req_color != 0 {
        req_color
    } else {
        FG
    };
    let span = Span { x: cur.x, w: px, text: String::from(w), color, bg, href, scale, bold };
    cur.x += px;
    (span, wrapped)
}
