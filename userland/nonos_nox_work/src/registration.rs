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

//! What a machine registers with: its EK hash and P-256 attestation key,
//! the operator that will sign its Statements, the owner its bond answers
//! to, and the release its quote proves (nox/package/contracts/spec/TPM-QUOTE.md).

use nonos_marketplace_abi::Keccak;

use crate::abi::{addr_word, u64_word, word};
use crate::machine::{machine_id_at, quote_nonce};

/// What the kernel folds beside the challenge into the quote
/// qualifyingData (src/security/attest_doc/binding.rs), as its attest
/// document reports it: registerBound recomputes the fold from these.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Posture {
    pub registry_root: [u8; 32],
    pub dma_vendor: u8,
    pub dma_enforcing: bool,
    pub unconfined_grants: u32,
    pub identity_devices: u32,
}

impl Posture {
    pub fn words(&self) -> [[u8; 32]; 5] {
        [
            self.registry_root,
            word(&[self.dma_vendor]),
            word(&[u8::from(self.dma_enforcing)]),
            word(&self.unconfined_grants.to_be_bytes()),
            word(&self.identity_devices.to_be_bytes()),
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Registration {
    pub ek_hash: [u8; 32],
    pub ak_x: [u8; 32],
    pub ak_y: [u8; 32],
    pub operator: [u8; 20],
    pub owner: [u8; 20],
    pub release: [u8; 32],
    pub ref_block: u64,
}

impl Registration {
    pub fn words(&self) -> [[u8; 32]; 7] {
        [
            self.ek_hash,
            self.ak_x,
            self.ak_y,
            addr_word(&self.operator),
            addr_word(&self.owner),
            self.release,
            u64_word(self.ref_block),
        ]
    }

    /// The id of this key before any not-genuine TPM verdict on it. The id
    /// it registers under now is the answer of view 87 (machine.rs).
    pub fn first_machine_id(&self, k: &impl Keccak) -> [u8; 32] {
        machine_id_at(k, &self.ek_hash, 0)
    }

    /// The extraData of the quote for `machine_id`, the id the bond reports
    /// for this key now (machine.rs, quote_nonce).
    pub fn quote_nonce(
        &self,
        chain_id: u64,
        bond: &[u8; 20],
        machine_id: &[u8; 32],
        ref_hash: &[u8; 32],
    ) -> [u8; 32] {
        quote_nonce(chain_id, bond, machine_id, &self.operator, self.ref_block, ref_hash)
    }
}
