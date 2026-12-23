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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::{Pill, Rect, State as Look};

use crate::pm::state::State;

use super::hit::Target;
use super::hover_look::pointed;
use super::metrics::metrics;
use super::text;

#[path = "chips_geom.rs"]
mod chips_geom;

pub use chips_geom::{at, fold_w, listed, row, width};

/// The head band's filter row: each chip a toolkit pill in the box `at`
/// hit-tests. The one in force is selected, so it wears the accent wash and
/// edge the sidebar's current row wears, and the one under the pointer draws
/// its hover and press.
pub fn paint(fb: &mut PaintBuffer, state: &State) {
    let (y, h) = (chips_geom::top(), metrics().chip_h);
    for chip in row(fb.width, state.screen, state.filter) {
        let look = pointed(state, |t| t == Target::Filter(chip.sets));
        let look = Look { selected: chip.names == state.filter, ..look };
        let pill = Pill::new(text::valid(chip.names.label())).state(look);
        pill.draw(fb, Rect { x: chip.x, y, w: chip.w, h });
    }
}
