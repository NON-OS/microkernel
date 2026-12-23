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

//! The foot of a review: the button that signs while held, filling as the
//! hold goes on, Go back, and the keys. The button is off while a payment
//! goes out, while there is no route, or while two nodes disagree.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::{actions, top};
use crate::wallet::look::pen::px;
use crate::wallet::look::shapes::{hold_button, Style};
use crate::wallet::net::WalletRoute;
use crate::wallet::order::guard::poll::now;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::send::hold::{of, Step};
use crate::wallet::send::Draft;
use crate::wallet::state::State;

const LABEL: &str = "Hold to sign and send";

/// The row under a review; `back` names the second button: Go back keeps
/// the form, Cancel drops a proved call.
pub fn sign_row(state: &State, fb: &mut PaintBuffer, c: Rect, draft: Option<&Draft>, back: &str) {
    let routed = !matches!(state.net.link.route, Some(WalletRoute::Down(_)) | None);
    let free = crate::wallet::act::working(state).is_none() && state.agree.split.is_none();
    let on = draft.is_some() && routed && free;
    let share = draft.and_then(|d| match state.hold.step(now(), of(d), true).1 {
        Step::Held(k) => Some(k),
        _ => None,
    });
    crate::wallet::look::scroll::close(fb, top(c).saturating_sub(px(12)));
    let r = hold_button(fb, c.x, top(c), LABEL, share, on);
    if on {
        hits::put(Press::Footer(0), r);
    }
    let rest = Rect::new(c.x + r.w + px(12), c.y, c.w.saturating_sub(r.w + px(12)), c.h);
    let second = [(back, Style::Plain, Press::Footer(1))];
    actions(fb, rest, &second, &[("Hold Enter", "Sign"), ("Esc", "Back")]);
}
