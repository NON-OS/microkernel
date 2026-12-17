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

//! What settle believes of a block and of storage, checked rather than
//! taken: a header is believed only when it hashes to the hash the answer
//! names, and its state root is read from those hashed bytes; a storage
//! word only when its proof walks from that root. No network here, so the
//! host proofs mount this file as it is.

use alloc::vec::Vec;

use nonos_eth_proof::{account, list_items, single, storage, Account, Item};
use nonos_eth_rpc::{header_rlp, objects, parse_block, parse_proof};
use nonos_settle_proto::{ENOENT, EPROTO};

/// A header field index: the state root is field 3.
const STATE_ROOT: usize = 3;

/// The object a JSON-RPC answer holds under "result".
pub fn result_object(resp: &[u8]) -> Option<&[u8]> {
    let pat = b"\"result\":";
    let at = resp.windows(pat.len()).position(|w| w == pat)?.checked_add(pat.len())?;
    objects(resp.get(at..)?).into_iter().next()
}

/// The hash and state root of the header in `obj`, a block answer that must
/// be block `number`.
pub fn header_root(obj: &[u8], number: u64) -> Result<([u8; 32], [u8; 32]), i32> {
    let rlp = header_rlp(obj).ok_or(EPROTO)?;
    let hash = nonos_eth_proof::keccak(&rlp);
    match parse_block(obj) {
        Some((n, named)) if n == number && named == hash => {}
        _ => return Err(EPROTO),
    }
    let list = single(&rlp).map_err(|_| EPROTO)?;
    let mut fields = [Item::EMPTY; 32];
    list_items(list.body, &mut fields).map_err(|_| EPROTO)?;
    let root = fields.get(STATE_ROOT).filter(|f| !f.list).ok_or(EPROTO)?;
    Ok((hash, root.body.try_into().map_err(|_| EPROTO)?))
}

/// The code hash of `at` and its words at `slots`, from an eth_getProof
/// answer walked from `state_root`. A proof that fails is EPROTO, never a
/// zero; an address with no code is ENOENT.
pub fn proven_words(
    answer: &[u8],
    state_root: &[u8; 32],
    at: &[u8; 20],
    slots: &[[u8; 32]],
) -> Result<([u8; 32], Vec<[u8; 32]>), i32> {
    let p = parse_proof(answer, slots.len()).ok_or(EPROTO)?;
    if p.storage.len() != slots.len() {
        return Err(EPROTO);
    }
    let acct = account(state_root, at, &refs(&p.account)).map_err(|_| EPROTO)?;
    if acct.code_hash == Account::EMPTY.code_hash {
        return Err(ENOENT);
    }
    let mut words = Vec::with_capacity(slots.len());
    for (slot, (key, nodes)) in slots.iter().zip(&p.storage) {
        if key != slot {
            return Err(EPROTO);
        }
        words.push(storage(&acct.storage_root, slot, &refs(nodes)).map_err(|_| EPROTO)?);
    }
    Ok((acct.code_hash, words))
}

fn refs(nodes: &[Vec<u8>]) -> Vec<&[u8]> {
    nodes.iter().map(Vec::as_slice).collect()
}

/// orderOf as the escrow answers it, from the Order words state, fundedAt,
/// deliveredAt and amount: state, funded (the amount), extra (always zero),
/// fundedAt, deliveredAt.
pub fn order_view(read: &[[u8; 32]; 4]) -> [[u8; 32]; 5] {
    let [state, funded_at, delivered_at, amount] = *read;
    [state, amount, [0; 32], funded_at, delivered_at]
}
