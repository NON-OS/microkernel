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
//! Signing one reviewed draft and recording it for the broadcast.

use crate::wallet::act::Purpose;
use crate::wallet::chain;
use crate::wallet::ipc::{sign_tx, TxRequest};
use crate::wallet::send::{Draft, Sender};
use crate::wallet::state::{record_tx, State};

/// Sign a reviewed draft and record it (`record_tx`), with its own hash,
/// for the broadcast. The network and the nonce are checked once more, so
/// a draft made on one chain is never signed after a switch, nor one whose
/// nonce another send took since. Nothing goes out here.
pub fn sign_draft(
    state: &mut State,
    draft: &Draft,
    kind: &'static [u8],
) -> Result<(), &'static str> {
    if draft.chain_id != chain::current().id {
        return Err("The network changed since this review. Review the payment again.");
    }
    let tx = TxRequest {
        to: draft.to,
        value: draft.value,
        data: &draft.data,
        nonce: draft.nonce,
        gas: draft.gas,
        max_priority: draft.tip,
        max_fee: draft.max_fee,
    };
    let signer = crate::wallet::accounts::signer(state, draft.from)?;
    /* A review left open while another transaction went from the account
     * holds a nonce that one took: signed, it would replace it or be
     * refused. */
    if !state.broadcast.sent.still_next(draft.chain_id, &signer.address, draft.nonce) {
        return Err("Another transaction went from this account since this review. \
                    Review the payment again.");
    }
    /* The open account's public key becomes public with its signature; the
     * settle account is not in the list and marks nothing there. */
    if draft.from == Sender::Open {
        crate::wallet::accounts::signing(state);
    }
    let (port, owner) = (state.vault.keyring_port, state.vault.owner_pid);
    let raw = sign_tx(port, owner, signer.id, draft.chain_id, &tx);
    let Ok(raw) = raw else {
        /* A keyring that restarted no longer holds the settle account's
         * key: it is derived again for the next call, not tried for ever. */
        if draft.from == Sender::Settle {
            state.acct.settle = None;
        }
        return Err("The keyring would not sign this transaction.");
    };
    let mut hash = [0u8; 32];
    if !crate::wallet::tx_hash::tx_hash(&raw, &mut hash) {
        return Err("The signed transaction could not be hashed.");
    }
    record_tx(state, kind, &raw, hash);
    state.tx.from = signer.address;
    state.tx.nonce = draft.nonce;
    state.tx.did = Some(crate::wallet::send::did(state, draft));
    state.tx.cost = draft.value.saturating_add(draft.fee_cap_wei());
    /* What leaves the token balance: a payment's or a stake's amount. An
     * approval or an unstake moves none of it from here. */
    let moves = matches!(draft.purpose, Purpose::Pay | Purpose::Stake);
    state.tx.token =
        (moves && draft.asset != super::super::ASSET_ETH).then_some((draft.asset, draft.amount));
    Ok(())
}
