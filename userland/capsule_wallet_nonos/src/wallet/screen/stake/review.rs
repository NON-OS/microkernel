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

//! The staking review: what the transaction does, read off the draft
//! Confirm signs, and nothing else. Enter never confirms it.

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::arm::gate::greyed;
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::side::review_call::{review_call, Call};
use crate::wallet::send::Draft;
use crate::wallet::state::State;

#[path = "review_rows.rs"]
mod rows;

const LEAD: &str = "Check it before it goes. Once the network has it, it cannot be taken \
     back, and its fee is spent whether or not it succeeds.";

pub fn review(state: &State, fb: &mut PaintBuffer, d: &Draft) {
    let working = crate::wallet::act::working(state);
    let ready = working.is_none();
    let confirm = ready && !greyed(state, Press::Footer(0));
    let call = Call {
        title: "Review stake",
        lead: &[LEAD],
        stop: None,
        pinned: Some(rows::pinned(d, state.stake.position)),
        rows: rows::rows(state, d),
        sign: Some((working.unwrap_or("Confirm and send"), Press::Footer(0), confirm)),
        back: ("Go back", Press::Footer(1), ready),
    };
    review_call(state, fb, &call);
}
