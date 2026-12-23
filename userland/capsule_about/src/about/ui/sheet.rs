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

//! A section as a page of lines: a large title, then a label on the left and
//! its value on the right, a thin line between two of them.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{centre_top, left, mono_left, mono_width, right, wrap};
use nonos_toolkit::widgets::Rect;

use super::proofs::ink;
use super::proofs::sizes::Sizes;
use super::proofs::type_::{hairline, prose, prose_height, title, title_height, whole};
use crate::about::data::proofs::judge::state::State;
use crate::about::sheet::{Group, Kind, Row, Sheet};

/// The part of a line a value may take before it goes on below.
const VALUE_PART: f32 = 0.62;

pub fn height(sheet: &Sheet, pane: &Rect, s: &Sizes) -> u32 {
    lay(None, sheet, pane, 0, s)
}

pub fn paint(fb: &mut PaintBuffer, sheet: &Sheet, pane: &Rect, scroll: u32, s: &Sizes) {
    let mut fb = fb.sub(pane.x, pane.y, pane.w, pane.h);
    lay(Some(&mut fb), sheet, pane, scroll, s);
}

/// Walks the sheet once, drawing when there is a buffer, and returns its
/// height: the extent and the drawing can not disagree.
fn lay(fb: Option<&mut PaintBuffer>, sheet: &Sheet, pane: &Rect, scroll: u32, s: &Sizes) -> u32 {
    let mut fb = fb;
    let w = pane.w.saturating_sub(s.pad * 2);
    let up = |y: u32| y as i32 - scroll as i32;
    let set = (s.lead, s.lead_h);
    let note_y = s.top + title_height(sheet.title, w, s.title) + s.gap / 2;
    if let Some(fb) = fb.as_deref_mut() {
        title(fb, (s.pad, up(s.top), w), sheet.title, roles().text, s.title);
        prose(fb, (s.pad, up(note_y), w), &sheet.note, roles().text_2, set);
    }
    let mut y = note_y + prose_height(&sheet.note, w, set) + s.gap;
    for g in &sheet.groups {
        y += group(fb.as_deref_mut(), g, up(y), w, s);
    }
    y + s.gap + text(fb, sheet.text, up(y + s.gap), s)
}

fn group(fb: Option<&mut PaintBuffer>, g: &Group, y: i32, w: u32, s: &Sizes) -> u32 {
    let mut fb = fb;
    let mut h = 0;
    if !g.caption.is_empty() {
        h = s.caption_h;
        let top = y + (s.caption_h - s.value_h) as i32;
        if let Some(fb) = fb.as_deref_mut().filter(|fb| whole(fb, top, s.value_h)) {
            left(fb, s.pad, top, g.caption, roles().muted, s.value);
        }
    }
    for (i, r) in g.rows.iter().enumerate() {
        h += line(fb.as_deref_mut(), r, y + h as i32, w, s);
        if let Some(fb) = fb.as_deref_mut().filter(|_| i + 1 < g.rows.len()) {
            hairline(fb, y + h as i32, w, s);
        }
    }
    h
}

fn line(fb: Option<&mut PaintBuffer>, r: &Row, y: i32, w: u32, s: &Sizes) -> u32 {
    let lines = wrap(&r.value, (w as f32 * VALUE_PART) as u32, s.label);
    let h = s.row_h + (lines.len().max(1) as u32 - 1) * s.lead_h;
    let Some(fb) = fb.filter(|fb| whole(fb, y, h)) else { return h };
    let theme = roles();
    let top = |i: usize, px| y + centre_top(0, s.row_h, px) + (i as u32 * s.lead_h) as i32;
    left(fb, s.pad, top(0, s.label), &r.label, theme.text_2, s.label);
    let edge = s.pad + w;
    if r.kind == Kind::Value {
        let x = edge.saturating_sub(mono_width(&r.value, s.value));
        mono_left(fb, x, top(0, s.value), &r.value, theme.text, s.value);
        return h;
    }
    let ink = match r.kind {
        Kind::Pass => ink::of(State::Proven),
        Kind::Problem => ink::of(State::Failed),
        Kind::Text | Kind::Value => theme.text,
    };
    for (i, &(a, b)) in lines.iter().enumerate() {
        right(fb, edge, top(i, s.label), &r.value[a..b], ink, s.label);
    }
    h
}

/// A text line by line, as it is broken in its file. Only the lines on show
/// are walked: a licence is far taller than any window.
fn text(fb: Option<&mut PaintBuffer>, text: &str, y: i32, s: &Sizes) -> u32 {
    let h = text.lines().count() as u32 * s.lead_h;
    let Some(fb) = fb else { return h };
    let first = (-y).max(0) as u32 / s.lead_h;
    let count = fb.height / s.lead_h + 2;
    for (i, line) in text.lines().enumerate().skip(first as usize).take(count as usize) {
        let y = y + (i as u32 * s.lead_h) as i32;
        if whole(fb, y, s.lead_h) {
            left(fb, s.pad, y, line, roles().text_2, s.lead);
        }
    }
    h
}
