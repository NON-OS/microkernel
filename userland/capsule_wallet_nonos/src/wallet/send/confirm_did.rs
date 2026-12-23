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

//! What a draft does, for the ledger's row of it: a payment or a stake as
//! the draft says it, a call of the pool as the flow under way asked it.

use crate::wallet::act::Purpose;
use crate::wallet::send::sent::{Act, Did, Payee};
use crate::wallet::send::Draft;
use crate::wallet::state::shield_ui::Kind;
use crate::wallet::state::State;

pub fn did(state: &State, d: &Draft) -> Did {
    let flow = &state.shield_ui.flow;
    let act = match d.purpose {
        Purpose::Pay => Act::Pay,
        Purpose::Approve => Act::AllowStaking,
        Purpose::Stake => Act::Stake,
        Purpose::Unstake => Act::Unstake,
        Purpose::Shield => match flow.kind {
            Kind::Deposit if flow.calls.len() == 2 && flow.at == 0 => Act::AllowPool,
            Kind::Deposit => Act::Deposit,
            Kind::Send => Act::PayPrivately,
            Kind::Withdraw => Act::Withdraw,
            Kind::Insert => Act::Insert,
            Kind::Claim => Act::Claim,
        },
    };
    let (amount, to) = match act {
        /* The call itself names neither: the proof hides them. */
        Act::PayPrivately => (flow.base, Payee::private(&flow.to)),
        Act::Withdraw | Act::Claim => (flow.base, Some(Payee::Account(flow.receiver))),
        _ => (d.amount, None),
    };
    let to = to.unwrap_or(Payee::Account(d.recipient));
    Did { act, asset: d.asset, amount, to, fee_cap: d.fee_cap_wei() }
}
