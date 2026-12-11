// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The ledger under the mark: one line a check, the label, the value and
//! the time in their columns of the grid, the state at the right as shape
//! and colour. Verified, it is one line with the real elapsed time. Refused,
//! it stays open, the failing line in red, and what to do under it.

use super::field::columns;
use super::model::{Ledger, Outcome, Status};
use crate::display::gop::{fill_rect, get_dimensions, hline};
use crate::display::ink::palette::{BAD, BORDER, CYAN, TEXT, TEXT_2, TEXT_3};
use crate::display::ink::{
    draw as text, draw_centered, draw_wrapped, label, label_width, metrics, width, Style,
};
use crate::display::text::Text;

/// The state as a shape: a filled square passed, a hollow one pending, a
/// cross refused, `s` pixels on a side.
fn state(x: u32, y: u32, s: u32, st: Status) {
    let t = (s / 6).max(1);
    match st {
        Status::Passed => fill_rect(x, y, s, s, CYAN),
        Status::Pending => {
            fill_rect(x, y, s, t, TEXT_3);
            fill_rect(x, y + s - t, s, t, TEXT_3);
            fill_rect(x, y, t, s, TEXT_3);
            fill_rect(x + s - t, y, t, s, TEXT_3);
        }
        Status::Refused => {
            for i in 0..s {
                fill_rect(x + i, y + i, t, t, BAD);
                fill_rect(x + s - 1 - i, y + i, t, t, BAD);
            }
        }
    }
}

pub fn draw(l: &Ledger) {
    let (w, h) = get_dimensions();
    let (margin, col, _) = columns();
    let (mono, body) = (metrics(Style::Mono), metrics(Style::Body));
    let top = h * 54 / 100;
    if l.outcome == Outcome::Verified {
        let t = Text::new().push(b"VERIFIED \xB7 ").dec((l.elapsed_ms / 1000) as u64).push(b".");
        let t = t
            .push(&[b'0' + (l.elapsed_ms / 100 % 10) as u8, b'0' + (l.elapsed_ms / 10 % 10) as u8])
            .push(b" s");
        let s = mono.ascent;
        let tw = width(t.as_bytes(), Style::Heading);
        let x = w / 2 - (tw + s * 2) / 2;
        state(x, top + (metrics(Style::Heading).ascent - s) / 2, s, Status::Passed);
        text(x + s * 2, top, t.as_bytes(), Style::Heading, TEXT);
        return;
    }
    let (x0, x1) = (margin + col * 3, margin + col * 9);
    let row = mono.line.max(body.line) * 2;
    for (i, line) in l.lines.iter().enumerate() {
        let y = top + i as u32 * row;
        hline(x0, y, x1 - x0, BORDER);
        let ty = y + (row - body.line) / 2;
        let refused = line.status == Status::Refused;
        let (lc, vc) = match line.status {
            Status::Passed => (TEXT_2, TEXT),
            Status::Pending => (TEXT_3, TEXT_3),
            Status::Refused => (BAD, BAD),
        };
        let my = ty + body.ascent.saturating_sub(mono.ascent);
        label(x0, my, line.label, lc);
        if !l.compact || refused {
            text(x0 + col * 2, my, line.value.as_bytes(), Style::Mono, vc);
        }
        let s = mono.ascent;
        state(x1 - s, my + mono.ascent - s, s, line.status);
        if line.status == Status::Passed && !l.compact {
            let ms = Text::new().dec(line.ms as u64).push(b" MS");
            label(x1 - s * 3 - label_width(ms.as_bytes()), my, ms.as_bytes(), TEXT_3);
        }
    }
    let end = top + l.lines.len() as u32 * row;
    hline(x0, end, x1 - x0, BORDER);
    if let Outcome::Refused(_) = l.outcome {
        /* What to do, and the code the documentation files it under. */
        let y = end + row / 2;
        label(x0, y, b"WHAT TO DO", BAD);
        label(x1 - label_width(l.code), y, l.code, TEXT_3);
        draw_wrapped(x0, y + mono.line + mono.line / 2, x1 - x0, l.remedy, Style::Body, TEXT, 2);
    } else if l.compact {
        draw_centered(
            x0,
            x1 - x0,
            end + row / 2,
            b"ANY KEY FOR DETAILS AND BOOT OPTIONS",
            Style::Mono,
            TEXT_3,
        );
    }
}
