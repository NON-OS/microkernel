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
//! steps still to come quiet. Where a row of five has no room for every
//! name and state whole, at a large text size, the steps wrap onto rows of
//! as many as do.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::steps::{Step, STEP_NAMES};
use nonos_toolkit::design::scale::scale;

use super::super::style::*;

fn look(step: Step) -> (u32, u32, &'static str) {
    match step {
        Step::Done => (ok_ink(), ink(), "done"),
        Step::Now => (accent(), ink(), "happening now"),
        Step::Failed => (ember(), ink(), "failed"),
        Step::Waiting => (hud_roles().edge, muted(), "to come"),
    }
}

/// The widest a step's words are: its name, or the longest state under it.
fn widest(fb: &PaintBuffer) -> u32 {
    let names = STEP_NAMES.iter().map(|n| fb.measure_ttf(n, body()));
    let states = ["done", "happening now", "failed", "to come"].map(|s| fb.measure_ttf(s, small()));
    names.chain(states).max().unwrap_or(0).max(0) as u32
}

/// How many steps a row `w` wide holds with every step's words whole.
pub fn per_row(fb: &PaintBuffer, w: u32) -> u32 {
    let need = px(14 + 32 + 12) + widest(fb) + px(12);
    (1..=5).rev().find(|&k| w.saturating_sub(px(28) * (k - 1)) / k >= need).unwrap_or(1)
}

/// How many rows the steps take, `w` wide.
pub fn rows(fb: &PaintBuffer, w: u32) -> u32 {
    5u32.div_ceil(per_row(fb, w))
}

/// The height of `n` rows of steps, each `row` tall.
pub fn rows_h(n: u32, row: u32) -> u32 {
    row * n + px(10) * n.saturating_sub(1)
}

pub fn paint(fb: &mut PaintBuffer, steps: &[Step; 5], r: (u32, u32, u32, u32)) {
    let rows = rows(fb, r.2);
    paint_rows(fb, steps, r, 0..rows);
}

/// The steps of the rows `shown`, in the rectangle they take.
pub fn paint_rows(
    fb: &mut PaintBuffer,
    steps: &[Step; 5],
    (x, y, w, h): (u32, u32, u32, u32),
    shown: core::ops::Range<u32>,
) {
    let gap = px(28);
    let k = per_row(fb, w);
    let n = shown.len() as u32;
    let h = h.saturating_sub(px(10) * n.saturating_sub(1)) / n.max(1);
    let each = w.saturating_sub(gap * (k - 1)) / k;
    for (i, step) in steps.iter().enumerate() {
        let (col, row) = (i as u32 % k, i as u32 / k);
        if !shown.contains(&row) {
            continue;
        }
        let sx = x + col * (each + gap);
        let y = y + (row - shown.start) * (h + px(10));
        let (edge, ink, state) = look(*step);
        let fill = if *step == Step::Now { hud_roles().select } else { hud_roles().surface };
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
        let on = if matches!(step, Step::Waiting) { muted() } else { hud_roles().on_accent };
        let mw = fb.measure_ttf(&mark, small()).max(0) as u32;
        let my = cy + (d - px(14)) / 2;
        fb.text_ttf((cx + (d - mw) / 2) as i32, my as i32, &mark, on, small());
        let tx = (cx + d + px(12)) as i32;
        fb.text_ttf(tx, (y + px(12)) as i32, STEP_NAMES[i], ink, body());
        fb.text_ttf(tx, (y + px(36)) as i32, state, edge_text(*step), small());
        if i < 4 && col + 1 < k {
            let lx = sx + each + px(6);
            let lc = if *step == Step::Done { ok_ink() } else { hud_roles().edge };
            fb.fill_rect(lx, y + h / 2 - px(1), gap - px(12), px(2), lc);
        }
    }
}

/// The state word under a step, readable on the panel.
fn edge_text(step: Step) -> u32 {
    match step {
        Step::Waiting => muted(),
        _ => look(step).0,
    }
}
