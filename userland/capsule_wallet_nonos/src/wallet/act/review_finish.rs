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

//! The readings of the network taken into the review of the payment, and the ids
//! each is asked under.

use super::review_refuse::{asked_from, refuse};
use super::Purpose;
use crate::wallet::net::step::Ended;
use crate::wallet::rpc;
use crate::wallet::send::{Own, Plan, Sender, STAGE_REVIEW};
use crate::wallet::state::State;

pub(super) const ID_NONCE: u64 = 3;
pub(super) const ID_FEE: u64 = 4;
pub(super) const ID_GAS: u64 = 7;
pub(super) const ID_HISTORY: u64 = 5;
pub(super) const ID_BALANCE: u64 = 6;

const NO_ANSWER: &str = "The network did not answer. Try again.";
const SWITCHED: &str = "The network changed while this was read. Review the payment again.";

/// Take what the network said into the review, or into the reason there is
/// none. A form left, or a network switched, while it was read is not
/// reviewed against these readings.
pub(super) fn finish(state: &mut State, plan: Plan, ended: Ended) {
    let resp = match ended {
        Ended::Answer(resp) => resp,
        Ended::Failed(why) => return refuse(state, why),
        Ended::Unknown(why) => return refuse(state, why),
    };
    /* Read on another network: nothing of it is taken, not even the nonce. */
    if plan.chain_id != crate::wallet::chain::current().id {
        return refuse(state, SWITCHED);
    }
    let field = |id| rpc::object_for_id(&resp, id).and_then(rpc::parse_u64);
    let taken = own(state, &plan, &resp, field(ID_NONCE), field(ID_FEE));
    /* The fees offered come from the blocks of this reading, or there are none. */
    state.tx.offered_fees = rpc::object_for_id(&resp, ID_HISTORY)
        .and_then(crate::wallet::send::fees::parse_fee_history)
        .map(|(base, tips)| crate::wallet::send::fees::fees(base, tips));
    let purpose = plan.purpose;
    if !asked_from(state, purpose) {
        return;
    }
    let own = match taken {
        Ok(own) => own,
        Err(why) => return refuse(state, core::str::from_utf8(why).unwrap_or(NO_ANSWER)),
    };
    let (chain, to) = (plan.chain_id, plan.to);
    state.unsigned = None;
    let draft = super::review_gate::gated(chain, &to, &resp, keccak, || {
        crate::wallet::send::finish(state, plan, field(ID_GAS), own)
    });
    match draft {
        Ok(d) if purpose == Purpose::Pay => {
            state.send.draft = Some(d);
            state.send.stage = STAGE_REVIEW;
            state.failure = None;
            state.scroll = 0;
        }
        Ok(d) if purpose == Purpose::Shield => {
            state.shield_ui.flow.draft = Some(d);
            state.failure = None;
            state.scroll = 0;
        }
        Ok(d) => {
            state.stake.draft = Some(d);
            state.failure = None;
            state.scroll = 0;
        }
        Err(why) => {
            let why = crate::wallet::shield::pool_claim::in_words(state, purpose, why);
            refuse(state, why)
        }
    }
}

/* The nonce, the fee and the ETH of the account the plan is sent from. The
 * open account's nonce is kept for the screens; the settle account's is used
 * for this draft alone and its balance read with it. */
fn own(
    state: &mut State,
    plan: &Plan,
    resp: &[u8],
    nonce: Option<u64>,
    fee: Option<u64>,
) -> Result<Own, &'static [u8]> {
    use crate::wallet::send::{held, sender, ASSET_ETH};
    let Ok(signer) = crate::wallet::accounts::signer(state, plan.from) else {
        return Err(sender::NO_SETTLE_ACCOUNT.as_bytes());
    };
    let address = signer.address;
    if plan.from == Sender::Open {
        crate::wallet::event::take_nonce_and_fee(state, nonce, fee)?;
        let (pending, eth) = (state.reads.live_nonce, held(state, ASSET_ETH));
        return Ok(Own { address, pending, eth });
    }
    let pending = nonce
        .and_then(crate::wallet::send::sent::usable)
        .ok_or(&b"cannot reach network for nonce and fee, try again"[..])?;
    crate::wallet::event::take_fee(state, fee)?;
    let read = rpc::object_for_id(resp, ID_BALANCE)
        .and_then(rpc::parse_quantity32)
        .and_then(|w| w[..16].iter().all(|b| *b == 0).then(|| low(&w)));
    let waiting = state.broadcast.sent.held(plan.chain_id, &address, ASSET_ETH).0;
    Ok(Own { address, pending, eth: sender::spendable(read, waiting) })
}

fn low(w: &[u8; 32]) -> u128 {
    let mut b = [0u8; 16];
    b.copy_from_slice(&w[16..]);
    u128::from_be_bytes(b)
}

/* The crypto service keccak; a hash it did not give is all zero, which
 * matches no pin. */
pub(crate) fn keccak(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    if nonos_libc::keccak256_into(data, &mut out) != 32 {
        out = [0u8; 32];
    }
    out
}
