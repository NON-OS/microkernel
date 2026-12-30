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
//! under it, wrapped, as far as the window has room beside a code a camera
//! can read: Ctrl+C copies the link whole either way.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_qr::{encode, Ecc};

use super::fit::wrap;
use super::metrics::{
    body_px, headline_px, small_px, Metrics, HEADER_H, HEADLINE_LINE, LINE, PAD, SMALL_LINE,
};
use super::sheet::{card, card_at, inside, CARD_PAD};
use super::view::{Span, View};
use crate::model::panel::{Panel, PanelKind, CODE_MAX};

/// A scanner reads dark modules on light, four modules of light round them.
const DARK: u32 = 0xFF00_0000;
const LIGHT: u32 = 0xFFFF_FFFF;
const QUIET: usize = 4;
/// The most lines of link text drawn; a link of the core's is shorter.
const LINK_LINES: usize = 12;
/// The lines of the link the code leaves room for, to know it by.
const LINK_LEAST: usize = 2;
/// The pixels a side of a module a phone reads from a hand's length away.
pub const MODULE_PX: u32 = 3;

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

/// What the card of a link holds, as laid out for a pane.
pub struct Plan {
    /// The width inside the card.
    pub w: u32,
    pub notes: Vec<String>,
    /// The lines of the link drawn, the last with a mark if more follow.
    pub link: Vec<String>,
    /// Whether every line of the link is drawn.
    pub whole: bool,
    /// The code's pixels a module, 0 for a link too long for a code.
    pub module: u32,
    /// The code's pixels a side, or the line that says there is none.
    pub side: u32,
    /// The height of all of it.
    pub tall: u32,
}

/// The card of `p` in a pane `pane_w` by `h`: the code comes first, up to
/// CODE_W or MODULE_PX a module, whichever is more, and the link takes the
/// lines that are left.
pub fn plan(m: Metrics, p: &Panel, pane_w: u32, h: u32) -> Plan {
    let w = card_at(m, 0, pane_w, h, 0).2.saturating_sub(2 * m.px(CARD_PAD));
    let notes = wrap(words(p.kind).1, body_px(), w);
    let all = wrap(&p.link, small_px(), w);
    let line = m.px(SMALL_LINE);
    let fixed = m.px(HEADLINE_LINE) + notes.len() as u32 * m.px(LINE) + 3 * m.px(GAP) + line;
    let floor = m.px(HEADER_H) + 2 * m.px(PAD) + 2 * m.px(CARD_PAD);
    let room = h.saturating_sub(floor + fixed);
    let least = all.len().min(LINK_LEAST) as u32 * line;
    let cells = match p.link.len() <= CODE_MAX {
        true => encode(p.link.as_bytes(), Ecc::Low).map_or(0, |qr| (qr.size + 2 * QUIET) as u32),
        false => 0,
    };
    let most = m.px(CODE_W).max(cells * MODULE_PX).min(w).min(room.saturating_sub(least));
    let module = most.checked_div(cells).map_or(0, |n| n.max(1));
    let side = if module == 0 { m.px(LINE) } else { module * cells };
    let shown = (room.saturating_sub(side) / line.max(1)) as usize;
    let mut link: Vec<String> = all.iter().take(shown.min(LINK_LINES)).cloned().collect();
    let whole = link.len() == all.len();
    if let (false, Some(last)) = (whole, link.last_mut()) {
        last.truncate(last.len().saturating_sub(3));
        last.push_str("...");
    }
    let tall = fixed + side + link.len() as u32 * line;
    Plan { w, notes, link, whole, module, side, tall }
}

/// The code at `unit` pixels a module, in the middle of the `w` wide column
/// from x, at y.
fn code(fb: &mut PaintBuffer, link: &str, (x, y, w): (u32, u32, u32), unit: u32) {
    let Some(qr) = encode(link.as_bytes(), Ecc::Low) else { return };
    let drawn = unit * (qr.size + 2 * QUIET) as u32;
    let x = x + w.saturating_sub(drawn) / 2;
    fb.fill_rect(x, y, drawn, drawn, LIGHT);
    for row in 0..qr.size {
        for col in 0..qr.size {
            if qr.get(col, row) {
                let (cx, cy) = ((col + QUIET) as u32 * unit, (row + QUIET) as u32 * unit);
                fb.fill_rect(x + cx, y + cy, unit, unit, DARK);
            }
        }
    }
}

/// The widest the code is drawn at the base text size, unless its modules
/// would be under MODULE_PX.
const CODE_W: u32 = 280;
const GAP: u32 = 16;

pub fn panel(fb: &mut PaintBuffer, v: &View, p: &Panel, s: Span, h: u32) {
    let (m, c) = (v.m, &v.c);
    fb.fill_rect(s.x, 0, s.w, h, c.ground);
    let laid = plan(m, p, s.w, h);
    let at = card_at(m, s.x, s.w, h, laid.tall);
    card(fb, m, c, at);
    let (x, mut y, w) = inside(m, at);
    fb.text_ttf(x as i32, y as i32, words(p.kind).0, c.text, headline_px());
    y += m.px(HEADLINE_LINE);
    for line in &laid.notes {
        fb.text_ttf(x as i32, y as i32, line, c.muted, body_px());
        y += m.px(LINE);
    }
    y += m.px(GAP);
    if laid.module > 0 {
        code(fb, &p.link, (x, y, w), laid.module);
    } else {
        let say = "This link is too long for a code: copy it and send it.";
        fb.text_ttf(x as i32, y as i32, say, c.muted, body_px());
    }
    y += laid.side + m.px(GAP);
    for line in &laid.link {
        fb.text_ttf(x as i32, y as i32, line, c.text, small_px());
        y += m.px(SMALL_LINE);
    }
    y += m.px(GAP);
    let keys = match laid.whole {
        true => "Ctrl+C copies the link   Esc closes",
        false => "Ctrl+C copies all of it   Esc closes",
    };
    fb.text_ttf(x as i32, y as i32, keys, c.muted, small_px());
}
