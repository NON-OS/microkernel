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
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::Agent;
use nonos_city::City;

use super::style::*;

const WIDTH: u32 = 300;
const ROW: u32 = 22;
const SHOWN: usize = 16;

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

fn state(a: &Agent) -> &'static str {
    match (a.halted, a.building.is_some()) {
        (true, _) => "halted",
        (false, true) => "building",
        (false, false) => "waiting",
    }
}

/// The longest end of `text` that fits `room` pixels, its first part given
/// way at a `/`, so a name is never cut in the middle: the last part of a
/// path says more than its first. A last part that alone has no room gives
/// way a character at a time, as before.
fn fit<'a>(fb: &PaintBuffer, text: &'a str, room: i32) -> &'a str {
    let fits = |t: &str| fb.measure_ttf(t, small()) <= room;
    if fits(text) {
        return text;
    }
    if let Some(at) = text.match_indices('/').map(|(i, _)| i + 1).find(|&i| fits(&text[i..])) {
        return &text[at..];
    }
    let mut from = text.rfind('/').map_or(0, |i| i + 1);
    while from < text.len() && !fits(&text[from..]) {
        from += text[from..].chars().next().map_or(1, char::len_utf8);
    }
    &text[from..]
}

/// The height of the panel showing `rows` agents.
pub fn height(rows: usize) -> u32 {
    pad() * 2 + px(44 + ROW * rows.max(1) as u32)
}

/// How many rows a panel `room` pixels tall holds, at most SHOWN; none when
/// not even one does.
pub fn rows_in(room: u32) -> usize {
    ((room.saturating_sub(pad() * 2 + px(44)) / px(ROW)) as usize).min(SHOWN)
}

pub fn paint(fb: &mut PaintBuffer, city: &City, picked: usize) {
    let x = fb.width.saturating_sub(width() + margin());
    let y = margin() + px(270);
    // As many rows as fit above the time slider, at most SHOWN.
    let keys = super::keys::band(fb.width);
    let room = fb.height.saturating_sub(
        y + pad() * 2 + px(44) + margin() + super::slider::height(fb.width) + px(keys + 8),
    );
    let rows = ((room / px(ROW)) as usize).clamp(1, SHOWN);
    let hall = super::approvals::height(city, width());
    super::approvals::paint(fb, city, x, (y - px(10)).saturating_sub(hall));
    paint_at(fb, city, picked, (x, y), rows);
}

/// The mark at the head of a panel showing `shown` agents from the one at
/// `first`, of `total`: which of them are in view, so a list cut short by the
/// room says more agents follow. None when every agent is shown.
pub fn more(first: usize, shown: usize, total: usize) -> Option<String> {
    if shown >= total {
        return None;
    }
    Some(format!("{}-{} of {}", first + 1, first + shown, total))
}

/// The panel at `at`, with room for `rows` agents, the picked one among them.
pub fn paint_at(fb: &mut PaintBuffer, city: &City, picked: usize, (x, y): (u32, u32), rows: usize) {
    let rows = rows.max(1);
    let first = picked.saturating_sub(rows - 1);
    let shown = city.agents.len().saturating_sub(first).min(rows);
    glass(fb, x, y, width(), height(shown));
    fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, "Agents", ink(), body());
    if let Some(mark) = more(first, shown, city.agents.len()) {
        let mw = fb.measure_ttf(&mark, small()).max(0) as u32;
        let mx = (x + width()).saturating_sub(pad() + mw);
        fb.text_ttf(mx as i32, (y + pad()) as i32, &mark, muted(), small());
    }
    fb.text_ttf(
        (x + pad()) as i32,
        (y + pad() + px(18)) as i32,
        "Up, Down to pick  H halt or resume",
        muted(),
        small(),
    );
    if city.agents.is_empty() {
        fb.text_ttf(
            (x + pad()) as i32,
            (y + pad() + px(44)) as i32,
            "No agent has worked yet",
            muted(),
            small(),
        );
        return;
    }
    for (i, a) in city.agents.iter().enumerate().skip(first).take(shown) {
        let ry = y + pad() + px(44 + (i - first) as u32 * ROW);
        if i == picked {
            fb.fill_round(x + px(6), ry - px(3), width() - px(12), px(ROW - 2), px(6), select());
        }
        dot(fb, x + pad(), ry + px(4), nonos_city::render::palette::agent(a.id));
        let name = format!("agent {}", a.id);
        let after = fb.text_ttf((x + pad() + px(16)) as i32, ry as i32, &name, ink(), small());
        let st = state(a);
        let sw = fb.measure_ttf(st, small()).max(0) as u32;
        let right = (x + width() - pad() - sw) as i32;
        fb.text_ttf(right, ry as i32, st, muted(), small());
        let title = a.task.and_then(|t| city.tasks.get(&t)).map_or("", |t| t.title.as_str());
        let room = right - after - off(18);
        fb.text_ttf(after + off(8), ry as i32, fit(fb, title, room), muted(), small());
    }
}
