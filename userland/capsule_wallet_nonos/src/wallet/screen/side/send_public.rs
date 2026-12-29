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

//! Send on the Ethereum side: the receiver, the amount and its coin, what
//! the account holds as it was read, and the review it leads to. A 0x
//! payment is public, and the screen says so before anything is typed.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::actions::actions_noted;
use super::fee_line::fee_line;
use super::field::{amount, field, AmountBox, Field};
use super::frame::begin;
use crate::wallet::look::ink::DIM;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::amounts;
use crate::wallet::screen::hits::Press;
use crate::wallet::send::dear::TOKEN_GAS;
use crate::wallet::send::gas::PLAIN_GAS;
use crate::wallet::send::{amount_text, asset_name, held, ASSET_ETH, ASSET_NOX};
use crate::wallet::state::agree::{seen, words};
use crate::wallet::state::{State, SEND_FIELD_AMOUNT, SEND_FIELD_TO};

const SUB: &str = "A 0x address is paid in public: anyone can see the amount, both \
    addresses and the time.";

/// The balance of the coin picked, as amounts.rs reads it.
fn holds(state: &State) -> String {
    match state.send.token {
        ASSET_ETH => amounts::eth(state),
        ASSET_NOX => amounts::nox(state),
        _ => amounts::usdc(state),
    }
}

pub fn send_public(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Send");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, SUB, crate::wallet::look::ink::SUB) + px(28);
    let to = core::str::from_utf8(&state.send.to_hex[..state.send.to_len]).unwrap_or("");
    let to = if to.is_empty() { String::new() } else { format!("0x{to}") };
    let f = Field {
        name: "To",
        value: &to,
        hint: "0x and 40 hex digits (Ctrl+V pastes)",
        tag: "Public payment",
        focused: state.send.focus == SEND_FIELD_TO,
    };
    y = field(fb, c.x, y, c.w, &f, Press::Field(SEND_FIELD_TO)) + px(24);
    let typed = amount_text(&state.send.amount);
    let a = AmountBox {
        value: &typed,
        focused: state.send.focus == SEND_FIELD_AMOUNT,
        coins: &["ETH", "NOX", "USDC"],
        picked: state.send.token,
    };
    y = amount(fb, c.x, y, c.w, &a, Press::Field(SEND_FIELD_AMOUNT)) + px(10);
    let coin = asset_name(state.send.token);
    let read = held(state, state.send.token).is_some();
    let have = if read {
        format!(
            "This account holds {} {coin}. {}",
            holds(state),
            words(seen(true, state.agree.public, false))
        )
    } else {
        format!("This account's {coin} is not read yet.")
    };
    y += wrapped(fb, c.x, y, c.w, Kind::Hint, &have, DIM);
    let (gas, eth) = match state.send.token {
        ASSET_ETH => (PLAIN_GAS, state.send.amount.scaled(18)),
        _ => (TOKEN_GAS, 0),
    };
    let (after, note) = fee_line(state, fb, (c.x, y, c.w), gas, eth);
    y = after + px(24);
    y = super::stops::stops(state, fb, c.x, y, c.w);
    let _ = y;
    let working = crate::wallet::act::working(state);
    let free = working.is_none() && state.agree.split.is_none();
    let review = if free && crate::wallet::screen::pay::click::ready(state) {
        Style::Primary
    } else {
        Style::Off
    };
    let all = if free && read { Style::Plain } else { Style::Off };
    let buttons = [
        (working.unwrap_or("Review payment"), review, Press::Footer(0)),
        ("Use all", all, Press::Footer(1)),
    ];
    let keys = [("Tab", "Next field"), ("Enter", "Review"), ("Esc", "Back")];
    let note = note.as_ref().map(|(head, words)| (head.as_str(), words.as_str()));
    actions_noted(fb, c, note, &buttons, &keys);
}
