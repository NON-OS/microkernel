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

//! The geometry of the menu: the shared scene (the brand frame left, the menu
//! right, the footer under a full rule), and the menu rows inside it.

use super::about::about_height;
use super::entries::ENTRIES;
use super::platform::grid;
use crate::display::ink::{metrics, scene, Scene, Style};

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub s: Scene,
    pub u: u32,
    pub frame: (u32, u32, u32, u32),
    pub col_x: u32,
    pub col_w: u32,
    pub list_y: u32,
    pub row_h: u32,
    pub about_y: u32,
    pub platform_y: u32,
    pub footer_y: u32,
}

pub(super) fn layout() -> Layout {
    let (mono, label) = (metrics(Style::Mono), metrics(Style::Label));
    let u = scene(0).u;
    let row_h = label.line + 4 * u;
    let list_h = row_h * ENTRIES.len() as u32;
    let about_h = about_height(u);
    /* The rows of the platform panel close the column: three, or five stacked. */
    let probe = scene(0);
    let rows = grid(probe.col_w, u).1;
    let platform_h = (mono.line + 2 * u) * rows;
    /* The sections stand 6 units apart, closer on a screen too short for
    that, so the column keeps clear of the top edge. */
    let column = |gap: u32| mono.line + 4 * u + list_h + gap + about_h + gap + platform_h;
    let room = probe.footer_y.saturating_sub(8 * u);
    let gap = [6 * u, 4 * u, 2 * u].into_iter().find(|&g| column(g) <= room).unwrap_or(2 * u);
    let s = scene(column(gap));
    let list_y = s.col_y + mono.line + 4 * u;
    let about_y = list_y + list_h + gap;
    Layout {
        s,
        u,
        frame: s.frame,
        col_x: s.col_x,
        col_w: s.col_w,
        list_y,
        row_h,
        about_y,
        platform_y: about_y + about_h + gap,
        footer_y: s.footer_y,
    }
}
