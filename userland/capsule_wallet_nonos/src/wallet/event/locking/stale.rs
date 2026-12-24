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

use crate::wallet::accounts;
use crate::wallet::state::{State, VIEW_REMOVE};

pub const LOCKED_AGAIN: &str =
    "The keyring restarted, so the wallet locked. Open the wallet to unlock it again.";
pub const NOT_REMOVED: &str = "The keyring restarted, so the wallet locked and was not removed. \
    Open the wallet to unlock it again.";
pub const NOT_THIS_ACCOUNT: &str = "The keyring opened this machine's wallet again, but not the \
    account that was open, so the wallet stays locked.";
pub const NOT_ITS_OWN: &str = "The wallet stored on this computer does not open any more, so the \
    window stays locked. Its recovery words or its backup file still open it.";
pub const IN_MEMORY: &str = "The keyring restarted. This wallet was in its memory only, so it is \
    gone from this computer. Restore it from its words or its backup file. A payment already \
    sent is not undone.";
pub const NOT_STORED: &str = "The keyring restarted, and no wallet is stored on this computer. \
    Restore it from its words or its backup file.";

/// Lock the window because the keyring restarted. A wallet of the keyring's
/// memory alone went with it: there is nothing to unlock, and that is said.
pub fn restarted(state: &mut State) {
    if !state.vault.saved {
        return left(state, IN_MEMORY);
    }
    let removing = state.view == VIEW_REMOVE || state.remove.checking;
    let _ = super::lock::lock(state);
    state.acct.settle = None;
    (state.vault.stale, state.vault.was_open) = (true, state.acct.address);
    state.failure = Some(if removing { NOT_REMOVED } else { LOCKED_AGAIN });
}

/* The window without the wallet, and why. The disk is read again: what is
 * stored there may be another wallet. */
fn left(state: &mut State, why: &'static str) {
    crate::wallet::shield::open::forget_account(state);
    crate::wallet::remove::act::gone(state, &Default::default());
    (state.vault.restore_tried, state.vault.present) = (false, false);
    (state.status, state.failure) = (b"", Some(why));
}

/// On the tick: act once when a keyring call was answered ESTALE since the
/// last tick (`seen`, ipc::take_stale). With no wallet here no id is of the
/// run that ended. True when the window changed.
pub fn check(state: &mut State, seen: bool) -> bool {
    if !seen || state.vault.stale || state.vault.wallet_id == 0 {
        return false;
    }
    restarted(state);
    true
}

/// The unlock after a restart: the vault opened again, and the window back
/// only for the account that was open. True when it opened.
pub fn recover(state: &mut State) -> bool {
    let address = state.vault.was_open;
    crate::wallet::state::reopen(state);
    if state.vault.wallet_id == 0 {
        let v = &state.vault;
        match (v.restore_tried, v.present) {
            (true, false) => left(state, NOT_STORED),
            (true, true) => state.failure = Some(NOT_ITS_OWN),
            (false, _) => state.failure = Some(super::unlock::NO_KEYRING),
        }
        return false;
    }
    /* A list the disk did not take may open another of its accounts. */
    if let Some(at) = state.acct.list.iter().position(|a| a.address == address) {
        accounts::switch(state, at);
    }
    if state.acct.address != address {
        state.failure = Some(NOT_THIS_ACCOUNT);
        return false;
    }
    state.vault.stale = false;
    true
}
