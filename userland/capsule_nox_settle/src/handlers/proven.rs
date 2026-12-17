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

//! orderOf (view 20) and credit (view 22) read from storage proofs, not from
//! an eth_call. The four Order words orderOf projects are proven at the
//! anchor block and put in its five-word answer (state, funded, extra,
//! fundedAt, deliveredAt), extra being zero as the escrow returns it. A
//! proof that fails is an error; settle never falls back to the word of a
//! host.

use alloc::vec::Vec;

use nonos_eth_proof::{slot_after, vyper_slot};
use nonos_nox_config::{deployed, Contract, OrderMember, ESCROW_CREDIT_SLOT, ESCROW_ORDERS_SLOT};
use nonos_settle_proto::{ENOENT, EPROTO};

use crate::chain::{anchor, order_view, proven};
use crate::settle::Settle;

/// orderOf(bytes32) and credit(address): views settle proves from escrow
/// storage rather than takes from eth_call.
pub const ORDER_OF: u16 = 20;
pub const CREDIT: u16 = 22;

/// The members orderOf projects, in the order order_view takes them.
const READ: [OrderMember; 4] =
    [OrderMember::State, OrderMember::FundedAt, OrderMember::DeliveredAt, OrderMember::Amount];

/// The answer of a proven view, or None for a view eth_call serves. `key` is
/// the one argument word, already held to its type by view_calldata: an
/// address word is the Vyper key of that address as it stands.
pub fn proven_view(
    s: &mut Settle,
    view: u16,
    chain_id: u64,
    key: &[u8; 32],
) -> Option<Result<Vec<[u8; 32]>, i32>> {
    let slots = match view {
        ORDER_OF => {
            let base = vyper_slot(ESCROW_ORDERS_SLOT, key);
            READ.map(|m| slot_after(&base, m as u8)).to_vec()
        }
        CREDIT => alloc::vec![vyper_slot(ESCROW_CREDIT_SLOT, key)],
        _ => return None,
    };
    Some(escrow_words(s, chain_id, &slots).and_then(|words| match view {
        ORDER_OF => {
            let read: &[[u8; 32]; 4] = words.as_slice().try_into().map_err(|_| EPROTO)?;
            Ok(order_view(read).to_vec())
        }
        _ => Ok(words),
    }))
}

fn escrow_words(s: &mut Settle, chain_id: u64, slots: &[[u8; 32]]) -> Result<Vec<[u8; 32]>, i32> {
    s.live.usable(&mut s.rpc, chain_id, Contract::Escrow)?;
    let pin = deployed(chain_id, Contract::Escrow).map_err(|_| ENOENT)?;
    let at = anchor(&mut s.rpc, chain_id)?;
    proven(&mut s.rpc, chain_id, &at, &pin, slots)
}
