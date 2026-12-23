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

//! What Activity says of a withdrawal that settled: the pool pays with a
//! bounded call and keeps what the account did not take, so a settled
//! withdrawal is finished only once the pool was read to keep nothing.

use alloc::format;
use alloc::string::String;

use crate::wallet::send::sent::{Act, Fate, Payee, Sent};
use crate::wallet::shield::pool_call::contract;
use crate::wallet::shield::pool_claim::sum;
use crate::wallet::shield::pool_owed::Payout;
use crate::wallet::state::State;

/// The end of the row and the line under it, for a withdrawal from the
/// depth 26 pool that is in a block and was not reverted; None for a row
/// that says itself what became of it.
pub fn payout(state: &State, s: &Sent) -> Option<(String, Option<String>)> {
    let settled = matches!(s.fate, Fate::InBlock { ok: true, .. } | Fate::Confirmed { ok: true });
    let Payee::Account(to) = s.did.to else { return None };
    if s.did.act != Act::Withdraw || !settled || crate::wallet::chain::current().pool.is_none() {
        return None;
    }
    let late = matches!(s.fate, Fate::Confirmed { .. });
    match state.shield_ui.owed.payout(&to, &contract(s.did.asset)) {
        Payout::Kept(amount) => Some((
            String::from("Settled, a payout refused"),
            Some(format!(
                "The pool still keeps {} for this account. Claim it in Notes.",
                sum(s.did.asset, amount)
            )),
        )),
        Payout::Unread if late => Some((
            String::from("Settled, the payout not checked"),
            Some(String::from(
                "The pool keeps a payout its account refuses. Whether it did is not read.",
            )),
        )),
        _ => None,
    }
}
