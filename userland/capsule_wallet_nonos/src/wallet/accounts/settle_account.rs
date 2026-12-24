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
use crate::wallet::state::side::Side;
use crate::wallet::state::State;

fn open(state: &State) -> Signer {
    Signer { id: state.vault.wallet_id, address: state.acct.address }
}

/// The settle account, once derived.
pub fn settle(state: &State) -> Option<Signer> {
    state.acct.settle.map(|a| Signer { id: a.id, address: a.address })
}

/// Whether `address` is one whose sends the open side lists: the open
/// account, and on the Private side the settle account beside it.
pub fn sends_here(state: &State, address: &[u8; 20]) -> bool {
    *address == state.acct.address
        || (state.side == Side::Private && settle(state).is_some_and(|s| s.address == *address))
}

/// Derive the settle account when the history has a send of it, so that the
/// row is listed and followed after a boot or a restarted keyring.
pub fn settle_that_sent(state: &mut State) {
    if state.locked || state.acct.settle.is_some() || state.acct.owed.is_some() {
        return;
    }
    let listed = |a: &[u8; 20]| {
        *a == state.acct.address || state.acct.list.iter().any(|one| one.address == *a)
    };
    let others = &state.history.others;
    let own = state.broadcast.sent.list.iter().filter(|s| !others.contains(&s.hash));
    if own.filter(|s| s.signer.is_none()).any(|s| !listed(&s.from)) {
        let _ = ensure_settle(state);
    }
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
