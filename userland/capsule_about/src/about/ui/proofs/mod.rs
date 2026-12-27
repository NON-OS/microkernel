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

//! The Proofs screens: the verdict over its lines, the page of one line,
//! the programs, and the code for another screen.

pub mod bar;
mod code;
pub mod filled;
mod head;
pub mod ink;
pub mod lines;
pub mod page;
mod row;
pub mod sizes;
pub mod type_;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::about::view::{Proofs, View};
use sizes::Sizes;

/// Draws the open screen inside `pane`, everything right of the rail and
/// above the foot of the window.
pub fn paint(fb: &mut PaintBuffer, p: &Proofs, pane: &Rect, s: &Sizes) {
    bar::paint(fb, p, pane, s);
    match p.view {
        View::Board | View::Programs => {
            head::paint(fb, p, pane, s);
            lines::paint(fb, p, pane, s);
        }
        View::Step(_) | View::Program(_) | View::Live => page::paint(fb, p, pane, s),
        View::Code => code::paint(fb, p, pane, s),
    }
}

/// How tall what scrolls is, and how much of it shows.
pub fn extent(p: &Proofs, pane: &Rect, s: &Sizes) -> (u32, u32) {
    match p.view {
        View::Board | View::Programs => (lines::height(p, s), lines::area(p, pane, s).h),
        View::Step(_) | View::Program(_) | View::Live => (page::height(p, pane, s), pane.h),
        View::Code => (0, pane.h),
    }
}
