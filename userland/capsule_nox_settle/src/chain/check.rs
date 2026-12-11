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

//! Whether a config contract is the one the config describes: NOX on its
//! chain runs its final implementation (D11, flags.rs); a contract pinned by
//! runtime holds exactly that runtime (final_pin.rs); and its eip712Domain,
//! its time constants and the amountPolicy() of the pool (times.rs) are all
//! the config ones. NOX and the policy, which holds no NOX, have none. The
//! jury holds appeal deposits, and the release registry and the proof bounty
//! hold stakes and rewards, so each rests on the final token like the rest.
//! NoxMachineBond has no UNBOND_DELAY() or escrow(), so the bond is checked
//! by its domain and its code alone.

use nonos_nox_config::{deployed, domain_answer_matches, Contract, Domain};
use nonos_nox_config::{BOND, ESCROW, LISTING, SETTLEMENT};
use nonos_settle_proto::{ENOENT, EPROTO};

use super::call_one::view_call;
use super::final_pin::{code_answered, code_read};
use super::flags::nox_final;
use super::times::times_ok;
use crate::net::Rpc;

fn domain(c: Contract) -> Option<(&'static Domain, u16)> {
    match c {
        Contract::Settlement => Some((&SETTLEMENT, 18)),
        Contract::Escrow => Some((&ESCROW, 27)),
        Contract::PublisherBond => Some((&BOND, 37)),
        Contract::ListingRegistry => Some((&LISTING, 41)),
        _ => None,
    }
}

/* A revert is a no; a host that could not be asked is the error. */
fn no_on_revert(r: Result<bool, i32>) -> Result<bool, i32> {
    match r {
        Err(EPROTO) => Ok(false),
        other => other,
    }
}

pub fn check(rpc: &mut Rpc, chain_id: u64, c: Contract, at: &[u8; 20]) -> Result<bool, i32> {
    if matches!(c, Contract::NoxToken | Contract::AmountPolicy) {
        return Ok(true);
    }
    if !nox_final(rpc, chain_id)? || !code_ok(rpc, chain_id, c)? {
        return Ok(false);
    }
    if let Some((d, view)) = domain(c) {
        let matched = view_call(rpc, chain_id, at, view, &[])
            .map(|r| domain_answer_matches(d, chain_id, at, &r));
        if !no_on_revert(matched)? {
            return Ok(false);
        }
    }
    times_ok(rpc, chain_id, c, at)
}

/* The code at a runtime-pinned contract is its pinned runtime: settle
 * names no other code as `to` or reads it, so an escrow dispute or refund
 * is never quoted for other code. */
fn code_ok(rpc: &mut Rpc, chain_id: u64, c: Contract) -> Result<bool, i32> {
    let pin = deployed(chain_id, c).map_err(|_| ENOENT)?;
    let Some(body) = code_read(&pin) else { return Ok(true) };
    let resp = rpc.call(chain_id, &body)?;
    Ok(code_answered(&pin, &resp, crate::keccak::keccak))
}
