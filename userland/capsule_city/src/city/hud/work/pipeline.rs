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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! The five steps of the work as a row, joined left to right: done steps
//! green, the step happening now lit in the accent, a failed step red, the
//! steps still to come quiet.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::steps::{Step, STEP_NAMES};
use nonos_toolkit::design::roles::INK as R;
use nonos_toolkit::design::scale::scale;

use super::super::style::*;

fn look(step: Step) -> (u32, u32, &'static str) {
    match step {
        Step::Done => (SEALED, INK, "done"),
        Step::Now => (ACCENT, INK, "happening now"),
        Step::Failed => (EMBER, INK, "failed"),
        Step::Waiting => (R.edge, MUTED, "to come"),
    }
}

pub fn paint(fb: &mut PaintBuffer, steps: &[Step; 5], (x, y, w, h): (u32, u32, u32, u32)) {
    let gap = px(28);
    let each = w.saturating_sub(gap * 4) / 5;
    for (i, step) in steps.iter().enumerate() {
        let sx = x + i as u32 * (each + gap);
        let (edge, ink, state) = look(*step);
        let fill = if *step == Step::Now { R.select } else { R.surface };
        fb.fill_round(sx, y, each, h, px(12), fill);
        let thick = if *step == Step::Now { px(2) } else { scale().hair() };
        fb.stroke_round(sx, y, each, h, px(12), thick, edge);
        let d = px(32);
        let (cx, cy) = (sx + px(14), y + (h - d) / 2);
        if matches!(step, Step::Done | Step::Failed | Step::Now) {
            fb.fill_round(cx, cy, d, d, d / 2, edge);
        } else {
            fb.stroke_round(cx, cy, d, d, d / 2, scale().hair(), edge);
        }
        let mark = match step {
            Step::Done => alloc::string::String::from("OK"),
            Step::Failed => alloc::string::String::from("X"),
            _ => format!("{}", i + 1),
        };
        let on = if matches!(step, Step::Waiting) { MUTED } else { R.on_accent };
        let mw = fb.measure_ttf(&mark, small()).max(0) as u32;
        let my = cy + (d - px(14)) / 2;
        fb.text_ttf((cx + (d - mw) / 2) as i32, my as i32, &mark, on, small());
        let tx = (cx + d + px(12)) as i32;
        fb.text_ttf(tx, (y + px(12)) as i32, STEP_NAMES[i], ink, body());
        fb.text_ttf(tx, (y + px(36)) as i32, state, edge_text(*step), small());
        if i < 4 {
            let lx = sx + each + px(6);
            let lc = if *step == Step::Done { SEALED } else { R.edge };
            fb.fill_rect(lx, y + h / 2 - px(1), gap - px(12), px(2), lc);
        }
    }
}

/// The state word under a step, readable on the panel.
fn edge_text(step: Step) -> u32 {
    match step {
        Step::Waiting => MUTED,
        _ => look(step).0,
    }
}
