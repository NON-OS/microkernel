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

//! Send on the Private side: a nox1 receiver, the amount and its coin, how
//! much one payment can move as the pool was read, what anyone can see of
//! it and what stays hidden, then the proof that leads to its review.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::actions::actions;
use super::cells::{figure, pool};
use super::field::{amount, field, AmountBox, Field};
use super::frame::begin;
use crate::wallet::look::ink::{DIM, SUB};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::hits::Press;
use crate::wallet::shield::pool_call::contract;
use crate::wallet::state::shield_ui::{FIELD_AMOUNT, FIELD_TO};
use crate::wallet::state::State;

const LEAD: &str = "A nox1 address is paid privately. For a 0x address, use the Ethereum side.";

/// How much one payment of the coin picked can move, as the pool was read.
fn up_to(state: &State, coin: &str) -> String {
    let a = state.shield_ui.asset;
    let [spend, _] = pool(state.shield_ui.pool.as_ref(), contract(a), a);
    match figure(&spend) {
        Some(f) => format!("Up to {f} {coin} in one private payment."),
        None => String::from("The pool is not read yet, so how much can be paid is not known."),
    }
}

pub fn send_private(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let ui = &state.shield_ui;
    plain(fb, c.x, c.y, Kind::Title, "Send privately");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, LEAD, SUB) + px(28);
    let idle = super::proving::idle(state);
    /* A nox1 address is 2,009 letters: its start and end stand for it. */
    let to = crate::wallet::shield::pool_facts::short(&ui.to);
    let f = Field {
        name: "To",
        value: &to,
        hint: "a nox1 address (Ctrl+V pastes)",
        tag: "Private payment",
        focused: idle && ui.focus == FIELD_TO,
    };
    y = field(fb, c.x, y, c.w, &f, Press::Field(FIELD_TO)) + px(24);
    let coins = ["ETH", "NOX", "USDC"];
    let a = AmountBox {
        value: &ui.amount,
        focused: idle && ui.focus == FIELD_AMOUNT,
        coins: &coins,
        picked: ui.asset,
    };
    y = amount(fb, c.x, y, c.w, &a, Press::Field(FIELD_AMOUNT)) + px(10);
    let coin = coins.get(usize::from(ui.asset)).copied().unwrap_or("ETH");
    y += wrapped(fb, c.x, y, c.w, Kind::Hint, &up_to(state, coin), DIM) + px(24);
    y = super::stops::stops(state, fb, c.x, y, c.w);
    y = super::proving::proving(state, fb, c.x, y, c.w);
    super::seen_by::seen_by(fb, c.x, y, c.w, actions_top(c));
    let ready = idle && !ui.to.is_empty() && !ui.amount.is_empty() && state.agree.split.is_none();
    let (label, style) = match super::proving::stalled(state) {
        true => ("Review again", Style::Primary),
        false if ready => ("Prove payment", Style::Primary),
        false => ("Prove payment", Style::Off),
    };
    actions(
        fb,
        c,
        &[(label, style, Press::Footer(0))],
        &[("Tab", "Next field"), ("Enter", "Prove"), ("Esc", "Back")],
    );
}

fn actions_top(c: nonos_toolkit::widgets::Rect) -> u32 {
    super::actions::top(c).saturating_sub(px(24))
}
