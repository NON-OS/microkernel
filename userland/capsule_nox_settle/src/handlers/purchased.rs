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

//! PURCHASED: chain_hash(chain_id, txHash) -> the Purchased event that
//! transaction emitted from the config Settlement, the proof of a paid
//! install app.store or the installer checks before installing. EAGAIN while
//! it is not mined, or its order is not yet stored at the verified head;
//! ENOENT if it reverted or emitted none. The order the event names is
//! proven from Settlement storage at that head, and EIO when it differs: no
//! host can pass off an unpaid install, and only one host sees the hash.

use alloc::vec::Vec;

use nonos_eth_rpc::request_receipt;
use nonos_nox_config::Contract;
use nonos_settle_proto::{parse_chain_hash, receipt_logs, Purchased, EINVAL, ENOENT};

use super::proven::contract_words;
use crate::chain::{order_slots, paid_order};
use crate::settle::Settle;

pub fn purchased(s: &mut Settle, body: &[u8]) -> Result<Vec<u8>, i32> {
    let ch = parse_chain_hash(body).ok_or(EINVAL)?;
    let settlement = s.live.usable(&mut s.rpc, ch.chain_id, Contract::Settlement)?;
    let resp = s.rpc.call(ch.chain_id, &request_receipt(&ch.id, 1))?;
    let paid = Purchased::in_receipt(&receipt_logs(&resp, &ch.id)?, &settlement).ok_or(ENOENT)?;
    let slots = order_slots(&paid.order_id);
    let (words, _) = contract_words(s, ch.chain_id, Contract::Settlement, &slots)?;
    paid_order(&words, &paid)?;
    Ok(paid.encode().to_vec())
}
