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

//! How far the open list or page is scrolled: a thin bar at the edge, only
//! when there is more than fits.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::Rect;

use super::sizes::Sizes;
use super::{extent, lines};
use crate::about::view::{Proofs, View};

/// Where the bar starts inside `track`, and how tall it is; `None` when all
/// of `content` shows.
pub fn thumb(track: u32, content: u32, view: u32, scroll: u32) -> Option<(u32, u32)> {
    if view == 0 || content <= view {
        return None;
    }
    let part = |n: u32| (u64::from(track) * u64::from(n) / u64::from(content)) as u32;
    let h = part(view).max(track / 12).min(track);
    let room = u64::from(track - h);
    let max = u64::from(content - view);
    Some(((room * u64::from(scroll).min(max) / max) as u32, h))
}

pub fn paint(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, s: &Sizes) {
    let at = match p.view {
        View::Board | View::Programs => lines::area(p, pane, s),
        _ => Rect { x: pane.x, y: pane.y + s.top, w: pane.w, h: pane.h.saturating_sub(s.top) },
    };
    draw(fb, &at, extent(p, pane, s), p.scroll, s);
}

/// The same bar beside a page of the other sections.
pub fn beside(fb: &mut PaintBuffer, pane: &Rect, content: u32, scroll: u32, s: &Sizes) {
    let at = Rect { x: pane.x, y: pane.y + s.top, w: pane.w, h: pane.h.saturating_sub(s.top) };
    draw(fb, &at, (content, pane.h), scroll, s);
}

fn draw(fb: &mut PaintBuffer, at: &Rect, (content, view): (u32, u32), scroll: u32, s: &Sizes) {
    let Some((y, h)) = thumb(at.h, content, view, scroll) else { return };
    let w = s.hair * 3;
    fb.fill_rect(at.x + at.w - w * 2, at.y + y, w, h, roles().border_strong.argb());
}
