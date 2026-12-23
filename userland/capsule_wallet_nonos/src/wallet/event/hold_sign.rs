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

//! The hold that signs (send/hold.rs), on the two reviews: a public
//! payment's (Send, review stage) and the pool's call under review. Its
//! press needs the screen armed, as every press that signs does (arm/);
//! the tick signs once the hold is long enough, or ends it.

use nonos_app_skeleton::EventOutcome;

use crate::wallet::net::WalletRoute;
use crate::wallet::order::guard::poll::{focused, now};
use crate::wallet::screen::hits::Press;
use crate::wallet::send::hold::{of, Step};
use crate::wallet::send::{Draft, STAGE_REVIEW};
use crate::wallet::state::{State, VIEW_SEND, VIEW_SHIELD};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Review {
    Pay,
    Pool,
}

/* The review on show and what it would sign. */
fn review(state: &State) -> Option<(Review, &Draft)> {
    match state.view {
        VIEW_SEND if state.send.stage == STAGE_REVIEW => {
            state.send.draft.as_ref().map(|d| (Review::Pay, d))
        }
        VIEW_SHIELD => state.shield_ui.flow.draft.as_ref().map(|d| (Review::Pool, d)),
        _ => None,
    }
}

/// Whether a review that signs by holding is on show.
pub fn on_review(state: &State) -> bool {
    review(state).is_some()
}

/// Whether nothing can be signed now: a payment going out, no route, two
/// nodes that disagree, or an amount, receiver or cost not yet seen. The
/// button, the press and the tick all ask it.
pub fn stopped(state: &State) -> bool {
    crate::wallet::act::working(state).is_some()
        || crate::wallet::screen::side::pinned::waits()
        || state.agree.split.is_some()
        || matches!(state.net.link.route, Some(WalletRoute::Down(_)) | None)
}

/// The sign button pressed, or Enter on a review: the hold begins.
pub fn start(state: &mut State) -> EventOutcome {
    if let Some(out) = crate::wallet::arm::gate::held_back(state, Some(Press::Footer(0))) {
        return out;
    }
    let Some(digest) = review(state).map(|(_, d)| of(d)) else { return EventOutcome::Idle };
    if stopped(state) {
        return EventOutcome::Idle;
    }
    state.hold = state.hold.press(now(), digest);
    EventOutcome::Repaint
}

/// The key or button let go: a hold under way ends with nothing signed.
pub fn release(state: &mut State) -> EventOutcome {
    if !state.hold.holding() {
        return EventOutcome::Idle;
    }
    state.hold = state.hold.release();
    EventOutcome::Repaint
}

/// One look while a hold is under way; whether the frame must be painted.
pub fn tick(state: &mut State) -> bool {
    if !state.hold.holding() {
        return false;
    }
    let shown = review(state).map(|(r, d)| (r, of(d)));
    let digest = shown.map_or([0; 8], |(_, d)| d);
    let (hold, step) =
        state.hold.step(now(), digest, focused() && shown.is_some() && !stopped(state));
    state.hold = hold;
    if step == Step::Sign {
        match shown.map(|(r, _)| r) {
            Some(Review::Pay) => {
                let _ = crate::wallet::screen::pay::click::confirm(state);
            }
            Some(Review::Pool) => crate::wallet::shield::pool_flow::confirm(state),
            None => {}
        }
    }
    true
}
