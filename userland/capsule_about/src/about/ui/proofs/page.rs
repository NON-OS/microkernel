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

//! The page of one line: its name, its state, and the reasons under it, a
//! label on the left and what it says on the right.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{left, mono_left, mono_width};
use nonos_toolkit::widgets::Rect;

use super::ink;
use super::row::mark;
use super::sizes::Sizes;
use super::type_::{prose, prose_height, title, title_height, whole};
use crate::about::view::{Block, Page, Proofs};

/// The label column, as a part of the text width.
const LABEL_PART: f32 = 0.25;
/// Digits of a hash on one line: all of them, or half.
const HALF: usize = 32;
/// A run of digits measured whole, as one alone is rounded to a pixel.
const RUN: &str = "0000000000000000000000000000000000000000000000000000000000000000";

struct Columns {
    x: u32,
    w: u32,
    label_w: u32,
}

fn columns(pane: &Rect, s: &Sizes) -> Columns {
    let w = pane.w.saturating_sub(s.pad * 2);
    Columns { x: s.pad, w, label_w: (w as f32 * LABEL_PART) as u32 }
}

pub fn height(p: &Proofs, pane: &Rect, s: &Sizes) -> u32 {
    p.page().map_or(0, |page| lay(None, &page, pane, 0, s))
}

pub fn paint(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, s: &Sizes) {
    let Some(page) = p.page() else {
        let gone = "This program is no longer in the list.";
        left(fb, pane.x + s.pad, (pane.y + s.pad) as i32, gone, roles().text_2, s.lead);
        return;
    };
    let mut fb = fb.sub(pane.x, pane.y, pane.w, pane.h);
    lay(Some(&mut fb), &page, pane, p.scroll, s);
}

/// Walks the page once, drawing when there is a buffer, and returns its
/// height: the extent and the drawing can not disagree.
fn lay(fb: Option<&mut PaintBuffer>, page: &Page, pane: &Rect, scroll: u32, s: &Sizes) -> u32 {
    let c = columns(pane, s);
    let r = roles();
    let title_px = s.title * 0.9;
    let set = (s.lead, s.lead_h);
    let mut y = s.top;
    let state_y = y + title_height(&page.title, c.w, title_px) + s.gap / 2;
    let word_h = line_height(s.label).max(1) as u32;
    let reason_y = state_y + word_h + s.gap;
    let blocks_y = reason_y + prose_height(&page.reason, c.w, set) + s.gap * 2;
    let mut fb = fb;
    if let Some(fb) = fb.as_deref_mut() {
        let up = |v: u32| v as i32 - scroll as i32;
        title(fb, (c.x, up(y), c.w), &page.title, r.text, title_px);
        let square = up(state_y) + (word_h.saturating_sub(s.mark) / 2) as i32;
        mark(fb, (c.x, square), page.state, (ink::of(page.state), r.bg), s);
        left(fb, c.x + s.mark + s.gap, up(state_y), page.word, ink::of(page.state), s.label);
        prose(fb, (c.x, up(reason_y), c.w), &page.reason, r.text, set);
    }
    y = blocks_y;
    for b in &page.blocks {
        y += block(fb.as_deref_mut(), b, &c, y as i32 - scroll as i32, s) + s.gap;
    }
    y + s.pad / 2
}

fn block(fb: Option<&mut PaintBuffer>, b: &Block, c: &Columns, y: i32, s: &Sizes) -> u32 {
    let (x, w) = (c.x + c.label_w, c.w - c.label_w);
    let set = (s.lead, s.lead_h);
    let (label, mono) = match b {
        Block::Text(l, _) => (*l, None),
        Block::Value(l, v) => (*l, Some(v)),
        Block::Command(v) => ("", Some(v)),
    };
    let label_h = prose_height(label, c.label_w.saturating_sub(s.gap), set);
    let body_h = match (b, mono) {
        (Block::Text(_, t), _) => prose_height(t, w, set),
        (_, Some(v)) => cut(v, w, s).count() as u32 * s.value_h,
        _ => 0,
    };
    let Some(fb) = fb else { return label_h.max(body_h) };
    let r = roles();
    prose(fb, (c.x, y, c.label_w.saturating_sub(s.gap)), label, r.muted, set);
    if let Block::Text(_, t) = b {
        prose(fb, (x, y, w), t, r.text_2, set);
    }
    for (i, line) in mono.into_iter().flat_map(|v| cut(v, w, s)).enumerate() {
        let y = y + (i as u32 * s.value_h) as i32;
        if whole(fb, y, s.value_h) {
            mono_left(fb, x, y, line, r.text, s.value);
        }
    }
    label_h.max(body_h)
}

/// A value in lines that fit: whole, a hash in halves so two copies line up,
/// anything else at its spaces.
pub fn cut<'a>(v: &'a str, w: u32, s: &Sizes) -> impl Iterator<Item = &'a str> {
    let run = mono_width(RUN, s.value).max(1);
    let fit = (w as usize * RUN.len() / run as usize).max(8);
    let hash = v.len() == HALF * 2 || v.len() == HALF * 4;
    let step = if hash && fit < v.len() && fit >= HALF { HALF } else { fit };
    let mut rest = v;
    core::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut end = step.min(rest.len());
        if end < rest.len() && !hash {
            end = rest[..end].rfind(' ').map_or(end, |at| at + 1);
        }
        let (line, next) = rest.split_at(end);
        rest = next;
        Some(line.trim_end())
    })
}
