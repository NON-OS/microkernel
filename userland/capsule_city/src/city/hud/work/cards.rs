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
use nonos_toolkit::design::roles::INK as R;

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

pub fn paint(
    fb: &mut PaintBuffer,
    work: &Work,
    steps: &[Step; 5],
    (x, y, w, h): (u32, u32, u32, u32),
) {
    let gap = px(10);
    let each = h.saturating_sub(gap * 3) / 4;
    for role in 0..4u8 {
        let cy = y + u32::from(role) * (each + gap);
        let now = steps[usize::from(role)] == Step::Now;
        let fill = if now { R.select } else { R.surface };
        fb.fill_round(x, cy, w, each, px(12), fill);
        let edge = if now { ACCENT } else { R.rule };
        fb.stroke_round(x, cy, w, each, px(12), if now { px(2) } else { px(1) }, edge);
        let found = work.crew.iter().find(|(_, c)| c.role == role);
        let (id, crew) = (found.map_or(u16::from(role), |(k, _)| *k), found.map(|(_, c)| c));
        let (tx, room) = (x + pad() + px(18), w.saturating_sub(2 * pad() + px(18)) as i32);
        fb.fill_round(x + pad(), cy + px(18), px(10), px(10), px(5), palette::agent(id));
        fb.text_ttf(tx as i32, (cy + px(12)) as i32, ROLE_NAMES[usize::from(role)], INK, body());
        let Some(c) = crew else {
            fb.text_ttf(tx as i32, (cy + px(38)) as i32, "not in this run", MUTED, small());
            continue;
        };
        let engine = if c.engine == 1 { "Tide" } else { "llama.cpp" };
        let model = fit(fb, &format!("{} on {engine}", c.name), room, small());
        fb.text_ttf(tx as i32, (cy + px(38)) as i32, &model, MUTED, small());
        let what = fit(fb, &doing(work, c), room, small());
        let tone = if now { ACCENT } else { INK };
        fb.text_ttf(tx as i32, (cy + px(58)) as i32, &what, tone, small());
        if c.tokens > 0 && each > px(96) {
            let cost = format!("{} tokens in {}", c.tokens, secs(c.wall_ms));
            fb.text_ttf(tx as i32, (cy + px(78)) as i32, &cost, MUTED, small());
        }
        let max = (each.saturating_sub(px(110)) / px(20)) as usize;
        if max > 0 {
            for (i, l) in wrap(fb, &words(c), room, small(), max).iter().enumerate() {
                let ly = cy + px(104 + 20 * i as u32);
                fb.text_ttf(tx as i32, ly as i32, l, MUTED, small());
            }
        }
    }
}
