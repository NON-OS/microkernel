// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The boot as an instrument: a black field on the shared frame grid, the
//! Ø whose stroke draws itself as the checks complete, and a ledger of the
//! real checks with their real values. It only shows what the loader found;
//! it decides nothing.

mod field;
mod lines;
mod model;
mod stroke;
mod tone;
mod verdict;

pub use model::{Ledger, Line, Outcome, Status, ARRIVE_MS, FILL_MS, LINES};

use crate::display::gop::{fill_rect, get_dimensions, is_initialized};

/// Draw the whole screen for `l`.
pub fn draw_ledger(l: &Ledger) {
    if !is_initialized() {
        return;
    }
    let (w, h) = get_dimensions();
    fill_rect(0, 0, w, h, 0xFF00_0000);
    field::draw(l);
    stroke::draw(l);
    lines::draw(l);
}
