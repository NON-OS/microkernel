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
//! One call of a deposit, made ready to review: its data read from the
//! shield service in pieces and checked byte for byte against what the
//! wallet asked for, before any of it is shown or signed.

use alloc::format;
use alloc::vec::Vec;

use shield_wire::{OP_POOL_CALL, STATUS_OK};

use super::client::call;
use super::pool_check::{approve_ok, claim_ok, pay_ok, NOT_THE_CLAIM, NOT_THE_DEPOSIT};
use super::pool_plan::{piece_into, NO_PLAN};
use super::pool_spend_check::{spend_ok, Asked, NOT_THE_SPEND};
use crate::wallet::act::Purpose;
use crate::wallet::send::sender::{for_pool, NO_SETTLE_ACCOUNT};
use crate::wallet::send::{Plan, ASSET_ETH, ASSET_NOX, ASSET_USDC};
use crate::wallet::state::shield_ui::Kind;
use crate::wallet::state::State;

/// The contract of the asset picked on the form: zero for ETH.
pub fn contract(asset: u8) -> [u8; 20] {
    let chain = crate::wallet::chain::current();
    match asset {
        ASSET_ETH => [0; 20],
        ASSET_NOX => chain.nox,
        _ => chain.usdc,
    }
}

/// The asset the flow under way was asked for: the form's own pick can
/// change while the proof is made.
pub fn flow_asset(state: &State) -> u8 {
    let all = [ASSET_ETH, ASSET_NOX, ASSET_USDC].map(|a| (a, contract(a)));
    super::pool_facts::asset_of(&state.shield_ui.flow.asset, &all).unwrap_or(state.shield_ui.asset)
}

/* The data of call `at`, read from the service in pieces. */
fn data(at: usize, len: usize) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        let a = call(OP_POOL_CALL, &[&format!("{at}"), &format!("{}", out.len())])?;
        if a.status != STATUS_OK {
            return Err(NO_PLAN);
        }
        piece_into(&mut out, len, &a.body)?;
    }
    Ok(out)
}

/* Whether `data` is the call the wallet asked for, byte for byte where
 * the request fixes it. */
fn asked(state: &State, pool: &[u8; 20], data: &[u8]) -> Result<(), &'static str> {
    let flow = &state.shield_ui.flow;
    let ok = match flow.kind {
        Kind::Deposit if flow.calls.len() == 2 && flow.at == 0 => approve_ok(data, pool, flow.base),
        Kind::Deposit => pay_ok(data, &flow.asset, flow.units),
        Kind::Claim => {
            let ok = claim_ok(data, &flow.receiver, &flow.asset);
            return ok.then_some(()).ok_or(NOT_THE_CLAIM);
        }
        kind => {
            let out = if kind == Kind::Withdraw { flow.units } else { 0 };
            let own = crate::wallet::accounts::settle(state).ok_or(NO_SETTLE_ACCOUNT)?.address;
            let (asset, receiver) = (flow.asset, flow.receiver);
            return spend_ok(data, &Asked { asset, out, receiver, own })
                .then_some(())
                .ok_or(NOT_THE_SPEND);
        }
    };
    ok.then_some(()).ok_or(NOT_THE_DEPOSIT)
}

/// The next call as a plan to review, or why there is none.
pub(super) fn plan(state: &State) -> Result<Plan, &'static str> {
    let chain = crate::wallet::chain::current();
    let pool = chain.pool.as_ref().ok_or(NO_PLAN)?;
    let flow = &state.shield_ui.flow;
    let head = flow.calls.get(flow.at).ok_or(NO_PLAN)?;
    let data = data(flow.at, head.len)?;
    asked(state, &pool.address, &data)?;
    let paid = matches!(flow.kind, Kind::Deposit | Kind::Withdraw);
    let (asset, amount) = (flow_asset(state), if paid { flow.base } else { 0 });
    let (purpose, to, value) = (Purpose::Shield, head.to, head.wei);
    let from = for_pool(flow.kind == Kind::Deposit);
    Ok(Plan { purpose, asset, recipient: to, amount, to, value, data, chain_id: chain.id, from })
}
