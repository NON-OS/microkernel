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

//! Room for the display at the size of the window and of the text. The
//! panels sit where they always have while their words fit there apart. When
//! they do not, at a large text size in a small window, they are laid from the
//! top in two columns, the modes first, and what has no room gives way to the
//! next page: Page Down and Page Up turn the pages, and the foot of each page
//! says what the next one holds. A list gives way between its rows, never in
//! the middle of a word.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;

use super::layout::Rect;
use super::state::Hud;
use super::style::*;
use super::{agents, keys, layout, legend, numbers, slider, street, top};
use crate::city::mode::Mode;

/// A panel of the display, or the rows of it a page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Modes,
    Banner,
    Legend(usize, usize),
    Spectate,
    Street,
    Agents(usize),
    Hall,
    Numbers(usize, usize),
}

impl Part {
    /// What the foot of a page calls it.
    pub fn name(self) -> &'static str {
        match self {
            Part::Modes => "the modes",
            Part::Banner => "the recording",
            Part::Legend(..) => "the legend",
            Part::Spectate => "Spectate",
            Part::Street => "the street",
            Part::Agents(_) => "the agents",
            Part::Hall => "the hall",
            Part::Numbers(..) => "the numbers",
        }
    }

    /// Whether the right column is where it belongs.
    fn right(self) -> bool {
        matches!(self, Part::Agents(_) | Part::Hall | Part::Numbers(..))
    }
}

/// One page: each part shown and where.
pub type Page = Vec<(Part, Rect)>;

/// Where the panels stand on the time slider, the space under the panels.
pub fn floor(width: u32, height: u32) -> u32 {
    height.saturating_sub(margin() + slider::height(width) + px(keys::band(width) + 8))
}

/// The panels of the display, each whole, in the order a page lays them.
pub fn parts(city: &City, hud: &Hud) -> Vec<Part> {
    let mut out = alloc::vec![Part::Modes];
    if hud.replaying.is_some() {
        out.push(Part::Banner);
    }
    if hud.legend {
        out.push(Part::Legend(0, legend::LINES.len()));
    }
    match hud.mode {
        Mode::Command => {
            out.push(Part::Agents(city.agents.len().max(1)));
            out.push(Part::Hall);
        }
        Mode::Spectate => out.push(Part::Spectate),
        Mode::Street => out.push(Part::Street),
        Mode::Work | Mode::Watch => {}
    }
    out.push(Part::Numbers(0, numbers::ROWS));
    out
}

/// The width and height of a part.
fn size(fb: &PaintBuffer, city: &City, hud: &Hud, part: Part) -> (u32, u32) {
    match part {
        Part::Modes => (top::width(fb.width), top::height(fb.width)),
        Part::Banner => {
            let name = hud.replaying.as_deref().unwrap_or("");
            let r = layout::banner(fb, name);
            (r.2, r.3)
        }
        Part::Legend(from, to) => (legend::width(), legend::height(to - from)),
        Part::Spectate => {
            let r = layout::spectate(fb.width, false);
            (r.2, r.3)
        }
        Part::Street => {
            let r = layout::street(fb.width, false, street::reaches(city, hud));
            (r.2, r.3)
        }
        Part::Agents(rows) => (agents::width(), agents::height(rows)),
        Part::Hall => (agents::width(), super::approvals::height(city, agents::width())),
        Part::Numbers(from, to) => (numbers::width(), numbers::height(to - from)),
    }
}

