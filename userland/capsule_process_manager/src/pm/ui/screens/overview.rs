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

//! Up to four cards across the top, then the table. The card width is divided
//! out of r.w rather than fixed, because this screen docks the inspector and
//! the pane narrows with it.

use nonos_app_skeleton::PaintBuffer;

use crate::pm::state::State;

use super::super::chrome::Rect;
use super::super::metrics::card_metrics;
use super::super::pane_geom::table_rect;
use super::super::table;
use super::super::table_geom::COLS_OVERVIEW;
use super::{ovw_activity, ovw_authority, ovw_cpu_mem, ovw_fit};

pub fn paint(state: &State, fb: &mut PaintBuffer, r: &Rect) {
    let (n, w) = ovw_fit::cards(r.w);
    let cards = [ovw_cpu_mem::cpu, ovw_cpu_mem::memory, ovw_activity::paint, ovw_authority::paint];

    for (k, card) in (0..n).zip(cards) {
        card(state, fb, r.x + k * (w + card_metrics().card_gap), r.y, w);
    }
    table::paint(state, fb, &table_rect(r), &COLS_OVERVIEW);
}
