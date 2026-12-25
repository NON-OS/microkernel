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
//! One card per agent of the run: its role, the model it runs on, what it is
//! doing in plain words, and what its answers cost. The agent of the step
//! happening now is framed in the accent.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::render::palette;
use nonos_city::world::steps::{Step, ROLE_NAMES};
use nonos_city::world::work::{Crew, Work};

use super::super::style::*;
use super::text::{fit, secs, wrap};

/// What the agent with `role` is doing, in plain words.
fn doing(work: &Work, c: &Crew) -> String {
    if c.speaking {
        return String::from("answering now");
    }
    if let (Some(path), true) = (&c.writing, work.cases.is_empty()) {
        return format!("writing {path}");
    }
    match c.role {
        0 if work.goal.as_ref().is_some_and(|g| g.planned) => {
            String::from("split the goal into tasks")
        }
        0 if work.goal.is_some() => String::from("kept the goal as one task"),
        1 if c.landed > 0 => String::from("code merged"),
        1 if !c.said.is_empty() => String::from("wrote the code"),
        2 if work.cases.len() == 1 => String::from("1 test run"),
        2 if !work.cases.is_empty() => format!("{} tests run", work.cases.len()),
        2 if !c.said.is_empty() => String::from("wrote more tests"),
        3 => match &c.review {
            Some((0, _)) => String::from("approved the change"),
            Some((1, _)) => String::from("turned the change down"),
            _ => String::from("waiting for code to read"),
        },
        _ => String::from("waiting"),
    }
}

/// The words of an agent as a person would quote them: what it said before
/// any file, else which files its answer carried.
fn words(c: &Crew) -> String {
    let lead = c.said.split("FILE:").next().unwrap_or("").split("```").next().unwrap_or("");
    let lead = lead.trim().trim_end_matches(|ch: char| ch.is_whitespace() || ch == ':');
    let lead = lead.split("VERDICT:").next().unwrap_or("").trim();
    if !lead.is_empty() {
        return format!("\"{lead}\"");
    }
    let files = nonos_city::world::written::files(&c.said);
    files.last().map_or_else(String::new, |f| format!("Answered with the file {}", f.path))
}

/// The least height of a card, logical: its role, its model and what it is
/// doing, each on a line of its own.
pub const LEAST: u32 = 78;

/// The height `n` cards take at their least, with the gaps between them.
pub fn least(n: u8) -> u32 {
    let n = u32::from(n);
    px(LEAST) * n + px(10) * n.saturating_sub(1)
}

pub fn paint(fb: &mut PaintBuffer, work: &Work, steps: &[Step; 5], r: (u32, u32, u32, u32)) {
    paint_roles(fb, work, steps, r, 0..4);
}

/// The cards of the roles `shown`, one under the other in `r`.
pub fn paint_roles(
    fb: &mut PaintBuffer,
    work: &Work,
    steps: &[Step; 5],
    (x, y, w, h): (u32, u32, u32, u32),
    shown: core::ops::Range<u8>,
) {
    let gap = px(10);
    let n = u32::from(shown.end - shown.start);
    let each = h.saturating_sub(gap * n.saturating_sub(1)) / n.max(1);
    for role in shown.clone() {
        let cy = y + u32::from(role - shown.start) * (each + gap);
        let now = steps[usize::from(role)] == Step::Now;
        let fill = if now { hud_roles().select } else { hud_roles().surface };
        fb.fill_round(x, cy, w, each, px(12), fill);
        let edge = if now { accent() } else { hud_roles().rule };
        fb.stroke_round(x, cy, w, each, px(12), if now { px(2) } else { px(1) }, edge);
        let found = work.crew.iter().find(|(_, c)| c.role == role);
        let (id, crew) = (found.map_or(u16::from(role), |(k, _)| *k), found.map(|(_, c)| c));
        let (tx, room) = (x + pad() + px(18), w.saturating_sub(2 * pad() + px(18)) as i32);
        fb.fill_round(x + pad(), cy + px(18), px(10), px(10), px(5), palette::agent(id));
        fb.text_ttf(tx as i32, (cy + px(12)) as i32, ROLE_NAMES[usize::from(role)], ink(), body());
        let Some(c) = crew else {
            fb.text_ttf(tx as i32, (cy + px(38)) as i32, "not in this run", muted(), small());
            continue;
        };
        let engine = if c.engine == 1 { "Tide" } else { "llama.cpp" };
        let model = fit(fb, &format!("{} on {engine}", c.name), room, small());
        fb.text_ttf(tx as i32, (cy + px(38)) as i32, &model, muted(), small());
        let what = fit(fb, &doing(work, c), room, small());
        let tone = if now { accent() } else { ink() };
        fb.text_ttf(tx as i32, (cy + px(58)) as i32, &what, tone, small());
        if c.tokens > 0 && each > px(96) {
            let cost = format!("{} tokens in {}", c.tokens, secs(c.wall_ms));
            fb.text_ttf(tx as i32, (cy + px(78)) as i32, &cost, muted(), small());
        }
        let max = (each.saturating_sub(px(110)) / px(20)) as usize;
        if max > 0 {
            for (i, l) in wrap(fb, &words(c), room, small(), max).iter().enumerate() {
                let ly = cy + px(104 + 20 * i as u32);
                fb.text_ttf(tx as i32, ly as i32, l, muted(), small());
            }
        }
    }
}
