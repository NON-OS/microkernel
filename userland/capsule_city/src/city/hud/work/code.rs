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
//! The code being written, as the agent wrote it: the file the coder or the
//! tester answered with last, numbered, each new line marked green, words of
//! the language in the accent and comments quiet. While no file has come,
//! the words of the agent are shown as they are.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::steps::ROLE_NAMES;
use nonos_city::world::work::{Crew, Work};
use nonos_city::world::written::files;

use super::super::style::*;
use super::text::{fit, wrap};

const WORDS: [&str; 16] = [
    "def", "return", "import", "from", "class", "if", "elif", "else", "for", "in", "while",
    "assert", "not", "and", "or", "lambda",
];

/// Whose code is shown: the coder or the tester that spoke last, else the
/// coder, whose change the reviewer reads.
fn shown(work: &Work) -> Option<&Crew> {
    let speaker = work.speaker.and_then(|a| work.crew.get(&a)).filter(|c| matches!(c.role, 1 | 2));
    speaker.or_else(|| work.crew.values().find(|c| c.role == 1))
}

/// The rows of code at full size, and compact when full size pushes lines off.
const ROW: u32 = 26;
const ROW_SMALL: u32 = 19;

fn lines_of(work: &Work) -> u32 {
    shown(work).and_then(|c| files(&c.said).last().map(|f| f.lines.len() as u32)).unwrap_or(8)
}

/// The height the code needs inside `room`: every line, at full size when
/// it fits, else compact, leaving at least two lines of the story below.
pub fn height(work: &Work, room: u32) -> u32 {
    let n = lines_of(work);
    let most = room.saturating_sub(px(110)).max(room * 2 / 5);
    let full = px(48) + 2 * pad() + px(ROW) * n;
    let need = if full <= most { full } else { px(48) + 2 * pad() + px(ROW_SMALL) * n };
    need.clamp(room * 2 / 5, most)
}

pub fn paint(fb: &mut PaintBuffer, work: &Work, (x, y, w, h): (u32, u32, u32, u32)) {
    fb.fill_round(x, y, w, h, px(12), hud_roles().surface);
    fb.stroke_round(x, y, w, h, px(12), px(1), hud_roles().rule);
    let Some(c) = shown(work) else {
        fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, "No code written yet", muted(), body());
        return;
    };
    let role = ROLE_NAMES[usize::from(c.role.min(3))];
    let written = files(&c.said);
    let head_h = px(48);
    fb.fill_rect(x + px(1), y + head_h, w.saturating_sub(px(2)), px(1), hud_roles().rule);
    let cw = chip_filled(fb, x + pad(), y + px(12), role, accent());
    let tx = (x + pad() + cw + px(12)) as i32;
    let fit_full = h >= px(48) + 2 * pad() + px(ROW) * lines_of(work);
    let (size, row) = if fit_full { (body(), px(ROW)) } else { (small(), px(ROW_SMALL)) };
    let Some(file) = written.last() else {
        let say = if c.said.is_empty() { "Thinking" } else { "Answer" };
        fb.text_ttf(tx, (y + px(14)) as i32, say, ink(), size);
        let lines = wrap(fb, &c.said, w.saturating_sub(2 * pad()) as i32, size, 24);
        for (i, l) in lines.iter().enumerate() {
            let ly = y + head_h + pad() + i as u32 * row;
            fb.text_ttf((x + pad()) as i32, ly as i32, l, ink(), size);
        }
        return;
    };
    let state = if file.whole { "written" } else { "writing" };
    let title = format!("{}   {} lines, {state}", file.path, file.lines.len());
    let room = (x + w).saturating_sub(pad()) as i32 - tx;
    fb.text_ttf(tx, (y + px(14)) as i32, &fit(fb, &title, room, size), ink(), size);
    let fits = (h.saturating_sub(head_h + 2 * pad()) / row) as usize;
    let first = file.lines.len().saturating_sub(fits.max(1));
    let gutter = px(52);
    for (n, line) in file.lines.iter().enumerate().skip(first) {
        let ly = y + head_h + pad() + (n - first) as u32 * row;
        fb.fill_rect(x + px(1), ly - px(3), px(4), row - px(2), ok_ink());
        let num = format!("{}", n + 1);
        let nw = fb.measure_ttf_mono(&num, size).max(0) as u32;
        fb.text_ttf_mono((x + gutter - px(10) - nw) as i32, ly as i32, &num, muted(), size);
        code_line(fb, (x + gutter + px(6)) as i32, ly as i32, line, size);
    }
}

/// One line of code: a comment quiet, the words of the language in the
/// accent, the rest in ink.
fn code_line(fb: &mut PaintBuffer, mut cx: i32, y: i32, line: &str, size: f32) {
    if line.trim_start().starts_with('#') {
        fb.text_ttf_mono(cx, y, line, muted(), size);
        return;
    }
    let mut word = 0;
    for (i, ch) in line.char_indices().chain(core::iter::once((line.len(), ' '))) {
        if ch.is_alphanumeric() || ch == '_' {
            continue;
        }
        let w = &line[word..i];
        let tone = if WORDS.contains(&w) { accent() } else { ink() };
        cx = fb.text_ttf_mono(cx, y, w, tone, size);
        if i < line.len() {
            cx = fb.text_ttf_mono(cx, y, &line[i..i + ch.len_utf8()], ink(), size);
        }
        word = i + ch.len_utf8();
    }
}
