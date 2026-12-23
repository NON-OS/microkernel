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

//! The lines of the board and of the program list: where each one is, which
//! one a point is on, and how they are drawn. One geometry for all three.

use alloc::format;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::left;
use nonos_toolkit::widgets::Rect;

use super::head;
use super::row::{self, Line};
use super::sizes::Sizes;
use super::type_::{hairline, whole};
use crate::about::data::proofs::judge::guide::guide;
use crate::about::data::proofs::judge::step::{Step, CHAIN};
use crate::about::data::proofs::judge::text::short;
use crate::about::view::{Proofs, View, LIST_HEAD};

/// Over the facts, which are about now and not about the boot.
const NOW: &str = "This machine now";

/// The part of the pane the lines scroll in.
pub fn area(p: &Proofs, pane: &Rect, s: &Sizes) -> Rect {
    let head = head::height(p, pane, s).min(pane.h);
    Rect { x: pane.x, y: pane.y + head, w: pane.w, h: pane.h - head }
}

/// The top of line `i`, from the top of the first.
pub fn top(p: &Proofs, i: usize, s: &Sizes) -> u32 {
    let caption = match p.view {
        View::Board if i >= CHAIN.len() => s.caption_h,
        _ => 0,
    };
    i as u32 * s.row_h + caption
}

pub fn height(p: &Proofs, s: &Sizes) -> u32 {
    match p.list() {
        Some((len @ 1.., _)) => top(p, len - 1, s) + s.row_h + s.gap,
        _ => 0,
    }
}

/// The line under a point of the window.
pub fn at(p: &Proofs, pane: &Rect, s: &Sizes, (x, y): (i32, i32)) -> Option<usize> {
    let (a, (len, _)) = (area(p, pane, s), p.list()?);
    let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
    if x < a.x || x >= a.x + a.w || y < a.y || y >= a.y + a.h {
        return None;
    }
    let y = y - a.y + p.scroll;
    (0..len).find(|&i| (top(p, i, s)..top(p, i, s) + s.row_h).contains(&y))
}

/// The scroll that shows the chosen line whole, moving as little as it can.
pub fn reveal(p: &Proofs, pane: &Rect, s: &Sizes) -> u32 {
    let Some((_, i)) = p.list() else { return p.scroll };
    // The first line brings back what stands above it, the last its foot.
    let from = if i == 0 { 0 } else { top(p, i, s) };
    let (view, to) = (area(p, pane, s).h, top(p, i, s) + s.row_h);
    p.scroll.min(from).max(to.saturating_sub(view))
}

pub fn paint(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, s: &Sizes) {
    let a = area(p, pane, s);
    let mut fb = fb.sub(a.x, a.y, a.w, a.h);
    let lines = lines(p);
    if p.view == View::Board && !lines.is_empty() {
        let y = top(p, CHAIN.len(), s) as i32 - s.caption_h as i32 - p.scroll as i32;
        let y = y + (s.caption_h - s.value_h) as i32;
        if whole(&fb, y, s.value_h) {
            left(&mut fb, s.pad, y, NOW, roles().muted, s.value);
        }
    }
    let chosen = p.list().map(|(_, at)| at);
    for (i, line) in lines.iter().enumerate() {
        let y = top(p, i, s) as i32 - p.scroll as i32;
        if whole(&fb, y, s.row_h) {
            row::paint(&mut fb, y, a.w, line, chosen == Some(i), s);
            // None under the last of a group, and none beside the band.
            let next = lines.get(i + 1).is_some() && top(p, i + 1, s) == top(p, i, s) + s.row_h;
            if next && chosen != Some(i) && chosen != Some(i + 1) {
                hairline(&mut fb, y + s.row_h as i32, a.w - s.pad * 2, s);
            }
        }
    }
}

fn lines(p: &Proofs) -> Vec<Line> {
    match p.view {
        View::Programs => {
            let how = Line {
                label: "How they are checked".into(),
                value: Default::default(),
                word: "",
                state: None,
            };
            debug_assert_eq!(LIST_HEAD, 1);
            core::iter::once(how).chain(p.rows().iter().map(program)).collect()
        }
        _ => p.board.iter().flat_map(|b| b.steps().map(step)).collect(),
    }
}

fn step(s: &Step) -> Line {
    Line {
        label: guide(s.item).title.into(),
        value: s.result.clone(),
        word: s.word,
        state: Some(s.state),
    }
}

fn program(r: &crate::about::data::proofs::judge::programs::Row) -> Line {
    let value = match &r.measurement {
        Some(m) => short(m),
        None => format!("pid {}", r.pid),
    };
    Line { label: r.name.clone(), value, word: r.word, state: Some(r.state) }
}