fn meets(a: Rect, b: Rect) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// Where the words of each panel stand in the usual layout.
fn usual(fb: &PaintBuffer, city: &City, hud: &Hud) -> Vec<Rect> {
    let (w, h) = (fb.width, fb.height);
    let replaying = hud.replaying.is_some();
    let mut out =
        alloc::vec![(margin(), margin(), top::words_end(fb) - margin(), top::height(fb.width))];
    if let (Some(name), false) = (&hud.replaying, hud.mode == Mode::Work) {
        out.push(layout::banner(fb, name));
    }
    if hud.mode != Mode::Work {
        out.push((
            w.saturating_sub(numbers::width() + margin()),
            margin(),
            numbers::width(),
            numbers::height(numbers::ROWS),
        ));
    }
    match hud.mode {
        Mode::Command => {
            let x = w.saturating_sub(agents::width() + margin());
            let y = margin() + px(270);
            let room = floor(w, h).saturating_sub(y);
            out.push((x, y - px(70), agents::width(), px(60)));
            out.push((x, y, agents::width(), agents::height(agents::rows_in(room).max(1))));
        }
        Mode::Spectate => out.push(layout::spectate(w, replaying)),
        Mode::Street => out.push(layout::street(w, replaying, street::reaches(city, hud))),
        Mode::Work | Mode::Watch => {}
    }
    if hud.legend {
        let lh = legend::height(legend::LINES.len());
        let y =
            h.saturating_sub(lh + margin() + px(keys::band(w) + 12) + slider::height(w) + px(8));
        out.push((margin(), y, legend::width(), lh));
    }
    out
}

/// Whether the panels fit where they always stand: each on the screen and
/// over the slider, and no two of them with their words on one another.
pub fn fits_usual(fb: &PaintBuffer, city: &City, hud: &Hud) -> bool {
    if hud.mode == Mode::Work {
        return true;
    }
    let rects = usual(fb, city, hud);
    let bottom = floor(fb.width, fb.height);
    let inside = |r: &Rect| {
        r.0 + r.2 <= fb.width.saturating_sub(margin()) && r.1 >= margin() && r.1 + r.3 <= bottom
    };
    rects.iter().all(inside)
        && rects.iter().enumerate().all(|(i, a)| rects[i + 1..].iter().all(|b| !meets(*a, *b)))
}

/// The foot of a page: a pill saying what the next page holds.
fn note_h() -> u32 {
    pill_h() + px(8)
}

/// Where a part `w` by `h` would stand on its side of `page`: under every
/// panel already in the columns it spans.
fn spot(fb: &PaintBuffer, page: &Page, w: u32, h: u32, right: bool) -> Rect {
    let x = if right { fb.width.saturating_sub(w + margin()) } else { margin() };
    let gap = px(8);
    let y = page
        .iter()
        .filter(|(_, r)| r.0 < x + w + gap && x < r.0 + r.2 + gap)
        .map(|(_, r)| r.1 + r.3 + px(8))
        .max()
        .unwrap_or(margin());
    (x, y, w, h)
}

/// The pages of the display when its panels do not all fit where they stand:
/// each page takes, in order, every part there is room for, and what has none
/// waits for the next, so every panel is on a page, whole or in its rows.
pub fn pages(fb: &PaintBuffer, city: &City, hud: &Hud) -> Vec<Page> {
    let bottom = floor(fb.width, fb.height).saturating_sub(note_h());
    let mut waiting: Vec<Part> = parts(city, hud);
    let mut pages = Vec::new();
    while !waiting.is_empty() {
        let mut page: Page = Vec::new();
        let mut next = Vec::new();
        for part in waiting {
            let first = page.is_empty();
            match place(fb, city, hud, &page, part, bottom, first) {
                Placed::Whole(r) => page.push((part, r)),
                Placed::Shrunk(shown, r) => page.push((shown, r)),
                Placed::Part(shown, r, rest) => {
                    page.push((shown, r));
                    next.push(rest);
                }
                Placed::None => next.push(part),
            }
        }
        pages.push(page);
        waiting = next;
    }
    pages
}

/// The fewest rows a list is cut to, but on a page of its own: a list of one
/// row under a panel says little.
const FEWEST: usize = 3;

