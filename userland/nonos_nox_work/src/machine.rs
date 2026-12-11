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

//! The id a machine registers under on NoxMachineBond (bond_admit.vy,
//! _machine_id). The bond derives it from the endorsement key hash alone
//! until a TPM jury finds a key registered under that hash not genuine;
//! each such verdict moves the hash to a fresh id, so a real TPM whose key
//! hash a fake took first can still join (review B10). The OS therefore
//! never assumes the first id: before a quote is asked of the kernel it
//! reads machineIdOf(ekHash), settle view 87, and binds the quote to the
//! answer. tests/fixtures/machine_ids.txt pins three generations of one
//! key and a quote nonce; nox/vyper/tests/test_machine_ids.py holds the
//! compiled bond to the same file.

use nonos_hash::sha256;
use nonos_marketplace_abi::Keccak;
use nonos_nox_config::{MACHINE_TAG, QUOTE_TAG};

use crate::abi::{addr_word, u64_word};

/// The settle view that answers machineIdOf(bytes32) on the bond.
pub const MACHINE_ID_OF: u16 = 87;

/// The id `ek_hash` registers under after `verdicts` not-genuine TPM
/// verdicts on it: keccak256(abi.encode(MACHINE_TAG, ekHash)) for none,
/// keccak256(abi.encode(MACHINE_TAG, ekHash, verdicts)) after.
pub fn machine_id_at(k: &impl Keccak, ek_hash: &[u8; 32], verdicts: u64) -> [u8; 32] {
    if verdicts == 0 {
        return k.keccak256(&[MACHINE_TAG, *ek_hash].concat());
    }
    k.keccak256(&[MACHINE_TAG, *ek_hash, u64_word(verdicts)].concat())
}

/// The id in the answer of view 87: its one word, never zero.
pub fn machine_id_read(words: &[[u8; 32]]) -> Option<[u8; 32]> {
    match words {
        [id] if *id != [0; 32] => Some(*id),
        _ => None,
    }
}

/// How many not-genuine verdicts stand behind `id` for `ek_hash`, searched
/// up to `most`; None when `id` is no id of that key within the bound.
pub fn verdicts_behind(
    k: &impl Keccak,
    ek_hash: &[u8; 32],
    id: &[u8; 32],
    most: u64,
) -> Option<u64> {
    (0..=most).find(|n| machine_id_at(k, ek_hash, *n) == *id)
}

/// The 32 bytes the TPM must put in the extraData of the quote: SHA-256 of
/// abi.encode(QUOTE_TAG, chainId, bond, machineId, operator, refBlock,
/// blockhash(refBlock)). `machine_id` is the answer of view 87 and
/// `ref_hash` the hash of that block, both read by settle.
pub fn quote_nonce(
    chain_id: u64,
    bond: &[u8; 20],
    machine_id: &[u8; 32],
    operator: &[u8; 20],
    ref_block: u64,
    ref_hash: &[u8; 32],
) -> [u8; 32] {
    let words = [
        QUOTE_TAG,
        u64_word(chain_id),
        addr_word(bond),
        *machine_id,
        addr_word(operator),
        u64_word(ref_block),
        *ref_hash,
    ];
    sha256(&words.concat())
}
