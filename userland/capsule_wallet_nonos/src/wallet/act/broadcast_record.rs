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

//! A transaction noted down before it is sent, and followed once it went.

use super::broadcast::Purpose;
use crate::wallet::send::outcome::Broadcast;
use crate::wallet::send::sent::{Fate, Sent, Word};
use crate::wallet::state::State;

/// The row of the transaction `record_tx` last recorded, on the disk before
/// it goes; false when it must not go.
pub(super) fn noted(state: &mut State, chain: u64) -> bool {
    let Some(did) = state.tx.did else {
        state.status = b"no signed tx";
        return false;
    };
    let sent = Sent {
        chain,
        from: state.tx.from,
        signer: None,
        nonce: state.tx.nonce,
        hash: state.tx.hash,
        at_ms: nonos_libc::mk_uptime_ms(),
        at_s: crate::wallet::clock::known_s(),
        eth_cost: state.tx.cost,
        token: state.tx.token,
        did,
        fate: Fate::Waiting,
        misses: 0,
        word: Word::Sending,
    };
    crate::wallet::history::going(state, sent, false)
}

/// What the row says once the broadcast ended.
pub(super) fn word(result: Broadcast) -> Option<Word> {
    match result {
        Broadcast::Sent(_) => Some(Word::Taken),
        Broadcast::Unknown(_) => Some(Word::Unknown),
        Broadcast::Refused(_) | Broadcast::NotSent(_) => None,
    }
}

/// Have the refresh follow a transaction that went, or may have; forget the
/// last one when it did not go.
pub(super) fn follow(state: &mut State, purpose: Purpose, result: Broadcast) {
    let unknown = matches!(result, Broadcast::Unknown(_));
    let Some(hash) = result.follow() else {
        state.broadcast.ready = false;
        state.broadcast.unknown = false;
        return;
    };
    state.broadcast.hash = hash;
    state.broadcast.purpose = purpose;
    state.broadcast.sent_at_ms = nonos_libc::mk_uptime_ms();
    state.broadcast.ready = true;
    state.broadcast.receipt_ready = false;
    state.broadcast.unknown = unknown;
    /* The refresh reads the receipt first, and soon. */
    state.net.probe_step = 1;
}
