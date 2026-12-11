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

//! Draw the phase rail, marker and progress bar.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_brand::palette::{CYAN, RULE, TEXT, TEXT_2, TEXT_3};
use nonos_brand::{emblem, label, label_w, line_h, marker, release, Face};

use super::layout::Layout;
use crate::server::order::{phase, progress, PHASE_NAMES};

/// Draw the phase rail for the active screen.
pub fn panel(buf: &mut [u32], spx: usize, l: &Layout, step: u8) {
    let (w, h, pw, px) = (l.width, l.height, l.panel_w, l.label_px);
    let mut fb = PaintBuffer { pixels: buf, stride_words: spx as u32, width: w, height: h };
    fb.fill_rect(pw, 0, l.scale.px(1).max(1), h, RULE);
    emblem(&mut fb, l.emblem_x, l.emblem_y, l.emblem_w, CYAN, true);
    centred(&mut fb, pw, l.caption_y, "FIRST-BOOT SETUP", TEXT, px);
    centred(&mut fb, pw, l.release_y, &release(), TEXT_3, px);
    let (x, mut y) = (l.steps_x, l.steps_y);
    let phase_px = l.caption_px;
    let dy = l.step_h.saturating_sub(line_h(Face::Mono, phase_px)) / 2;
    let cur = phase(step);
    for (i, name) in PHASE_NAMES.iter().enumerate() {
        let colour = if i < cur {
            CYAN
        } else if i == cur {
            TEXT
        } else {
            TEXT_2
        };
        if i == cur {
            let bar = l.scale.px(2);
            let bar_h = l.step_h.saturating_sub(2 * dy).max(bar);
            fb.fill_round(x.saturating_sub(2 * l.unit) + bar, y + dy, bar, bar_h, 1, CYAN);
        }
        let n = label(
            &mut fb,
            x,
            y + dy,
            &format!("{:02}", i + 1),
            if i == cur { CYAN } else { TEXT_2 },
            phase_px,
        );
        label(&mut fb, n + l.unit + l.unit / 4, y + dy, name, colour, phase_px);
        y += l.step_h;
    }
}

/// Draw the phase marker and progress track for the active screen.
pub fn phase_marker(buf: &mut [u32], stride: usize, l: &Layout, step: u8) {
    let mut fb =
        PaintBuffer { pixels: buf, stride_words: stride as u32, width: l.width, height: l.height };
    let caption = format!("PHASE {:02} OF {:02}", phase(step) + 1, PHASE_NAMES.len());
    marker(&mut fb, l.col_x, l.marker_y, &caption, CYAN, TEXT_3, l.caption_px);
    let hair = l.scale.px(2).max(1);
    fb.fill_rect(l.col_x, l.progress_y, l.list_w, hair, RULE);
    fb.fill_rect(l.col_x, l.progress_y, progress(step, l.list_w), hair, CYAN);
}

/// Name the destination when Enter and Escape have only navigation effects.
pub fn linear_footer(editing: bool) -> &'static [u8] {
    if editing {
        b"ENTER OR ESC REVIEW"
    } else {
        b"ENTER NEXT  ESC BACK"
    }
}

fn centred(fb: &mut PaintBuffer, pw: u32, y: u32, s: &str, c: u32, px: f32) {
    label(fb, pw.saturating_sub(label_w(s, px)) / 2, y, s, c, px);
}
