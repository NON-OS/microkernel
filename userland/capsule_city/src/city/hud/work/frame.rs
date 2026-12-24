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
//! Where each part of the view goes, the goal across the top beside the
//! city card, and the sentence of what is happening above the time slider.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::caption;
use nonos_city::City;
use nonos_toolkit::design::roles::INK as R;

use super::super::style::*;
use super::text::{fit, secs, wrap};
use super::{cards, checks, code, pipeline, story};

/// The heights of the header, the steps and the caption, and the widths of
/// the agent column and the tests column, logical.
const HEAD_H: u32 = 92;
const STEPS_H: u32 = 64;
const CAPTION_H: u32 = 48;
const CREW_W: u32 = 300;
const CHECKS_W: u32 = 440;

pub fn paint(fb: &mut PaintBuffer, city: &City, replaying: bool) {
    let (w, h) = (fb.width, fb.height);
    fb.fill_rect(0, 0, w, h, R.ground);
    let gap = px(12);
    let left = margin() + super::super::top::width() + gap;
    head(fb, city, (left, margin(), w.saturating_sub(left + margin())), replaying);
    let steps_y = margin() + px(HEAD_H) + gap;
    let inner = w.saturating_sub(2 * margin());
    let steps = nonos_city::world::steps::steps(&city.work);
    pipeline::paint(fb, &steps, (margin(), steps_y, inner, px(STEPS_H)));
    let keys = super::super::keys::band(w);
    let slider_top = h.saturating_sub(margin() + super::super::slider::height() + px(keys));
    let caption_y = slider_top.saturating_sub(gap + px(CAPTION_H));
    caption_bar(fb, city, (margin(), caption_y, inner, px(CAPTION_H)));
    let main_y = steps_y + px(STEPS_H) + gap;
    let main_h = caption_y.saturating_sub(main_y + gap);
    let (crew_w, checks_w) = (px(CREW_W), px(CHECKS_W));
    cards::paint(fb, &city.work, &steps, (margin(), main_y, crew_w, main_h));
    let code_x = margin() + crew_w + gap;
    let code_w = inner.saturating_sub(crew_w + checks_w + 2 * gap);
    let code_h = code::height(&city.work, main_h);
    code::paint(fb, &city.work, (code_x, main_y, code_w, code_h));
    let story_y = main_y + code_h + gap;
    story::paint(fb, &city.work, (code_x, story_y, code_w, main_h.saturating_sub(code_h + gap)));
    checks::paint(fb, &city.work, (code_x + code_w + gap, main_y, checks_w, main_h));
}

fn head(fb: &mut PaintBuffer, city: &City, (x, y, w): (u32, u32, u32), replaying: bool) {
    glass(fb, x, y, w, px(HEAD_H));
    let work = &city.work;
    let label =
        if replaying { "AGENTS AT WORK, REPLAY OF A RECORDED RUN" } else { "AGENTS AT WORK" };
    fb.text_ttf((x + pad()) as i32, (y + px(12)) as i32, label, ACCENT, small());
    let (tokens, wall) = work.spend.values().fold((0, 0), |a, s| (a.0 + s.tokens, a.1 + s.wall_ms));
    let model = work.crew.values().next().map(|c| {
        let engine = if c.engine == 1 { "Tide" } else { "llama.cpp" };
        format!("{} on {engine}", c.name)
    });
    let chips = [model.unwrap_or_default(), format!("{tokens} tokens"), secs(wall)];
    let mut cx = (x + w).saturating_sub(pad());
    for c in chips.iter().rev().filter(|c| !c.is_empty()) {
        let cw = fb.measure_ttf(c, small()).max(0) as u32 + px(20);
        cx = cx.saturating_sub(cw);
        chip(fb, cx, y + px(10), c, false);
        cx = cx.saturating_sub(px(8));
    }
    let goal = work.goal.as_ref().map_or("Waiting for a goal", |g| g.text.as_str());
    let room = w.saturating_sub(2 * pad()) as i32;
    for (i, line) in wrap(fb, &format!("Task: {goal}"), room, body(), 2).iter().enumerate() {
        fb.text_ttf((x + pad()) as i32, (y + px(38 + 24 * i as u32)) as i32, line, INK, body());
    }
}

fn caption_bar(fb: &mut PaintBuffer, city: &City, (x, y, w, h): (u32, u32, u32, u32)) {
    fb.fill_round(x, y, w, h, px(10), R.raised);
    fb.stroke_round(x, y, w, h, px(10), scale_hair(), ACCENT);
    let say = caption(&city.work);
    let say = fit(fb, &say, w.saturating_sub(2 * pad()) as i32, title());
    let tw = fb.measure_ttf(&say, title()).max(0) as u32;
    let ty = y + h.saturating_sub(px(28)) / 2;
    fb.text_ttf((x + w.saturating_sub(tw) / 2) as i32, ty as i32, &say, INK, title());
}

fn scale_hair() -> u32 {
    nonos_toolkit::design::scale::scale().hair()
}
