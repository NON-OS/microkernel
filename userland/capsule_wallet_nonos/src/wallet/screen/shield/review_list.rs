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

//! What the review says of each action of the shield service, as the
//! service read it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::consts::ticker;
use super::review_rows::with;
use crate::wallet::screen::side::pinned::Pinned;
use crate::wallet::screen::side::review_box::Row;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{decimals, ASSET_ETH};
use crate::wallet::shield::actions::amount;
use crate::wallet::shield::pool_code::code;
use crate::wallet::shield::pool_facts::short;
use crate::wallet::shield::pool_units::base_units;
use crate::wallet::state::shield_ui::*;

/* `amount` and `fee`, as the service wrote them: one figure when both are
 * in the coin of `asset`, else, or when one does not read, each its own. */
fn cost(asset: u8, amount: &str, fee: &str, fee_coin: &str) -> String {
    let (coin, dp) = (ticker(asset), decimals(asset));
    let both = coin == fee_coin;
    let sum = || base_units(amount, dp).ok()?.checked_add(base_units(fee, dp).ok()?);
    match both.then(sum).flatten() {
        Some(all) => format!("{} {coin}, fee included", exact_text(all, dp)),
        None => format!("{} and {} of fee", with(amount, coin), with(fee, fee_coin)),
    }
}

/// The amount, who receives it and the most the action can cost.
pub fn pinned(ui: &ShieldUi) -> Pinned {
    let (coin, eth) = (ticker(ui.asset), ticker(ASSET_ETH));
    if let (SHIELD_DEPOSIT | SHIELD_SETTLE, Some(r)) = (ui.from, &ui.review) {
        let to = match ui.from {
            SHIELD_DEPOSIT => "this wallet, in the shield",
            _ => "the payment proved before",
        };
        let most = match r.approval {
            true => format!("{}, all of it fee", with(&r.max_network_fee, eth)),
            false => cost(ui.asset, &r.amount, &r.max_network_fee, eth),
        };
        return Pinned { amount: with(&r.amount, coin), to: String::from(to), most, dear: None };
    }
    let fee = ui.quote.as_ref().map_or("", |q| &q.total_fee);
    let amount = amount(ui);
    let most = cost(ui.asset, &amount, fee, coin);
    let to = if ui.from == SHIELD_SEND { paid(&ui.to) } else { to_text(ui) };
    Pinned { amount: with(&amount, coin), to, most, dear: None }
}

fn paid(to: &str) -> String {
    match code(to, nonos_hd::sha256) {
        Some(code) => format!("{}, check code {code}", short(to)),
        None => String::from(to),
    }
}

pub fn rows(ui: &ShieldUi) -> Vec<Row> {
    let row = |name, value: String| Row { name, value, mono: true };
    let net = String::from(crate::wallet::chain::current().name);
    let net = Row { name: "Network", value: net, mono: false };
    let coin = ticker(ui.asset);
    if let (SHIELD_DEPOSIT | SHIELD_SETTLE, Some(r)) = (ui.from, &ui.review) {
        let does = if r.approval { "lets the pool take the amount" } else { "sends the amount" };
        let mut out = Vec::from([
            net,
            Row { name: "Transaction", value: String::from(does), mono: false },
            row("Pool fee", with(&r.pool_fee, coin)),
            row("Into the shield", with(&r.shielded, coin)),
            row("Network fee, at most", with(&r.max_network_fee, "ETH")),
        ]);
        if !r.valid_for.is_empty() {
            out.push(row("Valid for", format!("{} s", r.valid_for)));
        }
        return out;
    }
    let q = ui.quote.clone().unwrap_or_default();
    Vec::from([
        net,
        row("Lander fee", with(&q.network_fee, coin)),
        row("Protocol fee", with(&q.protocol_fee, coin)),
        row("Total fee", with(&q.total_fee, coin)),
        Row { name: "Proof", value: String::from("built on this machine"), mono: false },
    ])
}

fn to_text(ui: &ShieldUi) -> String {
    let to = ui.payee.withdraw_to.clone().unwrap_or_default();
    if ui.payee.to_meter {
        format!("the meter, {to}")
    } else if ui.payee.to_deposit.is_some() {
        format!("the order's deposit address, {to}")
    } else {
        to
    }
}
