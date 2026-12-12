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
use super::pool_check::{approve_ok, pay_ok, NOT_THE_DEPOSIT};
use super::pool_plan::{piece_into, NO_PLAN};
use crate::wallet::act::Purpose;
use crate::wallet::send::{Plan, ASSET_ETH, ASSET_NOX};
use crate::wallet::state::State;

/// The contract of the asset picked on the form: zero for ETH.
pub(super) fn contract(asset: u8) -> [u8; 20] {
    let chain = crate::wallet::chain::current();
    match asset {
        ASSET_ETH => [0; 20],
        ASSET_NOX => chain.nox,
        _ => chain.usdc,
    }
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

/// The next call of the deposit as a plan to review, or why there is none.
pub(super) fn plan(state: &State) -> Result<Plan, &'static str> {
    let chain = crate::wallet::chain::current();
    let pool = chain.pool.as_ref().ok_or(NO_PLAN)?;
    let flow = &state.shield_ui.flow;
    let head = flow.calls.get(flow.at).ok_or(NO_PLAN)?;
    let data = data(flow.at, head.len)?;
    let approval = flow.calls.len() == 2 && flow.at == 0;
    let ok = if approval {
        approve_ok(&data, &pool.address, flow.base)
    } else {
        pay_ok(&data, &flow.asset, flow.units)
    };
    if !ok {
        return Err(NOT_THE_DEPOSIT);
    }
    let (asset, amount) = (state.shield_ui.asset, flow.base);
    let (purpose, to, value) = (Purpose::Shield, head.to, head.wei);
    Ok(Plan { purpose, asset, recipient: to, amount, to, value, data, chain_id: chain.id })
}
