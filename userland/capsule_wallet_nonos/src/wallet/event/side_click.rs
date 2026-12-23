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

//! The left column's presses: a side of the switch, or a place.

use nonos_app_skeleton::EventOutcome;

use super::etna_click::go;
use crate::wallet::screen::hits::Press;
use crate::wallet::state::side::{lit, places, Place, Side};
use crate::wallet::state::{State, VIEW_HOME, VIEW_SHIELD};

/// The column's answer to `press`, or None when it is not the column's.
pub(super) fn column(state: &mut State, press: Press) -> Option<EventOutcome> {
    match press {
        Press::Side(i) => {
            let side = Side::from_index(i);
            let ui = &state.shield_ui;
            let place = lit(state.view, ui.screen, ui.from).filter(|p| places(side).contains(p));
            state.side = side;
            let place = place.unwrap_or(Place::Home);
            Some(enter(state, place))
        }
        /* From the Private home: its Send is the pool's, and a deposit
         * opens the pool's own screen. */
        Press::Send if state.view == VIEW_HOME && state.side == Side::Private => {
            Some(enter(state, Place::Send))
        }
        Press::Go(screen) if state.view == VIEW_HOME => {
            go(state, VIEW_SHIELD);
            Some(crate::wallet::screen::shield::click::click(state, Press::Go(screen)))
        }
        Press::Place(i) => {
            let place = *places(state.side).get(usize::from(i))?;
            Some(enter(state, place))
        }
        _ => None,
    }
}

/// Open `place` on the side on show.
pub(super) fn enter(state: &mut State, place: Place) -> EventOutcome {
    let (view, shield) = place.view(state.side);
    if place == Place::Receive && state.side == Side::Private {
        crate::wallet::shield::pool_address::fetch(state);
        /* Its column shows the settle account too, for ETH for the fees. */
        let _ = crate::wallet::accounts::ensure_settle(state);
    }
    let out = go(state, view);
    if let Some(screen) = shield {
        return crate::wallet::screen::shield::click::click(state, Press::Go(screen));
    }
    out
}
