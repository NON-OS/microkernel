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

//! A keyring that restarted under the window. Every key id the wallet holds
//! is of the run that ended, and the keyring answers each ESTALE: the window
//! locks and says so, forgets the ids it derived, and the next unlock opens
//! the sealed vault again under the new run, taking the window back only
//! when the account it opens is the one that was open. No passphrase is
//! kept for this: the vault is sealed to the machine, and the person asks.

use crate::wallet::state::State;

pub const LOCKED_AGAIN: &str =
    "The keyring restarted, so the wallet locked. Open the wallet to unlock it again.";
pub const NOT_THIS_ACCOUNT: &str = "The keyring opened this machine's wallet again, but not the \
    account that was open, so the wallet stays locked.";

/// Lock the window because the keyring restarted.
pub fn restarted(state: &mut State) {
    let _ = super::lock::lock(state);
    state.acct.settle = None;
    state.vault.stale = true;
    state.failure = Some(LOCKED_AGAIN);
}

/// On the tick: lock once when a keyring call was answered ESTALE since
/// the last tick (`seen`, ipc::take_stale). True when it locked.
pub fn check(state: &mut State, seen: bool) -> bool {
    if !seen || state.vault.stale {
        return false;
    }
    restarted(state);
    true
}

/// The unlock after a restart: the vault opened again, and the window back
/// only for the account that was open. True when it opened.
pub fn recover(state: &mut State) -> bool {
    let address = state.acct.address;
    crate::wallet::state::reopen(state);
    if state.vault.wallet_id == 0 || state.acct.address != address {
        state.failure = Some(if state.vault.wallet_id == 0 {
            super::unlock::NO_KEYRING
        } else {
            NOT_THIS_ACCOUNT
        });
        return false;
    }
    state.vault.stale = false;
    true
}
