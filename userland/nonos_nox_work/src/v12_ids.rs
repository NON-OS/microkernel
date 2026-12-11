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

//! The ids version 1.2 adds (abi/NOX_WORK_V1_2.md), each the contracts' own
//! Ids library over the same words: a release anchor, a proof bounty, and
//! the commitment a proof claim makes before its deadline.

use nonos_marketplace_abi::Keccak;
use nonos_nox_config::{ANCHOR_TAG, PROOF_BOUNTY_TAG, PROOF_COMMIT_TAG};

use crate::abi::{addr_word, u64_word};

/// keccak256(abi.encode(ANCHOR_TAG, chainId, registry, publisher,
/// sourceHash, recipeDigest)).
pub fn anchor_id(
    k: &impl Keccak,
    (chain_id, registry): (u64, &[u8; 20]),
    publisher: &[u8; 20],
    (source, recipe): (&[u8; 32], &[u8; 32]),
) -> [u8; 32] {
    let words = [ANCHOR_TAG, u64_word(chain_id), addr_word(registry), addr_word(publisher)];
    k.keccak256(&[words.concat().as_slice(), source, recipe].concat())
}

/// keccak256(abi.encode(PROOF_BOUNTY_TAG, chainId, bounties, poster, nonce)).
pub fn proof_bounty_id(
    k: &impl Keccak,
    (chain_id, bounties): (u64, &[u8; 20]),
    poster: &[u8; 20],
    nonce: u64,
) -> [u8; 32] {
    let words = [PROOF_BOUNTY_TAG, u64_word(chain_id), addr_word(bounties), addr_word(poster)];
    k.keccak256(&[words.concat().as_slice(), &u64_word(nonce)].concat())
}

/// keccak256(abi.encode(PROOF_COMMIT_TAG, bountyId, machineId, proofHash,
/// salt)): bound to its machine, so a copied commitment never reveals for
/// another.
pub fn proof_commit(
    k: &impl Keccak,
    bounty: &[u8; 32],
    machine: &[u8; 32],
    (proof, salt): (&[u8; 32], &[u8; 32]),
) -> [u8; 32] {
    k.keccak256(&[&PROOF_COMMIT_TAG[..], bounty, machine, proof, salt].concat())
}
