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

//! An escrow purchase waiting on Buy, drawn as every review: the market's
//! terms, and by the button the price, who it pays and the most it can
//! cost, the fee of the Shield in it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::order::buy_gate::buyable;
use crate::wallet::order::fees::{exact, fee_wei, Fees};
use crate::wallet::order::intake::Pending;
use crate::wallet::order::terms::lines::Lines;
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::side::pinned::Pinned;
use crate::wallet::screen::side::review_box::Row;
use crate::wallet::screen::side::review_call::{review_call, Act, Call};
use crate::wallet::state::State;

/* The rows of the consent that stand over the buttons instead. */
const STAND: [&str; 2] = ["pay to", "price"];

fn most(p: &Pending) -> String {
    let fee = match &p.fees {
        Fees::Quoted(fee) => fee_wei(fee),
        _ => None,
    };
    match (buyable(&p.step, &p.read, &p.fees), fee) {
        (Some(b), Some(fee)) => {
            format!("{} NOX, fee included", exact(b.amount.saturating_add(fee)))
        }
        _ => String::from("not known before the Shield answers"),
    }
}

/// `act` is Buy with whether it is armed, `close` whether Close leaves.
pub fn show(
    state: &State,
    fb: &mut PaintBuffer,
    p: &Pending,
    l: &Lines,
    act: Option<Act>,
    close: bool,
) {
    let row = |name| l.rows.iter().find(|(n, _)| *n == name).map(|r| r.1.clone());
    let [to, amount] = STAND.map(|n| row(n).unwrap_or_default());
    let rest = l.rows.iter().filter(|(n, _)| !STAND.contains(n));
    let rows: Vec<Row> = rest.map(|(n, v)| Row { name: n, value: v.clone(), mono: true }).collect();
    let call = Call {
        title: "Purchase",
        lead: &[&l.lead, &l.escrow, &l.detail],
        stop: None,
        pinned: Some(Pinned { amount, to, most: most(p), dear: None }),
        rows,
        sign: act,
        back: ("Close", Press::Footer(0), close),
    };
    review_call(state, fb, &call);
}
