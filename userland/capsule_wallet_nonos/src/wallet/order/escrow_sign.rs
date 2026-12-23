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

//! A dispute's or a refund's signature (v1.4.51): SIGN_FROM_FRESH asked of
//! the Shield once, as a job; its raw transaction is broadcast next.

use alloc::vec::Vec;

use shield_wire::{field, unhex, FreshAsk, OP_SIGN_FROM_FRESH};

use super::escrowing::Escrowing;
use super::send_step::{SendStep, DISPUTE};
use crate::wallet::history::{self, Signed};
use crate::wallet::send::sent::{Act, Did, Payee, Word};
use crate::wallet::send::ASSET_ETH;
use crate::wallet::state::State;

const NOT_SIGNED: &str = "The Shield did not sign the transaction from the refund address.";

fn escrowing(state: &mut State) -> Option<&mut Escrowing> {
    state.meter.purchase.as_deref_mut()?.escrow.as_mut()
}

/// Ask the Shield to sign, once. Whether the step moved.
pub fn sign(state: &mut State) -> bool {
    let ended = state.shield_ui.waiting.is_none();
    let Some(e) = escrowing(state) else { return false };
    let SendStep::Signing(ask) = &e.step else { return false };
    if e.signing {
        // The job ended without an answer applied: refused or lost.
        if ended {
            e.step = SendStep::Failed(NOT_SIGNED);
            return true;
        }
        return false;
    }
    let fields = ask.fields();
    e.signing = true;
    let words: Vec<&str> = fields.iter().map(|s| s.as_str()).collect();
    let started = crate::wallet::shield::job::start(state, OP_SIGN_FROM_FRESH, &words);
    if !started {
        escrowing(state).iter_mut().for_each(|e| e.step = SendStep::Failed(NOT_SIGNED));
    }
    true
}

/// SIGN_FROM_FRESH's answer: the raw transaction, to broadcast once its row
/// is on the disk (history::going).
pub fn signed(state: &mut State, body: &str) {
    let mut hash = [0u8; 32];
    let raw = field(body, "raw").and_then(unhex);
    let raw = raw.filter(|raw| crate::wallet::tx_hash::tx_hash(raw, &mut hash));
    taken(state, raw.map(|raw| (raw, hash)));
}

/// The same once hashed: the transaction and its own hash, or none signed.
pub fn taken(state: &mut State, signed: Option<(Vec<u8>, [u8; 32])>) {
    let Some(e) = escrowing(state) else { return };
    let SendStep::Signing(ask) = &e.step else { return };
    let (ask, kind) = (ask.clone(), e.kind);
    let step = match signed {
        Some((raw, hash)) => noted(state, &ask, kind, hash).map(|()| (raw, hash)),
        None => Err(NOT_SIGNED),
    };
    let Some(e) = escrowing(state) else { return };
    (e.raw, e.hash) = (step.as_ref().ok().map(|s| s.0.clone()), step.as_ref().ok().map(|s| s.1));
    e.step = step.map_or_else(SendStep::Failed, |(raw, _)| SendStep::Broadcasting(raw));
}

fn noted(state: &mut State, ask: &FreshAsk, kind: u8, hash: [u8; 32]) -> Result<(), &'static str> {
    let act = if kind == DISPUTE { Act::Dispute } else { Act::Refund };
    let fee_cap = u128::from(ask.gas).saturating_mul(ask.max_fee);
    let did = Did { act, asset: ASSET_ETH, amount: 0, to: Payee::Account(ask.to), fee_cap };
    let tx = Signed { chain: ask.chain_id, nonce: ask.nonce, hash, value: ask.value };
    let sent = history::row(state, Some(ask.address), tx, did);
    if history::going(state, sent, false) {
        return Ok(());
    }
    /* The purchase says it as its own step. */
    state.failure = None;
    Err(history::UNWRITTEN)
}

/// Its broadcast was answered: settle took it, or it is not known.
pub fn answered(state: &mut State) {
    let Some(e) = escrowing(state) else { return };
    let Some(hash) = e.hash else { return };
    let took = matches!(e.step, SendStep::Sent(h) if h == hash);
    let word = if took { Word::Taken } else { Word::Unknown };
    history::ended(state, &hash, Some(word));
}
