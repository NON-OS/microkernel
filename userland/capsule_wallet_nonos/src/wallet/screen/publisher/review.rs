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

//! A publisher transaction's review: the decoded call in full, then
//! the button held to sign, lit only at the review, once its rows read back and the
//! guard is armed (arm::gate::greyed, as the press asks it).

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::review_rows::{pinned, rows, whole};
use super::review_say::{lead, page};
use crate::wallet::arm::gate::greyed;
use crate::wallet::hex_id::hex;
use crate::wallet::intent::{echo_said, IntentStep};
use crate::wallet::publish::sending::Sending;
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::side::review_call::{review_call, Call};
use crate::wallet::state::State;

pub fn review(state: &State, s: &Sending, fb: &mut PaintBuffer) {
    let page = page(s);
    let review = matches!(s.step, IntentStep::Review { .. });
    let sign = review && !s.pressed && page.is_some() && !greyed(state, Press::Footer(0));
    let ended = matches!(s.step, IntentStep::Landed | IntentStep::Failed(_));
    /* Once sent, the hash followed; and, as a warning, any other the node
     * answered with (intent::echo_said), never followed. */
    let mut sent = Vec::new();
    let mut echo = None;
    if let IntentStep::Sent(h) = s.step {
        sent.push(whole("Transaction", &hex(&h)));
        echo = echo_said(s.echo);
        sent.extend(s.echo.map(|e| whole("Answered by the node", &hex(&e))));
    }
    let call = Call {
        title: "Review",
        lead: &[&lead(s, !review || page.is_some(), &state.broadcast.sent)],
        stop: echo.as_deref().map(|why| ("The node answered another hash", why)),
        pinned: page.as_ref().and_then(|p| pinned(s, p)),
        rows: page.as_ref().map_or(sent, rows),
        sign: review.then_some(("Hold to sign and send", Press::Footer(0), sign)),
        back: (if ended { "Close" } else { "Cancel" }, Press::Footer(1), true),
    };
    review_call(state, fb, &call);
}
