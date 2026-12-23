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

//! What the shield service sends for this wallet, written down before it
//! goes: the service signs the held review and names each transaction by its
//! own id, the rows are noted, and only then is it told to confirm. The same
//! review signed again is the same transaction, so the ids stay true.

use alloc::string::String;
use alloc::vec::Vec;

use shield_wire::*;

use crate::wallet::history::{all_going, ended, row, Signed};
use crate::wallet::send::sent::{Act, Did, Payee, Sent, Word};
use crate::wallet::send::{ASSET_ETH, ASSET_NOX};
use crate::wallet::state::State;

const UNREAD: &str = "The shield service did not name what it would send, so nothing was sent.";

/// A review being signed, then confirmed.
pub struct Confirming {
    id: String,
    /// The landed address that signs, or None for the account.
    landed: Option<[u8; 20]>,
    /// The rows noted, in the order the transactions go; none while signing.
    hashes: Vec<[u8; 32]>,
}

impl Confirming {
    pub fn new(id: String, landed: Option<[u8; 20]>) -> Self {
        Self { id, landed, hashes: Vec::new() }
    }
}

/// Sign the held review `id`, to be confirmed once its rows are written.
pub fn sign(state: &mut State, id: String, landed: Option<[u8; 20]>) {
    if super::job::start(state, OP_REVIEW_SIGNED, &[&id]) {
        state.shield_ui.confirming = Some(Confirming::new(id, landed));
    }
}

/// The service signed: the rows are noted and the review confirmed.
pub fn signed(state: &mut State, body: &str) {
    if !noted(state, body) {
        return;
    }
    let Some(c) = &state.shield_ui.confirming else { return };
    let (id, landed) = (c.id.clone(), c.landed.is_some());
    let started = if landed {
        super::job::start(state, OP_SHIELD_FROM_FRESH, &[SHIELD_FRESH_CONFIRM, &id])
    } else {
        super::job::start(state, OP_CONFIRM, &[&id])
    };
    if !started {
        left(state);
    }
}

/// Whether what the service signed is this wallet's review and its rows
/// stand; else nothing goes, and the screen says why.
pub fn noted(state: &mut State, body: &str) -> bool {
    let Some(c) = &state.shield_ui.confirming else { return false };
    let landed = c.landed;
    let Some(rows) = rows(state, landed, body) else {
        state.shield_ui.confirming = None;
        state.shield_ui.failure = Some(String::from(UNREAD));
        return false;
    };
    if !all_going(state, &rows, false) {
        state.shield_ui.confirming = None;
        /* A landed row says it beside its own button. */
        if let Some(m) = landed.and(state.meter.landed.moving.as_mut()) {
            m.stopped = state.failure.take().map(String::from);
        }
        return false;
    }
    if let Some(c) = &mut state.shield_ui.confirming {
        c.hashes = rows.iter().map(|r| r.hash).collect();
    }
    true
}

/// A row for each transaction of the answer; None unless the signer is the
/// one asked for and every one of them reads.
fn rows(state: &State, landed: Option<[u8; 20]>, body: &str) -> Option<Vec<Sent>> {
    let from = field(body, "from").and_then(unhex);
    let wanted = landed.unwrap_or(state.acct.address);
    from.filter(|f| f[..] == wanted[..])?;
    let read = |l: &str| {
        let t = SignedTx::parse(l).filter(|t| t.chain == crate::wallet::chain::current().id)?;
        let did = Did {
            act: match t.what {
                SignedWhat::Approval => Act::AllowPool,
                SignedWhat::Deposit => Act::Deposit,
                SignedWhat::Settle => Act::Settle,
            },
            asset: if t.coin == "NOX" { ASSET_NOX } else { ASSET_ETH },
            amount: t.amount,
            to: Payee::Account(t.to),
            fee_cap: t.fee_cap,
        };
        let tx = Signed { chain: t.chain, nonce: t.nonce, hash: t.hash, value: t.value };
        Some(row(state, landed, tx, did))
    };
    let all: Option<Vec<Sent>> = fields(body, "signed").map(read).collect();
    all.filter(|a| !a.is_empty())
}

/// The confirm ended: each transaction the service named went; the first it
/// did not name is not known, and those after it were never sent. With no
/// answer at all the first of them is not known.
pub fn answered(state: &mut State, op: u16, body: Option<&str>) {
    if !matches!(op, OP_REVIEW_SIGNED | OP_CONFIRM | OP_SHIELD_FROM_FRESH) {
        return;
    }
    let went = |line: &str| <[u8; 32]>::try_from(unhex(line)?).ok();
    let went: Vec<[u8; 32]> = fields(body.unwrap_or(""), "tx").filter_map(went).collect();
    for hash in &went {
        ended(state, hash, Some(Word::Taken));
    }
    let Some(c) = state.shield_ui.confirming.take() else { return };
    let mut left = c.hashes.iter().filter(|h| !went.contains(h));
    if let Some(first) = left.next() {
        ended(state, first, Some(Word::Unknown));
    }
    left.for_each(|h| ended(state, h, None));
}

/// No answer will come, as when the wallet locks or the confirm did not
/// begin as asked: whether any of it went is for the chain to say.
pub fn left(state: &mut State) {
    let Some(c) = state.shield_ui.confirming.take() else { return };
    c.hashes.iter().for_each(|h| ended(state, h, Some(Word::Unknown)));
}
