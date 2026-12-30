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
//! come to, how it leaves and what an onlooker sees of it. It signs only while held, as every review.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::pinned::Pinned;
use super::review_box::{review_box, seen, signed_now, way, Room, Row};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::dear::dear;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{decimals, fee_text, Draft, ASSET_ETH};
use crate::wallet::shield::actions::coin;
use crate::wallet::shield::pool_call::flow_asset;
use crate::wallet::shield::pool_code::code;
use crate::wallet::shield::pool_facts::{facts, short, Asked, Spend};
use crate::wallet::state::shield_ui::Kind as Call;
use crate::wallet::state::State;

/// The title of the review of a call of `kind`.
pub fn title(kind: Call) -> &'static str {
    match kind {
        Call::Deposit => "Review deposit",
        Call::Send => "Review private payment",
        Call::Withdraw => "Review withdrawal",
        Call::Insert => "Review insert",
        Call::Claim => "Review claim",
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
        Call::Claim => "pays what the pool keeps",
    }
}

/// The amount large and the rows of the call `d` under review.
pub fn rows(state: &State, d: &Draft) -> (String, Vec<Row>) {
    let flow = &state.shield_ui.flow;
    let asset = flow_asset(state);
    let amount = format!("{} {}", exact_text(flow.base, decimals(asset)), coin(asset));
    let spend = match flow.kind {
        Call::Send => Spend::Pay,
        Call::Withdraw | Call::Claim => Spend::Withdraw,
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

/// What an onlooker sees of a call of `kind` and what stays hidden.
pub fn onlooker(kind: Call) -> (&'static str, &'static str) {
    match kind {
        Call::Send => (
            "the Private side's own 0x account used the pool, and when",
            "who is paid, how much, and the account your Ethereum side shows",
        ),
        Call::Withdraw => (
            "the account paid, the amount, when, and the Private side's own 0x account",
            "which notes paid for it",
        ),
        Call::Deposit => ("this 0x account, the amount and when", "where it goes in the pool"),
        Call::Insert => {
            ("the Private side's own 0x account, and what it inserts", "whose payments they are")
        }
        Call::Claim => ("who sent it, who is paid, the amount and when", "nothing"),
    }
}

/// The amount, who receives it and the most the call `d` can cost. The
/// first call of a token's deposit moves only its fee.
pub fn pinned(state: &State, d: &Draft, amount: String) -> Pinned {
    let flow = &state.shield_ui.flow;
    let to = match flow.kind {
        Call::Send => {
            let code = code(&flow.to, nonos_hd::sha256);
            let code = code.unwrap_or_else(|| String::from("not known"));
            format!("{}, check code {code}", short(&flow.to))
        }
        Call::Withdraw | Call::Claim => checksummed_text(&flow.receiver),
        Call::Deposit | Call::Insert => checksummed_text(&d.to),
    };
    let asset = flow_asset(state);
    let eth = asset == ASSET_ETH;
    let dear = eth.then(|| dear(d.fee_cap_wei(), flow.base)).flatten();
    /* The pool pays the amount: the sender pays the fee alone. */
    if flow.kind == Call::Claim {
        let most = super::cost::figure(coin(asset), false, 0, 0, d.fee_cap_wei());
        return Pinned { amount, to, most, dear };
    }
    let allows = flow.kind == Call::Deposit && flow.at + 1 < flow.calls.len();
    let (asset, moved) = match flow.kind {
        Call::Insert => (ASSET_ETH, d.value),
        Call::Deposit if asset == ASSET_ETH => (asset, d.value),
        _ if allows => (asset, 0),
        _ => (asset, flow.base),
    };
    let most = super::cost::named(asset, coin(asset), moved, d.fee_cap_wei());
    Pinned { amount, to, most, dear }
}

/// What is pinned and every row of the review of `d`, in order.
pub fn review_all(state: &State, d: &Draft) -> (Pinned, Vec<Row>) {
    let flow = &state.shield_ui.flow;
    let (amount, mut all) = rows(state, d);
    all.retain(|r| !matches!(r.name, "To" | "This account pays, at most"));
    let (anyone, nobody) = onlooker(flow.kind);
    let from = all.iter().position(|r| r.name == "From").map_or(all.len(), |i| i + 1);
    all.splice(from..from, seen(anyone, nobody));
    let calls = flow.calls.len();
    let step = format!("{} of {calls}, {}", flow.at + 1, does(flow.kind, flow.at, calls));
    all.push(Row { name: "Call", value: step, mono: false });
    if flow.kind == Call::Claim {
        let value = String::from("anyone, and the pool pays only the receiver");
        all.push(Row { name: "Who can claim", value, mono: false });
    }
    all.insert(0, way(d.chain_id, state.net.link.route.map_or("no route", |r| r.label())));
    /* What a person decides by comes first, where larger words cut the
     * rows off; the contract and the gas are read by scrolling. */
    all.sort_by_key(|r| matches!(r.name, "Pool contract" | "Gas limit"));
    (pinned(state, d, amount), all)
}

pub fn review_private(state: &State, fb: &mut PaintBuffer, d: &Draft) {
    let c = super::frame::begin(state, fb);
    let flow = &state.shield_ui.flow;
    plain(fb, c.x, c.y, Kind::Title, title(flow.kind));
    let mut y = c.y + line(Kind::Title) + px(22);
    y = super::stops::stops(state, fb, c.x, y, c.w);
    let (p, all) = review_all(state, d);
    y = p.first(fb, c, y);
    let room = Room { x: c.x, y, w: c.w, bottom: p.bottom(c) };
    review_box(fb, &room, &p.amount, signed_now(state), &all);
    p.foot(fb, c);
    super::sign_row::sign_row(state, fb, c, Some(d), "Cancel");
}
