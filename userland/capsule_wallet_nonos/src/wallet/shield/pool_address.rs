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

//! The shielded pool address at tree depth 26, the account LONEWOLF opens
//! from the same words. The recovery words go from the keyring to the
//! shield service, which answers with the first pool account
//! (OP_POOL_ADDRESS); the words are zeroed once sent. The checked nox1
//! text and its fingerprint are kept for Receive, and copied from there.

use alloc::format;

use shield_wire::OP_POOL_ADDRESS;

use super::client::call;
use super::pool_reply::{pool_from, PoolAddress};
use crate::wallet::copy::copy_address;
use crate::wallet::ipc::shield_words;
use crate::wallet::state::State;

const NO_WORDS: &str = "The recovery words could not be read, so there is no private address.";

/// Ask the shield for the address once; a refusal is kept and asked again
/// only when Receive is next opened.
pub fn fetch(state: &mut State) {
    if matches!(state.shield_ui.pool_address, Some(Ok(_))) || !super::pool_open::there() {
        return;
    }
    let (port, owner, wallet) =
        (state.vault.keyring_port, state.vault.owner_pid, state.vault.wallet_id);
    let Ok(words) = shield_words(port, owner, wallet) else {
        state.shield_ui.pool_address = Some(Err(NO_WORDS));
        return;
    };
    let pool = call(OP_POOL_ADDRESS, &[words.text()]).and_then(|a| pool_from(a.status, &a.body));
    drop(words);
    state.shield_ui.pool_address = Some(pool);
}

/// The address kept, if the shield gave one.
pub fn kept(state: &State) -> Option<&PoolAddress> {
    state.shield_ui.pool_address.as_ref().and_then(|r| r.as_ref().ok())
}

/// Copy the kept address, asking for it first if there is none.
pub fn copy_pool(state: &mut State) {
    fetch(state);
    let pool = match &state.shield_ui.pool_address {
        Some(Ok(pool)) => pool,
        Some(Err(why)) => {
            state.status = why.as_bytes();
            return;
        }
        None => {
            state.status = b"this network has no private pool";
            return;
        }
    };
    let said =
        format!("Pool address copied, fingerprint {}. Compare it after pasting.", pool.fingerprint);
    match copy_address(&pool.text) {
        Ok(()) => {
            state.status = b"pool address copied";
            state.shield_ui.news = Some(said);
        }
        Err(why) => state.status = why,
    }
}
