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
use nonos_toolkit::widgets::{Ink, Row};

use crate::snake::state::Game;
use crate::snake::ui::over_geom_rows::{summary_row, HEADS};
use crate::snake::ui::text::as_str;

use super::num::Digits;
use super::num_clock::{clock, hex};
use super::{num, receipt};

/// Each figure of the run as a shared row: its head left, its value right.
pub fn paint(game: &Game, fb: &mut PaintBuffer) {
    let (w, h) = (fb.width, fb.height);
    for (index, &heading) in HEADS.iter().enumerate() {
        let value = value(game, index);
        let row = Row::new(as_str(heading)).value(as_str(value.as_bytes()));
        row.value_ink(Ink::Text).draw(fb, summary_row(w, h, index));
    }
}

// Ordinal against `over_geom_rows::HEADS`. The receipt is the run's own short
// hash, which is what this OS hands back instead of a coin balance.
fn value(game: &Game, index: usize) -> Digits {
    match index {
        0 => num::dec(game.score),
        1 => num::dec(game.body.len() as u32),
        2 => num::dec(game.level as u32 + 1),
        3 => num::dec(game.streak),
        4 => clock(game.elapsed),
        _ => hex(receipt::of(game)),
    }
}
