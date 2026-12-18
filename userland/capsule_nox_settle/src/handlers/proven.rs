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

//! orderOf (view 20) and credit (view 22) of the escrow, and releaseOf (view
//! 40) of the listing registry, read from storage proofs, not from an
//! eth_call. A listing row is then what the chain holds, not what a host
//! says it holds. The four Order words orderOf projects are proven at the
//! anchor block and put in its five-word answer (state, funded, extra,
//! fundedAt, deliveredAt), extra being zero as the escrow returns it.
//! reproduced (view 90) of the release registry is recomputed from the
//! proven claim and the time of the anchor block (chain/reproduced.rs). A
//! proof that fails is an error; settle never falls back to the word of a
//! host.

use alloc::vec::Vec;

use nonos_eth_proof::{nested_slot, slot_after, vyper_slot};
use nonos_nox_config::{
    deployed, Contract, OrderMember, ESCROW_CREDIT_SLOT, ESCROW_ORDERS_SLOT,
    REGISTRY_RELEASES_SLOT, RELEASE_MEMBERS,
};
use nonos_settle_proto::{ENOENT, EPROTO};

use crate::chain::{anchor, claim_id, claim_slots, order_view, proven, reproduced};
use crate::settle::Settle;

/// orderOf(bytes32), credit(address) and releaseOf(bytes32,bytes32).
pub const ORDER_OF: u16 = 20;
pub const CREDIT: u16 = 22;
pub const RELEASE_OF: u16 = 40;
pub const REPRODUCED: u16 = 90;

/// The members orderOf projects, in the order order_view takes them.
const READ: [OrderMember; 4] =
    [OrderMember::State, OrderMember::FundedAt, OrderMember::DeliveredAt, OrderMember::Amount];

/// The answer of a proven view, or None for a view eth_call serves. `args`
/// are the argument words, already held to their types by view_calldata:
/// an address word is the Vyper key of that address as it stands.
pub fn proven_view(
    s: &mut Settle,
    view: u16,
    chain_id: u64,
    args: &[[u8; 32]],
) -> Option<Result<Vec<[u8; 32]>, i32>> {
    let (contract, slots) = match (view, args) {
        (ORDER_OF, [order]) => {
            let base = vyper_slot(ESCROW_ORDERS_SLOT, order);
            (Contract::Escrow, READ.map(|m| slot_after(&base, m as u8)).to_vec())
        }
        (CREDIT, [account]) => {
            (Contract::Escrow, alloc::vec![vyper_slot(ESCROW_CREDIT_SLOT, account)])
        }
        (RELEASE_OF, [listing, release]) => {
            let base = nested_slot(&vyper_slot(REGISTRY_RELEASES_SLOT, listing), release);
            let members = (0u8..).take(RELEASE_MEMBERS.len());
            (Contract::ListingRegistry, members.map(|n| slot_after(&base, n)).collect())
        }
        (REPRODUCED, [anchor, digest]) => {
            (Contract::ReleaseRegistry, claim_slots(&claim_id(anchor, digest)))
        }
        _ => return None,
    };
    Some(contract_words(s, chain_id, contract, &slots).and_then(|(words, time)| match view {
        ORDER_OF => {
            let read: &[[u8; 32]; 4] = words.as_slice().try_into().map_err(|_| EPROTO)?;
            Ok(order_view(read).to_vec())
        }
        REPRODUCED => Ok(alloc::vec![reproduced(&words, time)?]),
        _ => Ok(words),
    }))
}

pub(crate) fn contract_words(
    s: &mut Settle,
    chain_id: u64,
    contract: Contract,
    slots: &[[u8; 32]],
) -> Result<(Vec<[u8; 32]>, u64), i32> {
    s.live.usable(&mut s.rpc, chain_id, contract)?;
    let pin = deployed(chain_id, contract).map_err(|_| ENOENT)?;
    let at = anchor(s, chain_id)?;
    Ok((proven(&mut s.rpc, chain_id, &at, &pin, slots)?, at.timestamp))
}
