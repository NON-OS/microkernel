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

//! orderOf (view 20) read from storage proofs, not from an eth_call: the
//! four Order words the view projects are proven at the anchor block and
//! put in its five-word answer (state, funded, extra, fundedAt,
//! deliveredAt), extra being zero as the escrow returns it. A proof that
//! fails is an error; settle never falls back to taking a host's word.

use alloc::vec::Vec;

use nonos_eth_proof::{slot_after, vyper_slot};
use nonos_nox_config::{deployed, Contract, OrderMember, ESCROW_ORDERS_SLOT};
use nonos_settle_proto::{ENOENT, EPROTO};

use crate::chain::{anchor, order_view, proven};
use crate::settle::Settle;

/// settle_proto views.rs: `orderOf(bytes32)`.
pub const ORDER_OF: u16 = 20;

/// The members orderOf projects, in the order order_view takes them.
const READ: [OrderMember; 4] =
    [OrderMember::State, OrderMember::FundedAt, OrderMember::DeliveredAt, OrderMember::Amount];

pub fn order_of(s: &mut Settle, chain_id: u64, order_id: &[u8; 32]) -> Result<Vec<[u8; 32]>, i32> {
    s.live.usable(&mut s.rpc, chain_id, Contract::Escrow)?;
    let pin = deployed(chain_id, Contract::Escrow).map_err(|_| ENOENT)?;
    let base = vyper_slot(ESCROW_ORDERS_SLOT, order_id);
    let slots = READ.map(|m| slot_after(&base, m as u8));
    let at = anchor(&mut s.rpc, chain_id)?;
    let words = proven(&mut s.rpc, chain_id, &at, &pin, &slots)?;
    let read: &[[u8; 32]; 4] = words.as_slice().try_into().map_err(|_| EPROTO)?;
    Ok(order_view(read).to_vec())
}
