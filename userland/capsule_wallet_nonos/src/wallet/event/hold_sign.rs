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

//! Every press that moves value or signs is held (arm/moves.rs, send/hold.rs),
//! on every screen and by Enter too: it starts once the screen is armed,
//! and acts when it was held long enough over the same thing with focus.
//! Letting go, losing focus or any change to it ends it, nothing done.

use nonos_app_skeleton::EventOutcome;

use super::hold_why::Why;
use crate::wallet::arm::covers::covers;
use crate::wallet::arm::moves::{moves, Shown};
use crate::wallet::arm::on_show::{enter, on_show};
use crate::wallet::net::WalletRoute;
use crate::wallet::order::guard::poll::{focused, now};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::send::hold::Step;
use crate::wallet::state::State;

const LET_GO: &[u8] = b"let go before it was full: nothing was done";
const NOT_NOW: &[u8] = b"not now: no route, two nodes that disagree, or work under way";

/// Whether nothing can be signed now: a payment going out, no route, two
/// nodes that disagree, or an amount, receiver or cost not yet seen. The
/// button, the press and the tick all ask it.
pub fn stopped(state: &State) -> bool {
    crate::wallet::act::working(state).is_some()
        || crate::wallet::screen::side::pinned::waits()
        || state.agree.split.is_some()
        || matches!(state.net.link.route, Some(WalletRoute::Down(_)) | None)
}

/// Whether the held presses of `shown` are stopped: an attest and the
/// screens that keep their own state need no node of this wallet.
fn barred(state: &State, shown: Shown) -> bool {
    use Shown::{PayReview, PublisherReview, ShieldReview, StakeReview};
    let sends = matches!(shown, PayReview | StakeReview | ShieldReview | PublisherReview);
    crate::wallet::screen::side::pinned::waits() || (sends && stopped(state))
}

/// Whether the review on show may be signed, as `barred` says.
pub fn open(state: &State) -> bool {
    on_show(state).is_some_and(|shown| !barred(state, shown))
}

/// `press`, or Enter when None: held from now when it moves value or signs,
/// or why not. None for any other press.
pub fn begin(state: &mut State, press: Option<Press>) -> Option<EventOutcome> {
    begin_at(state, press, focused(), now())
}

/// The same at `now`, `focused` as the window manager said.
pub fn begin_at(
    state: &mut State,
    press: Option<Press>,
    focused: bool,
    now: u64,
) -> Option<EventOutcome> {
    let shown = on_show(state).filter(|s| moves(*s, press))?;
    let press = press.unwrap_or_else(|| enter(state, shown));
    let held_back = crate::wallet::arm::gate::held_back(state, shown, focused, now);
    if let Some(why) = held_back.or_else(|| barred(state, shown).then_some(NOT_NOW)) {
        let early = held_back.is_some() && !crate::wallet::screen::side::pinned::waits();
        let said = if early { Why::Early } else { super::hold_why::barred(state) };
        state.status = why;
        state.unsigned = Some(said);
        return Some(EventOutcome::Repaint);
    }
    /* Only what the last paint drew as a button that works. */
    if !hits::placed(press) {
        state.unsigned = Some(Why::Undrawn);
        return Some(EventOutcome::Repaint);
    }
    state.unsigned = None;
    state.holding = Some((shown, press));
    state.hold = state.hold.press(now, covers(state, shown, press));
    Some(EventOutcome::Repaint)
}

/// The key or button let go: a hold under way ends with nothing done.
pub fn release(state: &mut State) -> EventOutcome {
    if state.holding.take().is_none() {
        return EventOutcome::Idle;
    }
    state.hold = state.hold.release();
    state.status = LET_GO;
    state.unsigned = Some(Why::LetGo);
    EventOutcome::Repaint
}

/// One look while a hold is under way; whether the frame must be painted.
pub fn tick(state: &mut State) -> bool {
    state.holding.is_some() && tick_at(state, focused(), now())
}

/// The same at `now`, `focused` as the window manager said.
pub fn tick_at(state: &mut State, focused: bool, now: u64) -> bool {
    let Some((shown, press)) = state.holding else { return false };
    let stands = on_show(state) == Some(shown) && hits::placed(press) && !barred(state, shown);
    let (hold, step) = state.hold.step(now, covers(state, shown, press), focused && stands);
    state.hold = hold;
    if !hold.holding() {
        state.holding = None;
        state.unsigned = (step != Step::Sign).then(|| ended(state, shown, press, focused));
    }
    if step == Step::Sign {
        let _ = super::etna_click::act(state, press);
    }
    true
}

/// Why the hold of `press` on `shown` ended under the hand.
fn ended(state: &State, shown: Shown, press: Press, focused: bool) -> Why {
    if !focused {
        Why::Focus
    } else if barred(state, shown) {
        super::hold_why::barred(state)
    } else if hits::placed(press) {
        Why::Changed
    } else {
        Why::Undrawn
    }
}

/// How far the hold of `press` is, in thousandths; None when it is not held.
pub fn share(state: &State, press: Press) -> Option<u32> {
    let (shown, _) = state.holding.filter(|(_, held)| *held == press)?;
    match state.hold.step(now(), covers(state, shown, press), true).1 {
        Step::Held(k) => Some(k),
        _ => None,
    }
}

/// The held press and how far it is, on a screen whose button does not fill
/// by itself: the bar over it is drawn last (paint/dispatch.rs).
pub fn bar(state: &State) -> Option<(Press, u32)> {
    let (shown, press) = state.holding?;
    let fills = match shown {
        Shown::Consent => {
            let p = state.meter.purchase.as_deref()?;
            crate::wallet::screen::purchase::consent::lines(p).is_some()
        }
        s => s.review() || s == Shown::Remove,
    };
    share(state, press).filter(|_| !fills).map(|k| (press, k))
}
