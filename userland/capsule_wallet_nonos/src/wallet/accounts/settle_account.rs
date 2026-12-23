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

//! The settle account of the open words (send::sender), derived once when
//! a settle call first needs it and kept until the words change. It is not
//! in the account list: the Ethereum side never shows it.

use super::account::derive;
use crate::wallet::send::sender::{
    self, Sender, Signer, NO_SETTLE_ACCOUNT, SETTLE_BRANCHED, SETTLE_INDEX,
};
use crate::wallet::state::State;

fn open(state: &State) -> Signer {
    Signer { id: state.vault.wallet_id, address: state.acct.address }
}

/// The settle account, once derived.
pub fn settle(state: &State) -> Option<Signer> {
    state.acct.settle.map(|a| Signer { id: a.id, address: a.address })
}

/// The account that signs for `from` now.
pub fn signer(state: &State, from: Sender) -> Result<Signer, &'static str> {
    sender::signer(from, open(state), settle(state))
}

/// Derive the settle account if it is not yet, and say who signs a settle.
pub fn ensure_settle(state: &mut State) -> Result<Signer, &'static str> {
    if state.acct.settle.is_none() {
        let account =
            derive(state, SETTLE_INDEX, SETTLE_BRANCHED).map_err(|_| NO_SETTLE_ACCOUNT)?;
        state.acct.settle = Some(account);
    }
    signer(state, Sender::Settle)
}
