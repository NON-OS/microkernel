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

//! The receive screen, as presses: Copy takes the address of the side on
//! show, never the other side's in its place (the Private side's is the
//! pool account's, with its fingerprint said); a fresh account is offered
//! on the Ethereum side once the open one has paid in public.

use nonos_app_skeleton::EventOutcome;

use super::etna_click::go;
use crate::wallet::copy::copy_address;
use crate::wallet::screen;
use crate::wallet::screen::accounts::click::{added, busy, BUSY};
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::side::receive::{copyable, fresh_offered};
use crate::wallet::state::side::Side;
use crate::wallet::state::{State, VIEW_HOME};

pub(super) fn receive(state: &mut State, press: Press) -> EventOutcome {
    match press {
        Press::Footer(0) if !copyable(state) => {
            state.status = match state.side {
                Side::Private => b"the private address is not ready yet",
                Side::Ethereum => b"the address is not ready yet",
            };
        }
        Press::Footer(0) => {
            if state.side == Side::Private {
                crate::wallet::shield::pool_address::copy_pool(state);
                return EventOutcome::Repaint;
            }
            state.status = match copy_address(&screen::receive_address::address_text(state)) {
                Ok(()) => b"address copied",
                Err(why) => why,
            };
        }
        Press::Footer(1) if fresh_offered(state) && busy(state) => state.failure = Some(BUSY),
        Press::Footer(1) if fresh_offered(state) => added(state),
        Press::Dismiss => state.failure = None,
        Press::Back => return go(state, VIEW_HOME),
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}
