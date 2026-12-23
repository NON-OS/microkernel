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
//! The purchase of a work sale: what each step says, its rows, and Buy.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::EventOutcome;

use crate::wallet::order::fees::exact;
use crate::wallet::order::guard::poll::{focused, now};
use crate::wallet::order::intake::Step;
use crate::wallet::order::terms::arming::buy_armed;
use crate::wallet::order::work::WorkBuy;
use crate::wallet::order::work_buy::{buy_work, buyable_work};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::state::State;

const CONSENT: &str = "Buy it once, outright. The meter pays the price in NOX from its own      address to the seller's listing on the work settlement. Nothing is held in escrow: the      price does not come back if the app disappoints.";
const BUYING: &str = "The meter is signing the price's approval and the purchase.";
const CONFIRMING: &str = "Waiting for the chain to mine the purchase.";
const BOUGHT: &str = "Bought. Install it from the store: the market reads this order from the      chain before it lets the install go on.";

/// The screen lead and the action beside Close, for the steps of a work sale.
pub fn lead(step: &Step) -> (&'static str, Option<&'static str>) {
    match step {
        Step::Buying(..) => (BUYING, None),
        Step::BuyConfirming(..) => (CONFIRMING, None),
        Step::Bought(_) => (BOUGHT, None),
        _ => (CONSENT, Some("Hold to buy")),
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn rows(w: &WorkBuy, step: &Step) -> Vec<(&'static str, String)> {
    let mut out = Vec::from([
        ("pay to", checksummed_text(&w.payee)),
        ("price", format!("{} NOX, once", exact(w.price))),
        ("listing", format!("0x{}…, on the work settlement", hex(&w.listing_id[..6]))),
        ("paid from", String::from("the meter's address")),
    ]);
    if let Step::Bought(order) = step {
        out.push(("order", format!("0x{}", hex(order))));
    }
    out
}

/// Buy, at consent, once the focus guard armed it.
pub fn click(state: &mut State) -> EventOutcome {
    let Some(p) = state.meter.purchase.as_deref_mut() else { return EventOutcome::Idle };
    if !buy_armed(p.guard, focused(), now()) || buy_work(p).is_none() {
        return EventOutcome::Idle;
    }
    EventOutcome::Repaint
}

/// Whether Buy at consent is that of a work sale.
pub fn buying(state: &State) -> bool {
    state.meter.purchase.as_deref().and_then(buyable_work).is_some()
}
