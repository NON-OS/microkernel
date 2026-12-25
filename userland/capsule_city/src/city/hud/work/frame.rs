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
//! Where the parts do not fit so, at a large text size in a small window,
//! they are laid one under another under the city card, as wide as the
//! window, and what has no room gives way to further pages, turned by Page
//! Down and Page Up as the other modes' panels are (hud/room.rs).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::caption;
use nonos_city::City;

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

/// The least width the goal beside the city card, and the code between the
/// agents and the tests, are laid at, logical.
const HEAD_LEAST: u32 = 360;
const CODE_LEAST: u32 = 240;

/// The least height a page gives the code and what happened, or the tests.
const PANE_LEAST: u32 = 200;

/// The top of the time slider, which sits over the keys.
fn slider_top(w: u32, h: u32) -> u32 {
    let keys = super::super::keys::band(w);
    h.saturating_sub(margin() + super::super::slider::height(w) + px(keys))
}

/// Whether every part fits where it always stands: the goal beside the city
/// card, the four agents, the code and the tests side by side.
pub fn fits(fb: &PaintBuffer) -> bool {
    let (w, h) = (fb.width, fb.height);
    let gap = px(12);
    let left = margin() + super::super::top::width(w) + gap;
    let inner = w.saturating_sub(2 * margin());
    let main_y = margin() + px(HEAD_H) + gap + px(STEPS_H) + gap;
    let caption_y = slider_top(w, h).saturating_sub(gap + px(CAPTION_H));
    let main_h = caption_y.saturating_sub(main_y + gap);
    let code_w = inner.saturating_sub(px(CREW_W) + px(CHECKS_W) + 2 * gap);
    w.saturating_sub(left + margin()) >= px(HEAD_LEAST)
        && main_h >= cards::least(4)
        && code_w >= px(CODE_LEAST)
}

pub fn paint(fb: &mut PaintBuffer, city: &City, replaying: bool, page: i32) {
    if fits(fb) {
        usual(fb, city, replaying);
    } else {
        paged(fb, city, replaying, page);
    }
}

fn usual(fb: &mut PaintBuffer, city: &City, replaying: bool) {
    let (w, h) = (fb.width, fb.height);
    fb.fill_rect(0, 0, w, h, hud_roles().ground);
    let gap = px(12);
    let left = margin() + super::super::top::width(w) + gap;
    head(fb, city, (left, margin(), w.saturating_sub(left + margin())), replaying);
    let steps_y = margin() + px(HEAD_H) + gap;
    let inner = w.saturating_sub(2 * margin());
    let steps = nonos_city::world::steps::steps(&city.work);
    pipeline::paint(fb, &steps, (margin(), steps_y, inner, px(STEPS_H)));
    let caption_y = slider_top(w, h).saturating_sub(gap + px(CAPTION_H));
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

/// The goal of the run, on at most `max` lines `w` wide.
fn goal_lines(fb: &PaintBuffer, city: &City, w: u32, max: usize) -> Vec<String> {
    let goal = city.work.goal.as_ref().map_or("Waiting for a goal", |g| g.text.as_str());
    let room = w.saturating_sub(2 * pad()) as i32;
    wrap(fb, &format!("Task: {goal}"), room, body(), max)
}

/// The height of the head with `lines` lines of the goal; the usual layout
/// keeps room for two.
fn head_h(lines: usize) -> u32 {
    px(38 + 24 * lines.max(1) as u32 + 6)
}

/// As many lines as any goal is wrapped to on a page.
const GOAL_LINES: usize = 64;

fn head(fb: &mut PaintBuffer, city: &City, (x, y, w): (u32, u32, u32), replaying: bool) {
    let lines = goal_lines(fb, city, w, 2);
    head_lines(fb, city, (x, y, w), replaying, (&lines, 0), head_h(2));
}

/// The head showing `lines` of the goal, the first of them line `from` of
/// it: the label and the chips over its first line, "continued" over the
/// rest.
fn head_lines(
    fb: &mut PaintBuffer,
    city: &City,
    (x, y, w): (u32, u32, u32),
    replaying: bool,
    (lines, from): (&[String], usize),
    height: u32,
) {
    glass(fb, x, y, w, height);
    if from > 0 {
        let label = "THE TASK, CONTINUED";
        fb.text_ttf((x + pad()) as i32, (y + px(12)) as i32, label, accent(), small());
        for (i, line) in lines.iter().enumerate() {
            fb.text_ttf(
                (x + pad()) as i32,
                (y + px(38 + 24 * i as u32)) as i32,
                line,
                ink(),
                body(),
            );
        }
        return;
    }
    let work = &city.work;
    let label =
        if replaying { "AGENTS AT WORK, REPLAY OF A RECORDED RUN" } else { "AGENTS AT WORK" };
    fb.text_ttf((x + pad()) as i32, (y + px(12)) as i32, label, accent(), small());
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
    for (i, line) in lines.iter().enumerate() {
        fb.text_ttf((x + pad()) as i32, (y + px(38 + 24 * i as u32)) as i32, line, ink(), body());
    }
}

fn caption_bar(fb: &mut PaintBuffer, city: &City, (x, y, w, h): (u32, u32, u32, u32)) {
    fb.fill_round(x, y, w, h, px(10), hud_roles().raised);
    fb.stroke_round(x, y, w, h, px(10), scale_hair(), accent());
    let say = caption(&city.work);
    let say = fit(fb, &say, w.saturating_sub(2 * pad()) as i32, title());
    let tw = fb.measure_ttf(&say, title()).max(0) as u32;
    let ty = y + h.saturating_sub(px(28)) / 2;
    fb.text_ttf((x + w.saturating_sub(tw) / 2) as i32, ty as i32, &say, ink(), title());
}

fn scale_hair() -> u32 {
    nonos_toolkit::design::scale::scale().hair()
}

/// A part of the view as the pages lay it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The lines `from..to` of the goal, under the chips when from is 0.
    Head(usize, usize),
    /// The rows `from..to` of the steps.
    Steps(u32, u32),
    Caption,
    Agents(u8, u8),
    Code,
    Tests,
}

