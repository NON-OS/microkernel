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
//! The Network page's address row: where the wired card's address came from
//! (wifi/station.rs). A list of one entry when the driver said, of none when
//! it did not (`walk_list`), so the page never shows a label with nothing
//! beside it; with the reason on the line under the label when the value
//! needs one.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::{Ink, Rect, Row, Scrolled};

use crate::settings::state::State;
use crate::wifi::station::said;

pub const LABEL: &str = "Network address";

/// The row at `at`, in content coordinates.
pub fn paint(fb: &mut PaintBuffer, state: &State, scroll: u32, at: Rect) {
    let Some((value, note)) = state.wifi_diag.station.and_then(said) else { return };
    let line = Row::new(LABEL).value(value).value_ink(Ink::Muted);
    let line = note.map_or(line, |n| line.note(n));
    line.draw(&mut Scrolled::new(fb, scroll), at);
}
