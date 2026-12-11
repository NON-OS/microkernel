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

//! The fixed foot of the frame: the pinned actions and the status line.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::bands::{status_h, tall_h};
use super::frame_spec::{FrameLayout, FrameSpec};
use super::parts::action::action;
use super::parts::rule::rule;
use super::parts::status::status_line;
use super::roles::Role;
use super::tokens::{INK, ROOM, SIDE, TEXT_2, TIGHT};

#[path = "frame_foot_height.rs"]
mod height;
pub use height::foot_height;
use height::notice_height;

pub fn foot(fb: &mut PaintBuffer, x0: u32, spec: &FrameSpec, out: &mut FrameLayout) {
    let column = super::current::now().column;
    let top = fb.height.saturating_sub(foot_height(spec));
    fb.fill_rect(x0, top, column, fb.height - top, INK);
    let n = spec.footer.len() as u32;
    if n > 0 {
        rule(fb, x0, top, column, 0);
        for (i, (title, weight, enabled)) in spec.footer.iter().enumerate() {
            let at = Rect::new(
                x0 + SIDE,
                top + 1 + ROOM + (tall_h() + TIGHT) * i as u32,
                column - 2 * SIDE,
                tall_h(),
            );
            action(fb, at, title, *weight, *enabled);
            out.footer[i.min(2)] = at;
        }
    }
    let notice = notice_height(spec);
    if notice > 0 {
        let ny = fb.height - status_h() - notice;
        let w = column.saturating_sub(2 * SIDE) as i32;
        let text = super::notice::now();
        super::wrap::wrapped(fb, (x0 + SIDE) as i32, ny as i32, w, Role::Status, text, TEXT_2);
    }
    if !spec.status.is_empty() {
        let sy = fb.height - status_h();
        rule(fb, x0, sy, column, 0);
        status_line(fb, x0, sy + 1, spec.status);
    }
}