impl Part {
    /// What the foot of a page calls it.
    pub fn name(self) -> &'static str {
        match self {
            Part::Head(..) => "the task",
            Part::Steps(..) => "the steps",
            Part::Caption => "what is happening",
            Part::Agents(..) => "the agents",
            Part::Code => "the code",
            Part::Tests => "the tests",
        }
    }
}

/// One page: each part shown, its top and its height, across the window.
pub type Page = Vec<(Part, u32, u32)>;

/// The sentence of what is happening, on as many lines as the width takes.
fn caption_lines(fb: &PaintBuffer, city: &City, w: u32) -> Vec<String> {
    let room = w.saturating_sub(2 * pad()) as i32;
    wrap(fb, &caption(&city.work), room, title(), 6)
}

fn caption_h(lines: usize) -> u32 {
    px(20) + px(28) * lines.max(1) as u32
}

/// The foot of a page: a pill saying what the next page holds.
fn note_h() -> u32 {
    pill_h() + px(8)
}

/// Where the parts of a page end: over the pill at its foot.
pub fn bottom(w: u32, h: u32) -> u32 {
    slider_top(w, h).saturating_sub(px(12) + note_h())
}

/// The pages of the view where its parts do not fit where they stand: each
/// takes, in order, every part there is room for, the first under the city
/// card and the rest from the top; the goal gives way between its lines and
/// the agents between their cards, and every part is on a page.
pub fn pages(fb: &PaintBuffer, city: &City) -> Vec<Page> {
    let (w, h) = (fb.width, fb.height);
    let gap = px(12);
    let inner = w.saturating_sub(2 * margin());
    let top = margin() + super::super::top::height(w) + gap;
    let bottom = bottom(w, h);
    let caption = caption_h(caption_lines(fb, city, inner).len());
    let goal = goal_lines(fb, city, inner, GOAL_LINES).len();
    let mut waiting = alloc::vec![
        Part::Head(0, goal),
        Part::Steps(0, pipeline::rows(fb, inner)),
        Part::Caption,
        Part::Agents(0, 4),
        Part::Code,
        Part::Tests,
    ];
    let mut pages: Vec<Page> = Vec::new();
    while !waiting.is_empty() {
        let mut page: Page = Vec::new();
        let mut next = Vec::new();
        let mut y = if pages.is_empty() { top } else { margin() };
        for part in waiting {
            let room = bottom.saturating_sub(y);
            // A part is laid on a page too short for it only where the page
            // is otherwise empty, and never on the first, where the modes
            // stand: there it waits for the next.
            let first = page.is_empty() && !pages.is_empty();
            let fixed = match part {
                Part::Caption => Some(caption),
                _ => None,
            };
            let placed = match part {
                _ if !next.is_empty() => None,
                Part::Head(from, to) => {
                    let n = (1..=to - from).rev().find(|&n| head_h(n) <= room);
                    let n = n.or(first.then_some(1));
                    if let Some(n) = n.filter(|&n| n < to - from) {
                        next.push(Part::Head(from + n, to));
                    }
                    n.map(|n| (Part::Head(from, from + n), head_h(n)))
                }
                Part::Steps(from, to) => {
                    let fit = |n: u32| pipeline::rows_h(n, px(STEPS_H)) <= room;
                    let n = (1..=to - from).rev().find(|&n| fit(n));
                    let n = n.or(first.then_some(1));
                    if let Some(n) = n.filter(|&n| n < to - from) {
                        next.push(Part::Steps(from + n, to));
                    }
                    n.map(|n| (Part::Steps(from, from + n), pipeline::rows_h(n, px(STEPS_H))))
                }
                Part::Agents(from, to) => {
                    let n = (1..=to - from).rev().find(|&n| cards::least(n) <= room);
                    let n = n.or(first.then_some(1));
                    if let Some(n) = n.filter(|&n| n < to - from) {
                        next.push(Part::Agents(from + n, to));
                    }
                    n.map(|n| (Part::Agents(from, from + n), cards::least(n)))
                }
                // A pane takes the rest of its page, however short, when it
                // stands first on it; else only where it has its least.
                Part::Code | Part::Tests => {
                    (first || room >= px(PANE_LEAST)).then_some((part, room))
                }
                _ => fixed.filter(|&f| first || f <= room).map(|f| (part, f)),
            };
            match placed {
                Some((shown, height)) => {
                    page.push((shown, y, height));
                    y += height + gap;
                }
                None => next.push(part),
            }
        }
        pages.push(page);
        waiting = next;
    }
    pages
}

