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

//! What stands over a list and never scrolls away: the verdict over the
//! board, and what holds for all of them over the programs.

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::text::left;
use nonos_toolkit::widgets::Rect;

use super::filled;
use super::ink;
use super::row::mark;
use super::sizes::{wide, Sizes};
use super::type_::{fitting, prose, prose_height, title, title_height};
use crate::about::data::proofs::judge::answers::{answers, Answer};
use crate::about::data::proofs::judge::state::State;
use crate::about::data::proofs::judge::step::Item;
use crate::about::data::proofs::judge::verdict::Tone;
use crate::about::view::{Proofs, View};

/// What the board is read from, said while it is.
const READING: &str = "The loader, the kernel signature, the rollback check, the STARK proof, \
the kernel and every program, as this boot measured them, each checked in turn.";

struct Head {
    title: String,
    ink: Opaque,
    first: String,
    second: String,
}

fn head(p: &Proofs, pane: &Rect, s: &Sizes) -> Head {
    let r = roles();
    let Some(b) = &p.board else {
        let title = String::from("Reading this boot");
        let first = String::from(READING);
        return Head { title, ink: r.text, first, second: String::new() };
    };
    if p.view == View::Programs {
        let step = b.step(Item::Programs);
        return Head {
            title: step.map_or_else(String::new, |s| s.result.clone()),
            ink: match step.map(|s| s.state) {
                Some(State::Failed) => ink::of(State::Failed),
                _ => r.text,
            },
            first: step.map_or_else(String::new, |s| s.reason.clone()),
            second: String::new(),
        };
    }
    let v = &b.verdict;
    let first = if narrow(pane, s) { String::new() } else { v.proven.clone() };
    let ink = match v.tone {
        Tone::Failed => ink::of(State::Failed),
        // White, not cyan: cyan marks the lines, and the title is a sentence.
        Tone::Proven | Tone::Open => r.text,
    };
    Head { title: v.title.into(), ink, first, second: v.open.clone() }
}

/// Whether the pane has no room for the mark beside the words. Then the
/// lines matter more: the mark goes, the title is set smaller, and of the two
/// sentences the one on what is not shown stays.
fn narrow(pane: &Rect, s: &Sizes) -> bool {
    pane.w < s.sign_h * 5
}

fn signed(p: &Proofs, pane: &Rect, s: &Sizes) -> bool {
    p.view == View::Board && !narrow(pane, s)
}

fn title_px(h: &Head, w: u32, pane: &Rect, s: &Sizes) -> f32 {
    fitting(&h.title, w, if narrow(pane, s) { s.title * 0.7 } else { s.title })
}

/// Where the words start and how wide they may be: beside the mark on the
/// board, at the edge of the lines over the programs.
fn column(p: &Proofs, pane: &Rect, s: &Sizes) -> (u32, u32) {
    let sign = if signed(p, pane, s) { filled::width(s.sign_h) + s.gap * 2 } else { 0 };
    (s.pad + sign, pane.w.saturating_sub(s.pad * 2 + sign))
}

fn words_height(h: &Head, w: u32, pane: &Rect, s: &Sizes) -> u32 {
    let set = (s.lead, s.lead_h);
    title_height(&h.title, w, title_px(h, w, pane, s))
        + s.gap / 2
        + prose_height(&h.first, w, set)
        + prose_height(&h.second, w, set)
}

/// The three answers, on the board alone: one line each under the words.
fn asked(p: &Proofs) -> Option<[Answer; 3]> {
    p.board.as_ref().filter(|_| p.view == View::Board).map(answers)
}

/// Where a question starts and how wide it may run: after the widest word,
/// to the right edge of the page, wrapped rather than cut.
fn question_at(all: &[Answer; 3], pane: &Rect, s: &Sizes) -> (u32, u32) {
    let word_w = all.iter().map(|a| wide(a.word, s.label)).max().unwrap_or(0) + s.gap;
    let at = s.mark + s.gap + word_w;
    (at, pane.w.saturating_sub(s.pad * 2 + at).max(1))
}

/// The height of one answer: its question's lines and half a line under.
fn answer_h(a: &Answer, w: u32, s: &Sizes) -> u32 {
    let step = line_height(s.label).max(1) as u32;
    prose_height(a.question, w, (s.label, step)).max(step) + step / 2
}

fn answers_height(p: &Proofs, pane: &Rect, s: &Sizes) -> u32 {
    asked(p).map_or(0, |all| {
        let (_, w) = question_at(&all, pane, s);
        s.gap + all.iter().map(|a| answer_h(a, w, s)).sum::<u32>()
    })
}

/// Each answer: its mark, its word in the ink of its state, its question.
fn paint_answers(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, y: i32, s: &Sizes) {
    let Some(all) = asked(p) else { return };
    let r = roles();
    let (at, w) = question_at(&all, pane, s);
    let step = line_height(s.label).max(1) as u32;
    let x = pane.x + s.pad;
    let mut y = y + s.gap as i32;
    for a in all.iter() {
        let square = y + step.saturating_sub(s.mark) as i32 / 2;
        mark(fb, (x, square), a.state, (ink::of(a.state), r.bg), s);
        left(fb, x + s.mark + s.gap, y, a.word, ink::of(a.state), s.label);
        prose(fb, (x + at, y, w), a.question, r.text, (s.label, step));
        y += answer_h(a, w, s) as i32;
    }
}

pub fn height(p: &Proofs, pane: &Rect, s: &Sizes) -> u32 {
    let words = words_height(&head(p, pane, s), column(p, pane, s).1, pane, s);
    let sign = if signed(p, pane, s) { s.sign_h } else { 0 };
    s.top + words.max(sign) + answers_height(p, pane, s) + s.gap
}

pub fn paint(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, s: &Sizes) {
    let (h, (x, w), r) = (head(p, pane, s), column(p, pane, s), roles());
    let (x, mut y) = (pane.x + x, (pane.y + s.top) as i32);
    if signed(p, pane, s) {
        let share = p.board.as_ref().map(|b| b.verdict.share).unwrap_or_default();
        filled::paint(fb, (pane.x + s.pad, pane.y + s.top), s.sign_h, &share);
        // The words stand beside the middle of the mark.
        y += (s.sign_h.saturating_sub(words_height(&h, w, pane, s)) / 2) as i32;
    }
    let set = (s.lead, s.lead_h);
    y += title(fb, (x, y, w), &h.title, h.ink, title_px(&h, w, pane, s)) as i32;
    y += (s.gap / 2) as i32;
    y += prose(fb, (x, y, w), &h.first, r.text_2, set) as i32;
    prose(fb, (x, y, w), &h.second, r.text_2, set);
    let words = words_height(&h, w, pane, s);
    let sign = if signed(p, pane, s) { s.sign_h } else { 0 };
    let under = (pane.y + s.top + words.max(sign)) as i32;
    paint_answers(fb, p, pane, under, s);
}
