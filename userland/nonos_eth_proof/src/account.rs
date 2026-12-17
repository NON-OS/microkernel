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

//! An account from a state proof and a storage word from a storage proof,
//! each keyed by the keccak-256 of its address or slot. An absent account
//! is the empty one and an absent slot is zero, but only where the proof
//! shows the absence: a proof that fails is an error, never a zero.

use crate::error::ProofError;
use crate::keccak::{keccak, EMPTY_ROOT};
use crate::rlp::{list_items, single, Item};
use crate::trie::verify;

/// The state of an account. Balance is a big-endian word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Account {
    pub nonce: u64,
    pub balance: [u8; 32],
    pub storage_root: [u8; 32],
    pub code_hash: [u8; 32],
}

impl Account {
    /// What an address with nothing at it holds.
    pub const EMPTY: Account =
        Account { nonce: 0, balance: [0; 32], storage_root: EMPTY_ROOT, code_hash: EMPTY_CODE };
}

/// keccak-256 of no code.
const EMPTY_CODE: [u8; 32] = [
    0xc5, 0xd2, 0x46, 0x01, 0x86, 0xf7, 0x23, 0x3c, 0x92, 0x7e, 0x7d, 0xb2, 0xdc, 0xc7, 0x03, 0xc0,
    0xe5, 0x00, 0xb6, 0x53, 0xca, 0x82, 0x27, 0x3b, 0x7b, 0xfa, 0xd8, 0x04, 0x5d, 0x85, 0xa4, 0x70,
];

/// The account at `address` under `state_root`.
pub fn account(
    state_root: &[u8; 32],
    address: &[u8; 20],
    proof: &[&[u8]],
) -> Result<Account, ProofError> {
    let Some(value) = verify(state_root, &keccak(address), proof)? else {
        return Ok(Account::EMPTY);
    };
    let mut items = [Item::EMPTY; 4];
    let list = single(value)?;
    if !list.list || list_items(list.body, &mut items)? != 4 {
        return Err(ProofError::Value);
    }
    let [nonce, balance, storage_root, code_hash] = items;
    let nonce = word(&nonce)?;
    let (head, low) = nonce.split_at(24);
    if head.iter().any(|&b| b != 0) {
        return Err(ProofError::Value);
    }
    let nonce = u64::from_be_bytes(low.try_into().map_err(|_| ProofError::Value)?);
    Ok(Account {
        nonce,
        balance: word(&balance)?,
        storage_root: hash(&storage_root)?,
        code_hash: hash(&code_hash)?,
    })
}

/// The word at `slot` under `storage_root`; zero where the proof shows none.
pub fn storage(
    storage_root: &[u8; 32],
    slot: &[u8; 32],
    proof: &[&[u8]],
) -> Result<[u8; 32], ProofError> {
    match verify(storage_root, &keccak(slot), proof)? {
        None => Ok([0; 32]),
        // The leaf holds the word as an RLP string; zero is never stored.
        Some(value) => match word(&single(value)?)? {
            w if w == [0; 32] => Err(ProofError::Value),
            w => Ok(w),
        },
    }
}

/// An integer of at most 32 bytes, minimal: no leading zero byte.
fn word(item: &Item) -> Result<[u8; 32], ProofError> {
    let b = item.body;
    if item.list || b.len() > 32 || b.first() == Some(&0) {
        return Err(ProofError::Value);
    }
    let mut out = [0u8; 32];
    let at = 32usize.checked_sub(b.len()).ok_or(ProofError::Value)?;
    out.get_mut(at..).ok_or(ProofError::Value)?.copy_from_slice(b);
    Ok(out)
}

fn hash(item: &Item) -> Result<[u8; 32], ProofError> {
    match item.list {
        false => item.body.try_into().map_err(|_| ProofError::Value),
        true => Err(ProofError::Value),
    }
}
