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

//! The pool's three forms on the Private side, one layout: a payment to a
//! nox1 address, a deposit from this account's public balance, and a
//! withdrawal to a 0x account. Each takes the amount and its coin, says
//! how much it can move as it was read, what anyone can see of it and what
//! stays hidden, then leads to its proof or review.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::actions::actions_noted;
use super::cells::{figure, pool};
use super::fee_line::fee_line;
use super::field::{amount, field, AmountBox, Field};
use super::frame::begin;
use super::pool_words::words;
use crate::wallet::look::ink::{DIM, SUB};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::amounts;
use crate::wallet::screen::hits::Press;
use crate::wallet::send::dear::{POOL_PAY_GAS, POOL_SPEND_GAS};
use crate::wallet::send::ASSET_ETH;
use crate::wallet::shield::pool_call::contract;
use crate::wallet::shield::pool_code::code;
use crate::wallet::shield::pool_units::base_units;
use crate::wallet::state::shield_ui::{FIELD_AMOUNT, FIELD_TO, SHIELD_DEPOSIT, SHIELD_WITHDRAW};
use crate::wallet::state::State;

const COINS: [&str; 3] = ["ETH", "NOX", "USDC"];

/// How much the form can move of the coin picked, as it was read: the
/// public balance for a deposit, the pool's spendable notes otherwise.
fn up_to(state: &State, coin: &str) -> String {
    let a = state.shield_ui.asset;
    if state.shield_ui.screen == SHIELD_DEPOSIT {
        if crate::wallet::send::held(state, a).is_none() {
            return format!("This account's {coin} is not read yet.");
        }
        let held = [amounts::eth, amounts::nox, amounts::usdc][usize::from(a.min(2))](state);
        return format!("This account holds {held} {coin}.");
    }
    let [spend, _] = pool(state.shield_ui.pool.as_ref(), contract(a), a);
    let one =
        if state.shield_ui.screen == SHIELD_WITHDRAW { "withdrawal" } else { "private payment" };
    match figure(&spend) {
        Some(f) => format!("Up to {f} {coin} in one {one}."),
        None => String::from("The pool is not read yet, so how much can be moved is not known."),
    }
}

pub fn send_private(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let ui = &state.shield_ui;
    let w = words(ui.screen);
    plain(fb, c.x, c.y, Kind::Title, w.title);
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, w.lead, SUB) + px(28);
    let idle = super::proving::idle(state);
    if let Some((hint, tag)) = w.to {
        /* A nox1 address is 2,009 letters: its start and end stand for it. */
        let to = crate::wallet::shield::pool_facts::short(&ui.to);
        let focused = idle && ui.focus == FIELD_TO;
        let f = Field { name: "To", value: &to, hint, tag, focused };
        y = field(fb, c.x, y, c.w, &f, Press::Field(FIELD_TO)) + px(24);
        if let Some(code) = code(&ui.to, nonos_hd::sha256) {
            let said = format!("Check code {code}. The receiver sees the same on Receive.");
            y += wrapped(fb, c.x, y - px(14), c.w, Kind::Hint, &said, DIM) + px(10);
        }
    }
    let a = AmountBox {
        value: &ui.amount,
        focused: idle && (w.to.is_none() || ui.focus == FIELD_AMOUNT),
        coins: &COINS,
        picked: ui.asset,
    };
    y = amount(fb, c.x, y, c.w, &a, Press::Field(FIELD_AMOUNT)) + px(10);
    let coin = COINS.get(usize::from(ui.asset)).copied().unwrap_or("ETH");
    y += wrapped(fb, c.x, y, c.w, Kind::Hint, &up_to(state, coin), DIM);
    let mut note = None;
    if idle {
        let gas = if ui.screen == SHIELD_DEPOSIT { POOL_PAY_GAS } else { POOL_SPEND_GAS };
        let eth = if ui.asset == ASSET_ETH { base_units(&ui.amount, 18).unwrap_or(0) } else { 0 };
        (y, note) = fee_line(state, fb, (c.x, y, c.w), gas, eth);
    }
    y += px(24);
    y = super::stops::stops(state, fb, c.x, y, c.w);
    y = super::proving::proving(state, fb, c.x, y, c.w);
    let bottom = super::actions::top(c).saturating_sub(px(24));
    super::seen_by::seen_by(fb, c.x, y, c.w, bottom, (w.seen, w.hidden));
    let to_ok = w.to.is_none() || !ui.to.is_empty() || ui.screen == SHIELD_WITHDRAW;
    let ready = idle && to_ok && !ui.amount.is_empty() && state.agree.split.is_none();
    let (label, style) = match super::proving::stalled(state) {
        true => ("Review again", Style::Primary),
        false if ready => (w.press, Style::Primary),
        false => (w.press, Style::Off),
    };
    let keys = [("Tab", "Next field"), ("Enter", w.key), ("Esc", "Back")];
    let note = note.as_ref().map(|(head, words)| (head.as_str(), words.as_str()));
    actions_noted(fb, c, note, &[(label, style, Press::Footer(0))], &keys);
}
