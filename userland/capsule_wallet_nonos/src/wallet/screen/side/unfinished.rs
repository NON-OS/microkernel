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
//! A wallet found at a restart whose words nobody confirmed: finish it or
//! remove it (event/custody/unfinished.rs). It has no balance and no
//! address here, as it never showed one.

use nonos_app_skeleton::PaintBuffer;

use super::welcome::face;
use crate::wallet::look::ink::AMBER;
use crate::wallet::look::shapes::Style;
use crate::wallet::state::State;

const STATEMENT: &str = "This wallet is not finished.";
const LEAD: &str = "It was made on this computer, and nobody said its words are written \
    down. It has never shown an address, so it holds no money. Finish shows the words again.";

pub fn unfinished(state: &State, fb: &mut PaintBuffer) {
    let ways = match state.keys.armed {
        true => [("Keep it", Style::Plain, 0), ("Remove it", Style::Final, 1)],
        false => [("Finish", Style::Primary, 0), ("Remove it", Style::Plain, 1)],
    };
    let said = state.failure.map(|why| (why, AMBER));
    face(fb, (STATEMENT, LEAD), said, &ways);
}
