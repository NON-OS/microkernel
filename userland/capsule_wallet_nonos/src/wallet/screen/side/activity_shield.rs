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

//! The rows of Activity that the shield service keeps in its own store:
//! private payments and withdrawals it hands to a lander, and what it read
//! arrive. They are listed while the wallet has the service's answer.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::activity_rows::{id, when};
use crate::wallet::accounts::sends_here;
use crate::wallet::send::asset_name;
use crate::wallet::send::sent::{Act, Word};
use crate::wallet::state::shield_log::{Entry, Kind, Stage};
use crate::wallet::state::State;

const SHUT: &str = "Payments through the Shield are listed once it is open.";
const KEPT: &str = "The Shield keeps its own rows: forgetting this list leaves them.";

/// The service's rows this wallet does not already list as its own.
pub fn listed(state: &State) -> Vec<&Entry> {
    if !crate::wallet::shield::open::here() {
        return Vec::new();
    }
    state.shield_ui.history.iter().filter(|e| !own(state, e)).collect()
}

/// Whether `e` is a transaction of this wallet that has its row. A deposit
/// the service has no id for is the one whose own row is not settled.
fn own(state: &State, e: &Entry) -> bool {
    let chain = crate::wallet::chain::current().id;
    let sent = state.broadcast.sent.list.iter();
    let mut mine = sent.filter(|s| s.chain == chain && sends_here(state, &s.from));
    match &e.tx {
        Some(tx) => mine.any(|s| id(&s.hash) == named(tx)),
        None => mine.any(|s| {
            e.kind == Kind::Deposit
                && (s.did.act, s.did.asset) == (Act::Deposit, e.asset)
                && s.word != Word::Taken
        }),
    }
}

fn named(tx: &str) -> String {
    format!("Transaction {}", tx.to_ascii_lowercase())
}

/// What and its state, through what and when, then its id.
pub fn lines(e: &Entry, now: u64) -> ([(String, String); 2], Vec<String>) {
    let sum = format!("{} {}", e.amount, asset_name(e.asset));
    let what = match e.kind {
        Kind::Deposit => format!("Deposit of {sum}"),
        Kind::Approval => format!("Approval for the pool to take {sum}"),
        Kind::Send => format!("Private payment of {sum}"),
        Kind::Withdraw => format!("Withdrawal of {sum}"),
        Kind::SelfSettle => String::from("Settlement of a private payment"),
        Kind::Received => format!("Private payment received, {sum}"),
    };
    let stage = match e.stage {
        Stage::Sent => "Not seen in the pool yet",
        Stage::Settling => "Settling from your account",
        Stage::Settled => "Settled in the pool",
        Stage::Failed => "Taken back: nothing was paid",
    };
    let lead =
        [(what, String::from(stage)), (String::from("Through the Shield"), when(e.at_s, now))];
    (lead, e.tx.iter().map(|t| named(t)).collect())
}

/// What the list says of the service's rows, on the network that has it.
pub fn said(state: &State) -> Vec<String> {
    let mut out = Vec::new();
    if !crate::wallet::shield::open::here() {
        return out;
    }
    if !listed(state).is_empty() {
        out.push(String::from(KEPT));
    }
    if state.shield_ui.history_cut > 0 {
        out.push(format!(
            "{} older rows of the Shield are not listed.",
            state.shield_ui.history_cut
        ));
    }
    if !state.shield_ui.opened {
        out.push(String::from(SHUT));
    }
    out
}
