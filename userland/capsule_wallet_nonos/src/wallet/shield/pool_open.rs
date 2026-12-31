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
//! The depth 26 pool account: opened in the shield service from the
//! recovery words, which are zeroed once sent, and read by a job that
//! follows the logs of the pool. Only on a network that has the pool.

use alloc::format;
use alloc::string::String;

use shield_wire::{
    field, hex, OP_POOL_CLAIM, OP_POOL_DEPOSIT, OP_POOL_OPEN, OP_POOL_OWED, OP_POOL_RECEIVED,
    OP_POOL_SPEND, OP_POOL_SYNC, POOL_BUSY, STATUS_OK,
};

use super::client::call;
use super::pool_view::view_from;
use crate::wallet::ipc::shield_words;
use crate::wallet::state::State;

const NO_WORDS: &str = "The recovery words could not be read, so the pool stays closed.";
const NOT_OPENED: &str = "The shield did not open the pool account";

/// Whether the picked network has the depth 26 pool.
pub fn there() -> bool {
    crate::wallet::chain::current().pool.is_some()
}

/// Whether the picked network runs `op`: the shield of that network, or
/// the reading of the depth 26 pool where that pool is.
pub fn serves(op: u16) -> bool {
    let pool =
        matches!(op, OP_POOL_SYNC | OP_POOL_DEPOSIT | OP_POOL_SPEND | OP_POOL_OWED | OP_POOL_CLAIM);
    super::open::here() || (pool && there())
}

fn open(state: &mut State) -> Result<(), String> {
    let chain = crate::wallet::chain::current();
    let Some(at) = &chain.pool else { return Ok(()) };
    let (port, owner, wallet) =
        (state.vault.keyring_port, state.vault.owner_pid, state.vault.wallet_id);
    let words = shield_words(port, owner, wallet).map_err(|_| String::from(NO_WORDS))?;
    let (id, pool, from) =
        (format!("{}", chain.id), hex(&at.address), format!("{}", at.from_block));
    let answer = call(OP_POOL_OPEN, &[&id, &pool, &from, words.text()]);
    drop(words);
    match answer {
        Ok(a) if a.status == STATUS_OK => Ok(()),
        Ok(a) => Err(format!("{NOT_OPENED}: {}", field(&a.body, "why").unwrap_or("no reason"))),
        Err(why) => Err(format!("{NOT_OPENED}: {why}")),
    }
}

/// Open the account if it is not, then read the pool. Quiet off network.
pub fn ensure(state: &mut State) {
    if !there() || state.shield_ui.waiting.is_some() {
        return;
    }
    if !state.shield_ui.pool_open {
        match open(state) {
            Ok(()) => state.shield_ui.pool_open = true,
            /* The read of the account before it ends first: asked again. */
            Err(why) if why.ends_with(POOL_BUSY) => return super::open::restarted(state),
            Err(why) => return state.shield_ui.failure = Some(why),
        }
    }
    read(state);
}

/// Start the job that reads the pool up to the head of the chain.
pub fn read(state: &mut State) {
    super::job::start(state, OP_POOL_SYNC, &[]);
}

/// The reading of a finished job, kept whole or not at all.
pub fn read_done(state: &mut State, body: &str) {
    match view_from(body) {
        Ok(view) => {
            state.shield_ui.pool = Some(view);
            /* What arrived, for the history; without an answer the next
             * reading brings it. */
            if let Ok(a) = call(OP_POOL_RECEIVED, &[]) {
                if a.status == STATUS_OK {
                    crate::wallet::history::arrived(state, &a.body);
                }
            }
            /* Read for a transfer proved again: the proof, not the payouts,
             * which the next reading asks for. */
            if let Some(form) = state.shield_ui.again_reading.take() {
                return super::pool_spend::read_again(state, form);
            }
            super::pool_claim::read(state);
        }
        Err(why) => {
            state.shield_ui.again_reading = None;
            state.shield_ui.failure = Some(String::from(why));
        }
    }
}
