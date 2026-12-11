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

//! Copies the shielded pool address at tree depth 26. The recovery words go
//! from the keyring to the shield service, which answers with the first pool
//! account (OP_POOL_ADDRESS); the words are zeroed once sent, only the
//! checked nonos1 text reaches the clipboard, and its fingerprint is shown
//! to compare the pasted copy by.

use alloc::format;

use shield_wire::OP_POOL_ADDRESS;

use super::client::call;
use super::pool_reply::pool_from;
use crate::wallet::copy::copy_address;
use crate::wallet::ipc::shield_words;
use crate::wallet::state::State;

const NO_WORDS: &[u8] = b"the recovery words could not be read";

pub fn copy_pool(state: &mut State) {
    let (port, owner, wallet) =
        (state.vault.keyring_port, state.vault.owner_pid, state.vault.wallet_id);
    let Ok(words) = shield_words(port, owner, wallet) else {
        state.status = NO_WORDS;
        return;
    };
    let pool = call(OP_POOL_ADDRESS, &[words.text()]).and_then(|a| pool_from(a.status, &a.body));
    drop(words);
    let pool = match pool {
        Ok(pool) => pool,
        Err(why) => {
            state.status = why.as_bytes();
            return;
        }
    };
    match copy_address(&pool.text) {
        Ok(()) => {
            state.status = b"pool address copied";
            let fingerprint = pool.fingerprint;
            state.shield_ui.news = Some(format!(
                "Pool address copied, fingerprint {fingerprint}. Compare it after pasting."
            ));
        }
        Err(why) => state.status = why,
    }
}
