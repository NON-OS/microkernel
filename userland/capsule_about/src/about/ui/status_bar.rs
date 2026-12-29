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

//! The foot of the window: the keys that do something on this screen, each
//! one also a place to press, and what the last of them came to.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{centre_top, left, right, width};
use nonos_toolkit::widgets::Rect;

use crate::about::section::Section;
use crate::about::state::State;
use crate::about::view::View;

use super::hit::Target;
use super::metrics::frame;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Open,
    Again,
    Copy,
    Code,
    Verify,
    Change,
    Back,
    Next,
}

/// What to press and what it does.
pub const fn words(key: Key, closes: bool) -> (&'static str, &'static str) {
    match key {
        Key::Open => ("Enter", "Open"),
        Key::Again => ("R", "Check again"),
        Key::Copy => ("C", "Copy"),
        Key::Code => ("Q", "Code"),
        Key::Verify => ("V", "Verify"),
        Key::Change => ("X", "Change one byte"),
        Key::Back if closes => ("Esc", "Close"),
        Key::Back => ("Esc", "Back"),
        Key::Next => ("Tab", "Next section"),
    }
}

/// Whether Esc closes the window here and does not step out of a page.
pub fn closes(state: &State) -> bool {
    state.section != Section::Proofs || state.proofs.view == View::Board
}

fn shown(state: &State) -> &'static [Key] {
    if state.section != Section::Proofs {
        return &[Key::Next, Key::Back];
    }
    match state.proofs.view {
        // The foot asks whether to copy, and has room for that alone.
        _ if state.proofs.warned => &[Key::Copy, Key::Back],
        // While this boot is read there is nothing to open, copy or check.
        View::Board if state.proofs.board.is_none() => &[Key::Back],
        View::Board => &[Key::Open, Key::Again, Key::Copy, Key::Code, Key::Verify, Key::Back],
        View::Programs => &[Key::Open, Key::Again, Key::Copy, Key::Back],
        View::Step(_) | View::Program(_) => &[Key::Again, Key::Copy, Key::Back],
        View::Code => &[Key::Back],
        View::Live => &[Key::Verify, Key::Change, Key::Back],
    }
}

/// Each action with the box it is drawn in, left to right. In a narrow window
/// the others give way, the last first: Esc always shows, and so does the
/// note beside it while there is room for both.
pub fn keys(state: &State) -> Vec<(Key, Rect)> {
    let f = frame(state.fb_w, state.fb_h);
    let y = state.fb_h.saturating_sub(f.foot_h);
    let long = |key| {
        let (press, does) = words(key, closes(state));
        width(press, f.foot_px) + f.key_gap + width(does, f.foot_px)
    };
    let from = f.rail_w + f.foot_pad;
    let mut room = state.fb_w.saturating_sub(from + f.foot_pad + long(Key::Back));
    if let Some(note) = noted(state) {
        let note = width(note, f.foot_px) + f.foot_gap;
        room = room.checked_sub(note).unwrap_or(room);
    }
    let mut kept = Vec::new();
    for &key in shown(state).iter().filter(|k| **k != Key::Back) {
        let Some(left) = room.checked_sub(long(key) + f.foot_gap) else { break };
        room = left;
        kept.push(key);
    }
    kept.push(Key::Back);
    let mut x = from;
    let boxed = |key| {
        let at = Rect { x, y, w: long(key), h: f.foot_h };
        x += at.w + f.foot_gap;
        (key, at)
    };
    kept.into_iter().map(boxed).collect()
}

/// What the last action came to, on the screens it is about.
fn noted(state: &State) -> Option<&str> {
    let note = &state.proofs.note[..];
    (state.section == Section::Proofs && !note.is_empty()).then_some(note)
}

pub fn paint(fb: &mut PaintBuffer, state: &State) {
    let (r, f) = (roles(), frame(state.fb_w, state.fb_h));
    let top = centre_top(state.fb_h.saturating_sub(f.foot_h), f.foot_h, f.foot_px);
    let mut end = 0;
    for (key, at) in keys(state) {
        let (press, does) = words(key, closes(state));
        let ink = if state.hover == Some(Target::Key(key)) { r.text } else { r.muted };
        let next = left(fb, at.x, top, press, r.text, f.foot_px).max(0) as u32;
        left(fb, next + f.key_gap, top, does, ink, f.foot_px);
        end = at.x + at.w;
    }
    let edge = state.fb_w.saturating_sub(f.foot_pad);
    if let Some(note) = noted(state).filter(|n| end + f.foot_gap + width(n, f.foot_px) <= edge) {
        right(fb, edge, top, note, r.text_2, f.foot_px);
    }
}
