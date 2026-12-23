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

//! Home of the Ethereum side: the open 0x account's ETH as the node gave
//! it, what anyone can see of it, the three things done from here, each
//! coin it holds, and what a plain payment costs in fees now.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;

use super::cells::{eth6, figure as shown, public};
use super::figure::{figure, Figure};
use super::frame::begin;
use super::table::{table, Cell};
use crate::wallet::etna::groups::shortened;
use crate::wallet::look::ink::DIM;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{px, wrapped};
use crate::wallet::look::shapes::{button, button_h, Style};
use crate::wallet::screen::amounts;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::state::agree::seen;
use crate::wallet::state::State;

/// The gas of a plain ETH payment.
const PLAIN_GAS: u128 = 21_000;

pub fn home_public(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let eth = public(amounts::eth(state));
    let split = state.agree.split.as_ref();
    let over = format!(
        "Account {} \u{b7} {}",
        u16::from(state.acct.open) + 1,
        shortened(&checksummed_text(&state.acct.address))
    );
    let f = Figure {
        over: &over,
        value: shown(&eth),
        unit: "ETH",
        seen: seen(state.reads.balance_ready, state.agree.public, split.is_some()),
        sub: "Anyone can see this account, what it holds and every payment it makes.",
    };
    let mut y = figure(fb, c.x, c.y, c.w * 70 / 100, &f) + px(28);
    let send = if split.is_some() { Style::Off } else { Style::Primary };
    let mut x = c.x;
    for (label, style, press) in [
        ("Send", send, Press::Send),
        ("Receive", Style::Plain, Press::Receive),
        ("Accounts", Style::Plain, Press::Accounts),
        ("Stake NOX", Style::Plain, Press::Row(0)),
    ] {
        let r = button(fb, x, y, label, style);
        if style != Style::Off {
            hits::put(press, r);
        }
        x += r.w + px(12);
    }
    y += button_h() + px(36);
    y = super::notices::notices(state, fb, c.x, y, c.w, false);
    if let Some(s) = split {
        super::split::split(fb, c.x, y, c.w, s);
        return;
    }
    let cells = [[eth], [public(amounts::nox(state))], [public(amounts::usdc(state))]];
    let rows: [(&str, &[Cell]); 3] = [("ETH", &cells[0]), ("NOX", &cells[1]), ("USDC", &cells[2])];
    y = table(fb, c.x, y, c.w, &[3, 2], &["", "Balance"], &rows) + px(20);
    let fee = if state.reads.fee_ready {
        let wei = u128::from(state.reads.fee_wei).saturating_mul(PLAIN_GAS);
        format!("A plain ETH payment costs about {} ETH in network fees now.", eth6(wei))
    } else {
        alloc::string::String::from("The network fee is not read yet.")
    };
    wrapped(fb, c.x, y, c.w, Kind::Hint, &fee, DIM);
}
