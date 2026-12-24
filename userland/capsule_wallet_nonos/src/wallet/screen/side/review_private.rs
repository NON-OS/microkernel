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

//! The review of a call of the pool, as it will be signed: a private
//! payment or a withdrawal with what was asked, a deposit or an insert
//! with where it goes and what it sends, each with the most its fee can
//! come to and how it leaves. It signs only while held, as every review.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::actions::top;
use super::review_box::{review_box, signed, Room, Row};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{decimals, fee_text, Draft};
use crate::wallet::shield::actions::coin;
use crate::wallet::shield::pool_call::flow_asset;
use crate::wallet::shield::pool_facts::{facts, Asked, Spend};
use crate::wallet::state::shield_ui::Kind as Call;
use crate::wallet::state::State;

/// The title of the review of a call of `kind`.
pub fn title(kind: Call) -> &'static str {
    match kind {
        Call::Deposit => "Review deposit",
        Call::Send => "Review private payment",
        Call::Withdraw => "Review withdrawal",
        Call::Insert => "Review insert",
    }
}

/* A first letter in capitals, as a row names it. */
fn named(label: &'static str) -> &'static str {
    match label {
        "pays privately" => "Pays privately",
        "withdraws" => "Withdraws",
        "to" => "To",
        "from" => "From",
        "contract" => "Pool contract",
        "gas limit" => "Gas limit",
        "network fee, at most" => "Network fee, at most",
        _ => "This account pays, at most",
    }
}

/// What call `at` of `calls` does.
pub fn does(kind: Call, at: usize, calls: usize) -> &'static str {
    match kind {
        Call::Deposit if calls == 2 && at == 0 => "lets the pool take the amount",
        Call::Deposit => "pays into the pool",
        Call::Send => "settles the private payment",
        Call::Withdraw => "settles the withdrawal",
        Call::Insert => "inserts what is waiting",
    }
}

/// The amount large and the rows of the call `d` under review.
pub fn rows(state: &State, d: &Draft) -> (String, Vec<Row>) {
    let flow = &state.shield_ui.flow;
    let asset = flow_asset(state);
    let amount = format!("{} {}", exact_text(flow.base, decimals(asset)), coin(asset));
    let spend = match flow.kind {
        Call::Send => Spend::Pay,
        Call::Withdraw => Spend::Withdraw,
        kind => {
            let row = |name, value| Row { name, value, mono: true };
            let rows = Vec::from([
                row("To", checksummed_text(&d.to)),
                row("From", checksummed_text(&state.acct.address)),
                row("ETH sent with the call", fee_text(d.value)),
                row("Network fee, at most", fee_text(d.fee_cap_wei())),
            ]);
            /* What a deposit moves is what was asked: a token's call sends
             * no ETH, and its first only lets the pool take the amount. */
            return (if kind == Call::Deposit { amount } else { fee_text(d.value) }, rows);
        }
    };
    let to = match spend {
        Spend::Pay => flow.to.clone(),
        Spend::Withdraw => checksummed_text(&flow.receiver),
    };
    let sender = crate::wallet::accounts::signer(state, d.from);
    let from = sender.map_or_else(String::from, |s| checksummed_text(&s.address));
    let contract = checksummed_text(&d.to);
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
    let rows = facts(&asked, |wei| exact_text(wei, 18))
        .into_iter()
        .skip(1)
        .map(|(label, value)| Row { name: named(label), value, mono: true })
        .collect();
    (amount, rows)
}

const FROM: &str = "This call and its fee are paid by the Private side's own 0x account, \
    m/44'/60'/0'/0/1 of these words. The account the Ethereum side shows does not appear in it.";

pub fn review_private(state: &State, fb: &mut PaintBuffer, d: &Draft) {
    let c = super::frame::begin(state, fb);
    let flow = &state.shield_ui.flow;
    plain(fb, c.x, c.y, Kind::Title, title(flow.kind));
    let mut y = c.y + line(Kind::Title) + px(22);
    y = super::stops::stops(state, fb, c.x, y, c.w);
    /* A settle leaves from the settle account, and the person is told so
     * before confirming. */
    if d.from == crate::wallet::send::Sender::Settle {
        y = super::notice::notice(
            fb,
            c.x,
            y,
            c.w,
            "Sent from the Private side's own account",
            FROM,
        ) + px(20);
    }
    let (amount, mut all) = rows(state, d);
    let calls = flow.calls.len();
    let step = format!("{} of {calls}, {}", flow.at + 1, does(flow.kind, flow.at, calls));
    all.push(Row { name: "Call", value: step, mono: false });
    let route = state.net.link.route.map_or("no route", |r| r.label());
    all.push(Row { name: "Leaves through", value: format!("{route}, to one node"), mono: false });
    let room = Room { x: c.x, y, w: c.w, bottom: top(c).saturating_sub(px(20)) };
    review_box(fb, &room, &amount, signed(state.hold), &all);
    super::sign_row::sign_row(state, fb, c, Some(d), "Cancel");
}
