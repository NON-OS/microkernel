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

//! Where a dialog panel, shadow, title, body, note and buttons sit in `at`,
//! which draw and hit share.

use alloc::string::String;
use alloc::vec::Vec;

use super::Dialog;
use crate::decorations::Rect;
use crate::design::scale::scale;
use crate::design::size::{CARD_RADIUS, LINE_GAP};
use crate::widgets::rect::{centre, inset};
use crate::widgets::text;

/// The title's lines and height, its rect if it fits, whether the note has
/// room, and the body's lines, as one way of stacking them leaves them.
struct Stack {
    title_lines: Vec<String>,
    th: u32,
    title: Option<Rect>,
    note: bool,
    lines: Vec<String>,
}

/// The placed parts of a dialog, in drawing pixels: the panel and the
/// shadow under it; `text` holds the `lines`, one every `step` rows from its
/// top. A part with no room is `None`, or no line or button.
pub(super) struct Parts {
    pub(super) panel: Rect,
    pub(super) shadow: Rect,
    pub(super) radius: u32,
    pub(super) title: Option<Rect>,
    pub(super) title_lines: Vec<String>,
    pub(super) title_step: u32,
    pub(super) text: Rect,
    pub(super) lines: Vec<String>,
    pub(super) step: u32,
    pub(super) note: Option<Rect>,
    pub(super) buttons: Vec<Rect>,
}

impl Dialog<'_> {
    /// The area is the size of the dialog centred in `at` and cut to it. The
    /// panel fills it but the rows the shadow drops into, and the shadow is
    /// the panel moved down by its drop. Inside the padding the buttons'
    /// row takes the bottom, and the room above it stacks the title, on as
    /// many lines as it wraps to, the body lines and the note. The body is
    /// kept whole first: when the title's second line would cut it, the
    /// title keeps one line, cut with `…`. When the room is short the title
    /// stays while it fits, then the note, and the body keeps the lines that
    /// fit after them, at most `body_lines`, the last cut with `…`.
    pub(super) fn parts(&self, at: Rect) -> Parts {
        let (area, panel) = self.frame(at);
        let shadow = Rect { y: area.y.saturating_add(Self::drop().min(area.h)), ..panel };
        let radius = scale().px(CARD_RADIUS).min(panel.w / 2).min(panel.h / 2);
        let (room, buttons) = self.row(inset(panel, Self::pad()));
        let whole = self.title_lines(room.w);
        let mut s = self.stack(room, whole.clone());
        if whole.len() > 1 && s.lines.len() < self.lines(room.w, self.most() as usize).len() {
            let one = alloc::vec![text::truncate(self.title, room.w, Self::title_px())];
            let kept = self.stack(room, one);
            if kept.lines.len() > s.lines.len() {
                s = kept;
            }
        }
        let Stack { title_lines, th, title, note, lines } = s;
        let (lh, sm) = (Self::lh(), Self::sm());
        let block = Self::block(lines.len() as u32);
        let text = Rect { y: room.y.saturating_add(th + sm), h: block.saturating_sub(sm), ..room };
        let below = room.y.saturating_add(th + block + sm);
        let note = note.then_some(Rect { y: below, h: lh, ..room });
        let step = lh + scale().px(LINE_GAP);
        let title_step = Self::title_lh() + scale().px(LINE_GAP);
        Parts {
            panel,
            shadow,
            radius,
            title,
            title_lines,
            title_step,
            text,
            lines,
            step,
            note,
            buttons,
        }
    }

    /// The title on `title_lines` in `room`, and what fits under it: the
    /// note while there is room, then the body's lines.
    fn stack(&self, room: Rect, title_lines: Vec<String>) -> Stack {
        let (lh, sm) = (Self::lh(), Self::sm());
        let n = title_lines.len() as u32;
        let th = n * Self::title_lh() + n.saturating_sub(1) * scale().px(LINE_GAP);
        let title = (th <= room.h).then_some(Rect { h: th, ..room });
        let mut left = title.map_or(0, |_| room.h - th);
        let note = title.is_some() && !self.note.is_empty() && sm + lh <= left;
        left -= if note { sm + lh } else { 0 };
        let top = self.most().min(left / Self::lh().max(1) + 1);
        let most = (0..=top).rev().find(|&n| Self::block(n) <= left).unwrap_or(0);
        let lines = self.lines(room.w, most as usize);
        Stack { title_lines, th, title, note, lines }
    }

    /// The area, the size of the dialog centred in `at`, and the panel in it
    /// short of the drop of its shadow.
    pub(super) fn frame(&self, at: Rect) -> (Rect, Rect) {
        let (w, h) = self.size();
        let area = centre(at, w, h);
        (area, Rect { h: area.h - Self::drop().min(area.h), ..area })
    }

    /// The rect of each button, as `parts` places it, without wrapping the
    /// body into the lines it draws: `hit` runs on every pointer move.
    pub(super) fn buttons_in(&self, at: Rect) -> Vec<Rect> {
        self.row(inset(self.frame(at).1, Self::pad())).1
    }
}
