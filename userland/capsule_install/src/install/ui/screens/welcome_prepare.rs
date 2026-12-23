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

//! The row an installer on an installed NØNOS offers on its first screen:
//! prepare this computer for an update from a new stick, so the new
//! release can keep the data (`install/handover`): what it is for, and
//! under it what the kernel answered when P was pressed.

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::ink::{put, width, Style};
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{ACCENT, FG, HINT, REFUSED, RULE};

use crate::install::handover::answer;
use crate::install::state::State;

const ROW: &str = "Prepare this computer for an update";
const WHY: &str = "So an update from a new NØNOS stick can keep your data volume.";

/// Paints the row from `y`, under a hairline.
pub fn prepare_row(state: &State, cv: &mut Canvas, y: u32) {
    let l = cv.l;
    cv.fill(l.col_x, y, l.col_w, l.hair, RULE);
    let y = y + l.pad;
    put(cv, l.col_x, y, ROW, Style::Strong, FG);
    let key = "Press P";
    let right = l.col_x + l.col_w - width(&l, key, Style::Strong);
    put(cv, right, y, key, Style::Strong, ACCENT);
    let y = y + Style::Strong.step(&l);
    let y = flow(cv, (l.col_x, y), l.col_w, WHY, Style::Hint, HINT);
    if let Some((said, done)) = state.handover.map(answer) {
        let colour = if done { FG } else { REFUSED };
        flow(cv, (l.col_x, y + l.pad), l.col_w, &said, Style::Hint, colour);
    }
}
