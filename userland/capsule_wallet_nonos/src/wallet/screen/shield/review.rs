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

/*
 * The review of an action of the shield service: everything the confirm
 * button commits to, with one sentence on what becomes public. Confirm
 * hands the request to the service and works only while one is answering.
 */

use nonos_app_skeleton::PaintBuffer;

use super::review_list::{pinned, rows};
use super::review_rows::lead;
use crate::wallet::arm::gate::greyed;
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::side::review_call::{review_call, Call, STOPPED};
use crate::wallet::state::State;

pub fn review(state: &State, fb: &mut PaintBuffer) {
    let ui = &state.shield_ui;
    let ready = super::absent::ready(state) && ui.waiting.is_none();
    let ready = ready && !greyed(state, Press::Footer(0));
    /* A failure the service reported is among the stops of every review. */
    let stop = ui.failure.is_none().then(|| super::absent::banner(state)).flatten();
    let call = Call {
        title: "Review",
        lead: &[lead(ui)],
        stop: stop.map(|why| (STOPPED, why)),
        pinned: Some(pinned(ui)),
        rows: rows(ui),
        sign: Some(("Hold to confirm", Press::Footer(0), ready)),
        back: ("Edit", Press::Footer(1), true),
    };
    review_call(state, fb, &call);
}
