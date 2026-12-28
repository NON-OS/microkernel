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
//! A link shown whole (model/panel.rs): what it is, its QR code dark on light
//! with the quiet zone a scanner needs whatever the theme, and the full link
//! under it, wrapped, so nothing of it is cut off.

use nonos_app_skeleton::PaintBuffer;
use nonos_qr::{encode, Ecc};

use super::fit::wrap;
use super::metrics::{BODY_PX, HEADER_H, PAD, SMALL_LINE, SMALL_PX, TITLE_PX};
use super::view::{Span, View};
use crate::model::panel::{Panel, PanelKind, CODE_MAX};

/// A scanner reads dark modules on light, four modules of light round them.
const DARK: u32 = 0xFF00_0000;
const LIGHT: u32 = 0xFFFF_FFFF;
const QUIET: usize = 4;
/// The most lines of link text drawn; a link of the core's is shorter.
const LINK_LINES: usize = 12;

fn words(kind: PanelKind) -> (&'static str, &'static str) {
    match kind {
        PanelKind::Invitation => (
            "One-time invitation",
            "One person connects with it, once. Show the code or send the link.",
        ),
        PanelKind::Address => {
            ("Your SimpleX address", "Anyone with it may ask to connect; you accept each one.")
        }
    }
}

/// The code at most `side` pixels square at (x, y); its height drawn.
fn code(fb: &mut PaintBuffer, link: &str, x: u32, y: u32, side: u32) -> u32 {
    let Some(qr) = encode(link.as_bytes(), Ecc::Low) else { return 0 };
    let cells = qr.size + 2 * QUIET;
    let unit = (side / cells as u32).max(1);
    let drawn = unit * cells as u32;
    fb.fill_rect(x, y, drawn, drawn, LIGHT);
    for row in 0..qr.size {
        for col in 0..qr.size {
            if qr.get(col, row) {
                let (cx, cy) = ((col + QUIET) as u32 * unit, (row + QUIET) as u32 * unit);
                fb.fill_rect(x + cx, y + cy, unit, unit, DARK);
            }
        }
    }
    drawn
}

pub fn panel(fb: &mut PaintBuffer, v: &View, p: &Panel, s: Span, h: u32) {
    let (m, c) = (v.m, &v.c);
    let pad = m.px(PAD) * 2;
    let (x, w) = (s.x + pad, s.w.saturating_sub(2 * pad));
    let mut y = m.px(HEADER_H) / 2;
    fb.fill_rect(s.x, 0, s.w, h, c.ground);
    let (title, note) = words(p.kind);
    fb.text_ttf(x as i32, y as i32, title, c.text, TITLE_PX);
    y += m.px(30);
    fb.text_ttf(x as i32, y as i32, note, c.muted, BODY_PX);
    y += m.px(28);
    let room = h.saturating_sub(y + m.px(SMALL_LINE) * 6 + pad);
    let drawn = if p.link.len() <= CODE_MAX { code(fb, &p.link, x, y, w.min(room)) } else { 0 };
    if drawn == 0 {
        let say = "This link is too long for a code: copy it and send it.";
        fb.text_ttf(x as i32, y as i32, say, c.muted, BODY_PX);
    }
    y += drawn.max(m.px(20)) + m.px(14);
    for line in wrap(&p.link, SMALL_PX, w).iter().take(LINK_LINES) {
        fb.text_ttf(x as i32, y as i32, line, c.text, SMALL_PX);
        y += m.px(SMALL_LINE);
    }
    y += m.px(8);
    fb.text_ttf(x as i32, y as i32, "Ctrl+C copies the link   Esc closes", c.muted, SMALL_PX);
}
