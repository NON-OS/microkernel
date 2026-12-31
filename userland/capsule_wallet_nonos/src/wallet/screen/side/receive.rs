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

//! Receive on either side: the pool account's nox1 on the Private side,
//! the one LONEWOLF opens from the same words, and the open 0x account on
//! the Ethereum side, each as a QR large enough for a phone to read and as
//! text, with Copy at the foot. After the account has paid in public, the
//! Ethereum side offers a fresh account.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::{actions, top};
use super::frame::begin;
use super::home_absent::absent;
use super::notice::notice;
use super::receive_col::{private_col, public_col};
use crate::wallet::etna::parts::qr::qr;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::receive_address::address_text;
use crate::wallet::shield::pool_address::kept;
use crate::wallet::state::side::Side;
use crate::wallet::state::State;

const PUBLIC: &str = "Anyone can see what this address holds and every payment it makes.";
const PRIVATE: &str = "Nobody can see that you were paid here, or what you hold. The payer's \
    account can be seen using the pool, and how much, if it paid by a deposit.";
/// The QR's side: a nox1 is 177 modules, two pixels each at the least.
const QR_PRIVATE: u32 = 400;
const QR_PUBLIC: u32 = 240;
/// The narrowest column the address and what is known of it read well in.
const COLUMN: u32 = 180;

/// Whether the open account has sent a payment, as its nonce was read:
/// then a fresh account keeps new payments apart from it.
pub fn fresh_offered(state: &State) -> bool {
    state.side == Side::Ethereum && state.reads.nonce_ready && state.reads.live_nonce > 0
}

/// Whether this side has an address to copy now.
pub fn copyable(state: &State) -> bool {
    match state.side {
        Side::Private => absent(state).is_none() && kept(state).is_some(),
        Side::Ethereum => state.acct.address_ready,
    }
}

pub fn receive(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Receive");
    let private = state.side == Side::Private;
    let lead = if private { PRIVATE } else { PUBLIC };
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, lead, crate::wallet::look::ink::SUB) + px(28);
    if let Some(why) = state.failure {
        let end = notice(fb, c.x, y, c.w, "Not done", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    let room = top(c).saturating_sub(y + px(24));
    let off = absent(state).filter(|_| private);
    let value = match (private, off) {
        (true, Some(why)) => {
            notice(fb, c.x, y, c.w, "No private address", why);
            None
        }
        (true, None) => kept(state).map(|a| a.text.clone()),
        (false, _) => Some(alloc::format!("ethereum:{}", address_text(state))),
    };
    let mut side = 0;
    if let Some(v) = &value {
        side = px(if private { QR_PRIVATE } else { QR_PUBLIC }).min(room).min(c.w);
        /* Scrolled, a QR is drawn whole or not at all. */
        let s = crate::wallet::look::scroll::shift();
        crate::wallet::look::scroll::note(y + side);
        if y >= s && !qr(fb, c.x, y - s, side, v.as_bytes()) {
            side = 0;
        }
    }
    let gap = if side > 0 { side + px(32) } else { 0 };
    /* Beside the QR where a line of the address has room, else under it. */
    let col = if gap == 0 || c.w >= gap + px(COLUMN) {
        Rect::new(c.x + gap, y, c.w.saturating_sub(gap), room)
    } else {
        Rect::new(c.x, y + side + px(24), c.w, room)
    };
    match (private, off) {
        (true, None) => private_col(state, fb, col),
        (false, _) => public_col(state, fb, col),
        _ => {}
    }
    let copy = if copyable(state) { Style::Primary } else { Style::Off };
    let mut buttons = alloc::vec![("Copy address", copy, Press::Footer(0))];
    if fresh_offered(state) {
        buttons.push(("Use a fresh account", Style::Plain, Press::Footer(1)));
    }
    actions(fb, c, &buttons, &[("Enter", "Copy"), ("Esc", "Back")]);
}
