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

use crate::pm::state::{Filter, Screen, State};

use super::table_geom::{Col, COLS_FULL};
use super::{chips, insp_geom, nav_geom, pane_geom, search};

#[path = "hit_pane.rs"]
mod hit_pane;

pub use hit_pane::rows_visible;

// What the pointer landed on, named in the vocabulary of the surface that drew
// it. Every variant is produced by the same pure geometry function its painter
// read, so a target can never name a rect the frame did not draw.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Nav(Screen),
    Sort(Col),
    Row(usize),
    Matrix(usize),
    Finding(usize),
    EndProcess,
    Search,
    Filter(Filter),
}

// The one routing surface. The sidebar and the inspector are window-global and
// are tested first; everything else is pane-local, so the pane origin comes off
// the coordinate exactly once before any screen geometry sees it. The search
// field and the filter chips live in the head band, above every pane, so both
// are asked before the pane-local tests.
pub fn at(state: &State, w: u32, h: u32, x: i32, y: i32) -> Option<Target> {
    if let Some(screen) = nav_geom::at(w, x, y) {
        return Some(Target::Nav(screen));
    }
    // The band of the field first: its left edge is measured text, which every
    // point outside the band would otherwise pay for.
    let (by, bh) = search::band();
    if y >= by as i32 && y < (by + bh) as i32 {
        let (sx, _, sw, _) = search::rect(w, state.screen);
        if x >= sx as i32 && x < (sx + sw) as i32 {
            return Some(Target::Search);
        }
    }
    if let Some(filter) = chips::at(w, state.screen, state.filter, x, y) {
        return Some(Target::Filter(filter));
    }
    let inspector = super::fit::inspector(state.screen, w);
    if inspector && x >= insp_geom::pane_x(w) as i32 {
        return insp_geom::btn_at(w, h, x, y).then_some(Target::EndProcess);
    }
    let r = pane_geom::pane_rect(w, h, inspector);
    let x = x - r.x as i32;
    let y = y - r.y as i32;
    if x < 0 || y < 0 || x >= r.w as i32 || y >= r.h as i32 {
        return None;
    }
    match state.screen {
        Screen::Overview => hit_pane::overview(state, &r, x, y),
        Screen::Processes => hit_pane::table(state, &r, &COLS_FULL, x, y),
        Screen::Authority => hit_pane::matrix(state, &r, x, y),
        Screen::Security => hit_pane::finding(state, &r, y),
        _ => None,
    }
}