/// The pill at the foot of page `at`, saying what the next one holds.
pub fn note(fb: &PaintBuffer, pages: &[Page], at: usize) -> String {
    let next = &pages[(at + 1) % pages.len()];
    let mut names: Vec<&str> = Vec::new();
    for (part, ..) in next {
        if !names.contains(&part.name()) {
            names.push(part.name());
        }
    }
    let head = format!("Page {} of {}. Page Down shows ", at + 1, pages.len());
    let full = format!("{head}{}", names.join(", "));
    let room = fb.width.saturating_sub(2 * margin() + px(20)) as i32;
    if fb.measure_ttf(&full, small()) <= room {
        full
    } else {
        format!("{head}the next")
    }
}

fn paged(fb: &mut PaintBuffer, city: &City, replaying: bool, page: i32) {
    let (w, h) = (fb.width, fb.height);
    fb.fill_rect(0, 0, w, h, hud_roles().ground);
    let gap = px(12);
    let inner = w.saturating_sub(2 * margin());
    let steps = nonos_city::world::steps::steps(&city.work);
    let pages = pages(fb, city);
    let at = page.rem_euclid(pages.len() as i32) as usize;
    if at == 0 {
        super::super::top::paint(fb, crate::city::mode::Mode::Work);
    }
    for &(part, y, height) in &pages[at] {
        let r = (margin(), y, inner, height);
        match part {
            Part::Head(from, to) => {
                let lines = goal_lines(fb, city, inner, GOAL_LINES);
                let shown = &lines[from..to.min(lines.len())];
                head_lines(fb, city, (margin(), y, inner), replaying, (shown, from), height);
            }
            Part::Steps(from, to) => pipeline::paint_rows(fb, &steps, r, from..to),

            Part::Caption => caption_lines_bar(fb, city, r),
            Part::Agents(from, to) => cards::paint_roles(fb, &city.work, &steps, r, from..to),
            Part::Code => {
                let code_h = code::height(&city.work, height);
                code::paint(fb, &city.work, (margin(), y, inner, code_h));
                let story =
                    (margin(), y + code_h + gap, inner, height.saturating_sub(code_h + gap));
                story::paint(fb, &city.work, story);
            }
            Part::Tests => checks::paint(fb, &city.work, r),
        }
    }
    if pages.len() > 1 {
        let y = slider_top(w, h).saturating_sub(gap + note_h()) + px(4);
        let text = note(fb, &pages, at);
        chip(fb, margin(), y, &text, false);
    }
}

/// The sentence of what is happening, on all the lines it takes.
fn caption_lines_bar(fb: &mut PaintBuffer, city: &City, (x, y, w, h): (u32, u32, u32, u32)) {
    fb.fill_round(x, y, w, h, px(10), hud_roles().raised);
    fb.stroke_round(x, y, w, h, px(10), scale_hair(), accent());
    for (i, line) in caption_lines(fb, city, w).iter().enumerate() {
        let tw = fb.measure_ttf(line, title()).max(0) as u32;
        let ty = y + px(10) + px(28) * i as u32;
        fb.text_ttf((x + w.saturating_sub(tw) / 2) as i32, ty as i32, line, ink(), title());
    }
}
