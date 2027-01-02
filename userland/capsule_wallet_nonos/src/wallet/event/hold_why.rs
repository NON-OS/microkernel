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

//! Why a hold signed nothing, kept on `State.unsigned` and said on the
//! review itself (screen/side/stops.rs) until the next hold or another
//! screen. A person who held the button and sees nothing happen has to
//! know whether to hold it again.

use crate::wallet::arm::moves::Shown;
use crate::wallet::state::State;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The wallet had not had focus over the review for a second.
    Early,
    /// The amount, the receiver or the cost was not in sight yet.
    Unseen,
    /// A review is being read, or a payment is going out.
    Working,
    /// No route, or two nodes that disagree: said on the screen beside it.
    Stopped,
    /// The button was not drawn as one that works.
    Undrawn,
    /// Let go before it was full.
    LetGo,
    /// Another window took the focus under it.
    Focus,
    /// What would be signed changed under it.
    Changed,
}

impl Why {
    pub fn says(self) -> &'static str {
        match self {
            Why::Early => {
                "The wallet has to be in front for a second first. Hold the button, or Enter, \
                 once more."
            }
            Why::Unseen => "Scroll until the amount, the receiver and the cost were shown.",
            Why::Working => {
                "The wallet is still at work on the last step. Hold again once it ends."
            }
            Why::Stopped => "There is no route, or two nodes disagree.",
            Why::Undrawn => "The button was not ready yet. Hold it once more.",
            Why::LetGo => "It was let go too soon. Hold it until the button is full.",
            Why::Focus => "Another window came in front. Hold the button, or Enter, once more.",
            Why::Changed => "The payment changed while it was held. Read it again, then hold.",
        }
    }
}

/// Why the presses of a screen are stopped now (hold_sign.rs, `barred`).
pub(super) fn barred(state: &State) -> Why {
    if crate::wallet::screen::side::pinned::waits() {
        return Why::Unseen;
    }
    if crate::wallet::act::working(state).is_some() {
        return Why::Working;
    }
    Why::Stopped
}

/// The words for the review on show, if the last hold on it signed nothing.
pub fn unsigned(state: &State) -> Option<&'static str> {
    let on = crate::wallet::arm::on_show::on_show(state).is_some_and(Shown::review);
    state.unsigned.filter(|_| on).map(Why::says)
}
