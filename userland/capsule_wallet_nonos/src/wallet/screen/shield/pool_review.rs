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
/* A call of a deposit under review, as it will be signed, and whether
 * the deposit form is free to be typed in. */

use alloc::format;

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::etna::parts::fact::fact;
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::{fee_text, Draft};
use crate::wallet::state::State;

/* Nothing signed or sent is under way: the form can be typed in. */
pub(super) fn idle(state: &State) -> bool {
    state.shield_ui.waiting.is_none()
        && state.shield_ui.flow.calls.is_empty()
        && !crate::wallet::act::running(state)
}

/// Whether the amount field of the form takes the keyboard.
pub fn typing(state: &State) -> bool {
    crate::wallet::shield::pool_open::there() && !crate::wallet::shield::open::here() && idle(state)
}

pub(super) fn review(
    state: &State,
    fb: &mut PaintBuffer,
    d: &Draft,
    x: u32,
    y: u32,
    w: u32,
) -> u32 {
    let flow = &state.shield_ui.flow;
    let approval = flow.calls.len() == 2 && flow.at == 0;
    let what = if approval { "let the pool take the amount" } else { "pay into the pool" };
    let step = format!("{} of {}, {what}", flow.at + 1, flow.calls.len());
    let mut h = fact(fb, x, y, w, "step", &step);
    h += fact(fb, x, y + h, w, "to", &checksummed_text(&d.to));
    h += fact(fb, x, y + h, w, "sends", &format!("{} ETH", fee_text(d.value)));
    h + fact(fb, x, y + h, w, "network fee, at most", &format!("{} ETH", fee_text(d.fee_cap_wei())))
}
