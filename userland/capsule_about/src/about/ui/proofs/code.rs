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

//! The values of this boot as a code a phone can read, for a machine that
//! has no other way out.

use nonos_app_skeleton::PaintBuffer;
use nonos_qr::{encode, Ecc, QrCode};
use nonos_toolkit::design::roles::PAPER;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::Rect;

use super::sizes::Sizes;
use super::type_::{prose, title};
use crate::about::view::Proofs;

/// The light edge a reader needs around a code, in modules.
const QUIET: usize = 4;

const WHAT: &str = "The measurements of the kernel and the loader, and the roots they were \
                    checked against. Read it with a phone and compare it with the values the \
                    release publishes.";
const PRIVATE: &str =
    "Machines that run the same image show the same code, apart from whether the \
                       loader was measured.";
const NONE: &str = "The kernel gave no measurement, so there is nothing to show.";

pub fn paint(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, s: &Sizes) {
    let r = roles();
    let (x, y) = (pane.x + s.pad, (pane.y + s.top) as i32);
    let w = pane.w.saturating_sub(s.pad * 2);
    let set = (s.lead, s.lead_h);
    let under = y
        + title(fb, (x, y, w), "This boot as a code", r.text, s.title * 0.9) as i32
        + s.gap as i32;
    let Some(code) = p.code().and_then(|t| encode(t.as_bytes(), Ecc::Low)) else {
        prose(fb, (x, under, w), NONE, r.text_2, set);
        return;
    };
    let room = (pane.h as i32 - under - s.pad as i32).max(0) as u32;
    let side = draw(fb, &code, (x, under as u32), room.min(w * 3 / 5));
    let text_x = x + side + s.pad;
    let text_w = w.saturating_sub(side + s.pad);
    let next = under + prose(fb, (text_x, under, text_w), WHAT, r.text, set) as i32 + s.gap as i32;
    prose(fb, (text_x, next, text_w), PRIVATE, r.text_2, set);
}

/// Whole modules only, or a reader sees uneven dots. Returns the side drawn.
fn draw(fb: &mut PaintBuffer, code: &QrCode, (x, y): (u32, u32), room: u32) -> u32 {
    let n = code.size + QUIET * 2;
    let dot = room / n as u32;
    let side = dot * n as u32;
    fb.fill_rect(x, y, side, side, PAPER.surface);
    for my in 0..code.size {
        for mx in (0..code.size).filter(|&mx| code.get(mx, my)) {
            let at = |m: usize| (m + QUIET) as u32 * dot;
            fb.fill_rect(x + at(mx), y + at(my), dot, dot, PAPER.text);
        }
    }
    side
}
