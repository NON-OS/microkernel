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
//! Command: the agents, one to a row in their own colour, with what each is
//! on; the picked one framed. H halts it, or sets a halted one back to work.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::Agent;
use nonos_city::City;

use super::style::*;

pub const WIDTH: u32 = 300;
const ROW: u32 = 22;
const SHOWN: usize = 16;

fn state(a: &Agent) -> &'static str {
    match (a.halted, a.building.is_some()) {
        (true, _) => "halted",
        (false, true) => "building",
        (false, false) => "waiting",
    }
}

/// The longest end of `text` that fits `room` pixels: the last part of a path
/// says more than its first.
fn fit<'a>(fb: &PaintBuffer, text: &'a str, room: i32) -> &'a str {
    let mut from = 0;
    while from < text.len() && fb.measure_ttf(&text[from..], SMALL) > room {
        from += text[from..].chars().next().map_or(1, char::len_utf8);
    }
    &text[from..]
}

pub fn paint(fb: &mut PaintBuffer, city: &City, picked: usize) {
    let x = fb.width.saturating_sub(WIDTH + MARGIN);
    let y = MARGIN + 270;
    // As many rows as fit above the time slider, at most SHOWN.
    let room = fb.height.saturating_sub(y + PAD * 2 + 44 + MARGIN + super::slider::HEIGHT + 30);
    let rows = ((room / ROW) as usize).clamp(1, SHOWN);
    let first = picked.saturating_sub(rows - 1);
    let shown = city.agents.len().saturating_sub(first).min(rows);
    super::approvals::paint(fb, city, x, y - 70);
    glass(fb, x, y, WIDTH, PAD * 2 + 44 + ROW * shown.max(1) as u32);
    fb.text_ttf((x + PAD) as i32, (y + PAD) as i32, "Agents", INK, BODY);
    fb.text_ttf(
        (x + PAD) as i32,
        (y + PAD + 18) as i32,
        "Up, Down to pick  H halt or resume",
        MUTED,
        SMALL,
    );
    if city.agents.is_empty() {
        fb.text_ttf(
            (x + PAD) as i32,
            (y + PAD + 44) as i32,
            "No agent has worked yet",
            MUTED,
            SMALL,
        );
        return;
    }
    for (i, a) in city.agents.iter().enumerate().skip(first).take(shown) {
        let ry = y + PAD + 44 + (i - first) as u32 * ROW;
        if i == picked {
            fb.fill_round(x + 6, ry - 3, WIDTH - 12, ROW - 2, 6, 0x404F_D8E8);
        }
        dot(fb, x + PAD, ry + 4, nonos_city::render::palette::agent(a.id));
        let name = format!("agent {}", a.id);
        let after = fb.text_ttf((x + PAD + 16) as i32, ry as i32, &name, INK, SMALL);
        let st = state(a);
        let sw = fb.measure_ttf(st, SMALL).max(0) as u32;
        let right = (x + WIDTH - PAD - sw) as i32;
        fb.text_ttf(right, ry as i32, st, MUTED, SMALL);
        let title = a.task.and_then(|t| city.tasks.get(&t)).map_or("", |t| t.title.as_str());
        let room = right - after - 18;
        fb.text_ttf(after + 8, ry as i32, fit(fb, title, room), MUTED, SMALL);
    }
}
