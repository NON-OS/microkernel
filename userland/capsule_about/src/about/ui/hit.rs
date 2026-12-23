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

use nonos_toolkit::widgets::Rect;

use crate::about::section::Section;
use crate::about::state::State;

use super::metrics::frame;
use super::nav_geom;
use super::proofs::lines;
use super::proofs::sizes::{pane, Sizes};
use super::status_bar::{keys, Key};

/// What a press can act on: an entry of the rail, a line of a Proofs list,
/// or an action at the foot of the window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Nav(Section),
    Line(usize),
    Key(Key),
}

/// The one routing surface. Every region answers with the geometry it was
/// drawn with, so a press lands on what is under it.
pub fn at(state: &State, x: i32, y: i32) -> Option<Target> {
    let (w, h) = (state.fb_w, state.fb_h);
    if let Some(section) = nav_geom::at(&frame(w, h), x, y) {
        return Some(Target::Nav(section));
    }
    if let Some((key, _)) = keys(state).into_iter().find(|(_, r)| within(r, x, y)) {
        return Some(Target::Key(key));
    }
    if state.section != Section::Proofs {
        return None;
    }
    let sizes = Sizes::of(w, h);
    lines::at(&state.proofs, &pane(w, h, &sizes), &sizes, (x, y)).map(Target::Line)
}

fn within(r: &Rect, x: i32, y: i32) -> bool {
    let inside = |v: i32, from: u32, len: u32| v >= from as i32 && v < (from + len) as i32;
    inside(x, r.x, r.w) && inside(y, r.y, r.h)
}
