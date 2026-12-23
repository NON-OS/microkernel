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

//! A signed transaction written down before it goes: its row stands on the
//! disk as Sending, under its own hash, before the first byte leaves, so a
//! power cut at any later moment leaves a row the chain is asked about.

use super::disk::keep;
use crate::wallet::send::sent::{Act, Did, Fate, Sent, Word};
use crate::wallet::send::ASSET_ETH;
use crate::wallet::state::State;

pub const UNWRITTEN: &str = "The disk did not take the row for this in your history, so \
     nothing was sent. If you sign it again it is sent, and it will not be in Activity once \
     the wallet closes.";
/// Said on a review while the disk does not take the history.
pub const UNLISTED: (&str, &str) = (
    "This will not be in Activity",
    "The disk does not take your history. What you sign now is sent, and is not in Activity \
     once the wallet closes.",
);

/// What a money press says first while the disk takes no history.
pub fn unlisted(state: &State) -> Option<&'static str> {
    state.history.told.is_some().then_some(UNLISTED.1)
}

/// Note `sent` down as Sending, `publisher` when that screen signed it.
/// False when the disk did not take it: nothing may go out, and the person
/// is told. The same one signed again after that goes all the same.
pub fn going(state: &mut State, sent: Sent, publisher: bool) -> bool {
    all_going(state, &[sent], publisher)
}

/// The same for transactions that go one after another from one press.
pub fn all_going(state: &mut State, all: &[Sent], publisher: bool) -> bool {
    let Some(first) = all.first().map(|s| s.did) else { return false };
    let before = state.broadcast.sent.clone();
    for sent in all {
        let sent = Sent { word: Word::Sending, ..*sent };
        if publisher {
            state.broadcast.sent.record_publisher(sent);
        } else {
            state.broadcast.sent.record(sent);
        }
    }
    let what = (first.act, first.asset, first.amount, first.to);
    let told = state.history.told.take() == Some(what);
    if keep(state) {
        return true;
    }
    state.history.told = Some(what);
    if told {
        return true;
    }
    state.broadcast.sent = before;
    state.failure = Some(UNWRITTEN);
    false
}

/// Its broadcast ended: what the node said, or None when it did not go.
pub fn ended(state: &mut State, hash: &[u8; 32], word: Option<Word>) {
    if state.broadcast.sent.answered(hash, word) {
        keep(state);
    }
}

/// A row of a transaction a once-only address of this wallet signed, or one
/// the shield service signed for the open account when `signer` is None.
pub fn row(state: &State, signer: Option<[u8; 20]>, tx: Signed, did: Did) -> Sent {
    let own = signer.is_none();
    let moves = matches!(did.act, Act::Deposit) && did.asset != ASSET_ETH;
    Sent {
        chain: tx.chain,
        from: state.acct.address,
        signer,
        nonce: tx.nonce,
        hash: tx.hash,
        at_ms: nonos_libc::mk_uptime_ms(),
        at_s: crate::wallet::clock::known_s(),
        eth_cost: tx.value.saturating_add(did.fee_cap),
        token: (own && moves).then_some((did.asset, did.amount)),
        did,
        fate: Fate::Waiting,
        misses: 0,
        word: Word::Sending,
    }
}

/// What the row takes from the signed transaction itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Signed {
    pub chain: u64,
    pub nonce: u64,
    pub hash: [u8; 32],
    pub value: u128,
}
