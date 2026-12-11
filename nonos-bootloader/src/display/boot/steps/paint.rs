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

//! Draw the boot progress rows from recorded stage states.

use super::{state, DONE, FAILED, RUNNING, UNCHECKED};
use crate::display::boot::layout::{splash, STEPS};
use crate::display::boot::step_words::{doing, name};
use crate::display::fx::clear_region;
use crate::display::gop::{hline, is_initialized};
use crate::display::ink::palette::{BAD, BORDER, CYAN, TEXT, TEXT_2, TEXT_3};
use crate::display::ink::{draw, label, label_width, metrics, round_rect, Style};

/// The headline, the bar and every row.
pub fn draw_steps() {
    if !is_initialized() {
        return;
    }
    draw_head();
    for i in 1..=STEPS as usize {
        draw_row(i);
    }
    hline(splash().col_x, row_top(STEPS as usize + 1), splash().col_w, BORDER);
}

fn row_top(i: usize) -> u32 {
    let s = splash();
    s.list_y + s.row_h * (i as u32 - 1)
}

/* The headline says the step that runs, the one that failed, or that all
are done; the bar fills with the steps done. */
pub(super) fn draw_head() {
    let s = splash();
    let head = metrics(Style::Heading);
    let all = (1..=STEPS as usize).filter(|&i| state(i) == DONE).count() as u32;
    let failed = (1..=STEPS as usize).find(|&i| state(i) == FAILED);
    let running = (1..=STEPS as usize).rev().find(|&i| state(i) == RUNNING);
    let (text, color): (&[u8], u32) = match (failed, running) {
        (Some(_), _) => (b"The boot stopped", BAD),
        (None, _) if all == STEPS => (b"Verified. Starting N\xD8NOS", TEXT),
        (None, Some(i)) => (doing(i), TEXT),
        (None, None) => (b"Verifying N\xD8NOS", TEXT),
    };
    clear_region(s.col_x, s.title_y, s.col_w, head.line);
    draw(s.col_x, s.title_y, text, Style::Heading, color);
    round_rect(s.col_x, s.bar_y, s.col_w, 2, 1, BORDER);
    let fill = (s.col_w * all / STEPS).max(2);
    round_rect(s.col_x, s.bar_y, fill, 2, 1, if failed.is_some() { BAD } else { CYAN });
}

/* One row: its number, its name, and its state word on the right. */
pub(super) fn draw_row(i: usize) {
    let s = splash();
    let (u, body, mono) = (s.u, metrics(Style::Body), metrics(Style::Mono));
    let top = row_top(i);
    clear_region(s.col_x, top, s.col_w, s.row_h);
    hline(s.col_x, top, s.col_w, BORDER);
    let y = top + u;
    let num = [b'0' + (i / 10) as u8, b'0' + (i % 10) as u8];
    let my = y + body.ascent.saturating_sub(mono.ascent);
    let st = state(i);
    let (word, wc, nc, numc): (&[u8], u32, u32, u32) = match st {
        DONE => (b"\x01 DONE", CYAN, TEXT_2, TEXT_3),
        RUNNING => (b"CHECKING", TEXT, TEXT, CYAN),
        UNCHECKED => (b"NOT CHECKED", TEXT_2, TEXT_2, TEXT_3),
        FAILED => (b"\x02 FAILED", BAD, BAD, BAD),
        _ => (b"", TEXT_3, TEXT_3, BORDER),
    };
    label(s.col_x, my, &num, numc);
    draw(s.col_x + label_width(b"00") + 3 * u, y, name(i), Style::Body, nc);
    if !word.is_empty() {
        label(s.col_x + s.col_w - label_width(word), my, word, wc);
    }
}