enum Placed {
    Whole(Rect),
    /// Fewer rows of a list that shows a window of its rows, the rest unshown
    /// but reached by moving the pick (the agents).
    Shrunk(Part, Rect),
    Part(Part, Rect, Part),
    None,
}

/// `part` on `page`, whole if it fits on its side or the other, else the
/// rows of it that do, else none; on an empty page the part is shown in any
/// case, as much of it as the window holds.
fn place(
    fb: &PaintBuffer,
    city: &City,
    hud: &Hud,
    page: &Page,
    part: Part,
    bottom: u32,
    first: bool,
) -> Placed {
    let (w, h) = size(fb, city, hud, part);
    let fits = |r: &Rect| r.1 + r.3 <= bottom && r.0 + r.2 <= fb.width;
    let sides = [part.right(), !part.right()];
    for right in sides {
        let r = spot(fb, page, w, h, right);
        if fits(&r) {
            return Placed::Whole(r);
        }
    }
    for right in sides {
        let r = spot(fb, page, w, h, right);
        let room = bottom.saturating_sub(r.1);
        let least = |rows: usize| if first { 1 } else { FEWEST.min(rows) };
        let fit = |rows: usize, height: fn(usize) -> u32| {
            (least(rows)..=rows).rev().find(|&n| height(n) <= room)
        };
        match part {
            Part::Numbers(from, to) => {
                if let Some(n) = fit(to - from, numbers::height).filter(|&n| n < to - from) {
                    let r = (r.0, r.1, w, numbers::height(n));
                    return Placed::Part(
                        Part::Numbers(from, from + n),
                        r,
                        Part::Numbers(from + n, to),
                    );
                }
            }
            Part::Legend(from, to) => {
                if let Some(n) = fit(to - from, legend::height).filter(|&n| n < to - from) {
                    let r = (r.0, r.1, w, legend::height(n));
                    return Placed::Part(
                        Part::Legend(from, from + n),
                        r,
                        Part::Legend(from + n, to),
                    );
                }
            }
            Part::Agents(_) => {
                let rows = agents::rows_in(room);
                if rows >= least(city.agents.len().max(1)) {
                    return Placed::Shrunk(Part::Agents(rows), (r.0, r.1, w, agents::height(rows)));
                }
            }
            _ => {}
        }
    }
    if first {
        return Placed::Whole((margin(), margin(), w, h));
    }
    Placed::None
}

/// The pill at the foot of page `at` of `pages`, saying what the next holds.
pub fn note(fb: &PaintBuffer, pages: &[Page], at: usize) -> String {
    let next = &pages[(at + 1) % pages.len()];
    let mut names: Vec<&str> = Vec::new();
    for (part, _) in next {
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

/// The page shown, and the pill at its foot.
pub fn paint(fb: &mut PaintBuffer, city: &City, hud: &Hud, stats: &nonos_city::Stats) {
    let pages = pages(fb, city, hud);
    let at = (hud.page.rem_euclid(pages.len() as i32)) as usize;
    for &(part, r) in &pages[at] {
        match part {
            Part::Modes => top::paint(fb, hud.mode),
            Part::Banner => {
                super::recordings::banner_at(fb, hud.replaying.as_deref().unwrap_or(""), r)
            }
            Part::Legend(from, to) => legend::paint_lines(fb, (r.0, r.1), from..to),
            Part::Spectate => super::spectate::paint_at(fb, city, r),
            Part::Street => street::paint_at(fb, city, hud, r),
            Part::Agents(rows) => agents::paint_at(fb, city, hud.picked, (r.0, r.1), rows),
            Part::Hall => super::approvals::paint(fb, city, r.0, r.1),
            Part::Numbers(from, to) => numbers::paint_rows(fb, stats, (r.0, r.1), from..to),
        }
    }
    if pages.len() > 1 {
        let y = floor(fb.width, fb.height).saturating_sub(note_h()) + px(4);
        let text = note(fb, &pages, at);
        chip(fb, margin(), y, &text, false);
    }
}
