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
 * a form of the pool is free to be typed in. */

use alloc::format;

use nonos_app_skeleton::PaintBuffer;

use super::consts::ticker;
use crate::wallet::etna::parts::fact::fact;
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{decimals, fee_text, Draft};
use crate::wallet::shield::pool_call::flow_asset;
use crate::wallet::shield::pool_facts::{facts, Asked, Spend};
use crate::wallet::state::shield_ui::Kind;
use crate::wallet::state::State;

/* Nothing signed or sent is under way: the form can be typed in. */
pub(super) fn idle(state: &State) -> bool {
    state.shield_ui.waiting.is_none()
        && state.shield_ui.flow.calls.is_empty()
        && !crate::wallet::act::running(state)
}

/// Whether the fields of a pool form take the keyboard.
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
    let what = match flow.kind {
        Kind::Deposit if flow.calls.len() == 2 && flow.at == 0 => "let the pool take the amount",
        Kind::Deposit => "pay into the pool",
        Kind::Send => "settle the private payment",
        Kind::Withdraw => "settle the withdrawal",
        Kind::Insert => "insert what is pending",
    };
    let step = format!("{} of {}, {what}", flow.at + 1, flow.calls.len());
    let mut h = fact(fb, x, y, w, "step", &step);
    let spend = match flow.kind {
        Kind::Send => Spend::Pay,
        Kind::Withdraw => Spend::Withdraw,
        _ => {
            h += fact(fb, x, y + h, w, "to", &checksummed_text(&d.to));
            h += fact(fb, x, y + h, w, "sends", &fee_text(d.value));
            return h + fact(fb, x, y + h, w, "network fee, at most", &fee_text(d.fee_cap_wei()));
        }
    };
    let asset = flow_asset(state);
    let amount = format!("{} {}", exact_text(flow.base, decimals(asset)), ticker(asset));
    let to = match spend {
        Spend::Pay => flow.to.clone(),
        Spend::Withdraw => checksummed_text(&flow.receiver),
    };
    let (from, contract) = (checksummed_text(&state.acct.address), checksummed_text(&d.to));
    let asked = Asked {
        spend,
        amount: &amount,
        to: &to,
        from: &from,
        contract: &contract,
        gas: d.gas,
        value_wei: d.value,
        fee_cap_wei: d.fee_cap_wei(),
    };
    for (label, text) in facts(&asked, |wei| exact_text(wei, 18)) {
        h += fact(fb, x, y + h, w, label, &text);
    }
    h
}
